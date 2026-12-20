use std::collections::{HashMap, HashSet};
use std::io::{Read, Write};
use std::sync::Arc;

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use imap::types::{Flag, NameAttribute};
use mail_parser::{MessageParser, MimeHeaders};
use native_tls::TlsConnector;
use tokio::sync::broadcast;

use crate::config::log_app;
use crate::models::{AccountPublic, AttachmentMeta, Folder, SseEvent, TriageTarget};
use crate::oauth::OAuthManager;
use crate::store::AppStore;

struct XOAuth2Authenticator {
    email: String,
    access_token: String,
    sent: std::sync::atomic::AtomicBool,
    diag: std::sync::Mutex<Option<String>>,
}

impl XOAuth2Authenticator {
    fn new(email: String, access_token: String) -> Self {
        Self {
            email,
            access_token,
            sent: std::sync::atomic::AtomicBool::new(false),
            diag: std::sync::Mutex::new(None),
        }
    }

    fn take_diag(&self) -> Option<String> {
        self.diag.lock().ok().and_then(|mut g| g.take())
    }
}

impl imap::Authenticator for XOAuth2Authenticator {
    type Response = String;

    fn process(&self, challenge: &[u8]) -> Self::Response {
        if !self.sent.swap(true, std::sync::atomic::Ordering::SeqCst) {
            return format!(
                "user={}\x01auth=Bearer {}\x01\x01",
                self.email, self.access_token
            );
        }
        if !challenge.is_empty() {
            let text = String::from_utf8_lossy(challenge)
                .trim()
                .chars()
                .take(240)
                .collect::<String>();
            if !text.is_empty() {
                if let Ok(mut g) = self.diag.lock() {
                    *g = Some(text);
                }
            }
        }
        // RFC 7628: send empty line to terminate failed SASL exchange and retrieve server error.
        String::new()
    }
}

/// Decodes RFC 3501 Modified UTF-7 mailbox names (e.g. `&XfJT0ZAB-` -> `已发送`).
pub fn decode_modified_utf7(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] != '&' {
            out.push(chars[i]);
            i += 1;
            continue;
        }
        let start = i + 1;
        let mut end = start;
        while end < chars.len() && chars[end] != '-' {
            end += 1;
        }
        if end >= chars.len() {
            out.push('&');
            i += 1;
            continue;
        }
        if end == start {
            out.push('&');
            i = end + 1;
            continue;
        }
        let b64_mod: String = chars[start..end]
            .iter()
            .map(|&c| if c == ',' { '/' } else { c })
            .collect();
        let pad_len = (4 - (b64_mod.len() % 4)) % 4;
        let padded = format!("{}{}", b64_mod, "=".repeat(pad_len));
        if let Ok(bytes) = STANDARD.decode(padded.as_bytes()) {
            let mut u16s = Vec::with_capacity(bytes.len() / 2);
            for chunk in bytes.chunks_exact(2) {
                u16s.push(u16::from_be_bytes([chunk[0], chunk[1]]));
            }
            out.push_str(&String::from_utf16_lossy(&u16s));
        } else {
            out.push('&');
            for &c in &chars[start..=end] {
                out.push(c);
            }
        }
        i = end + 1;
    }
    out
}

pub fn classify_folder_type(attrs: &[String], decoded_name: &str) -> String {
    let lower_name = decoded_name.trim().to_lowercase();
    if lower_name == "inbox" || lower_name == "收件箱" {
        return "inbox".to_string();
    }
    for a in attrs {
        match a.to_lowercase().as_str() {
            "\\inbox" => return "inbox".to_string(),
            "\\sent" => return "sent".to_string(),
            "\\drafts" => return "drafts".to_string(),
            "\\trash" => return "trash".to_string(),
            "\\junk" => return "spam".to_string(),
            "\\archive" => return "archive".to_string(),
            "\\flagged" => return "starred".to_string(),
            "\\all" => return "all".to_string(),
            _ => {}
        }
    }
    let leaf = lower_name.rsplit(['/', '.']).next().unwrap_or(&lower_name);
    match leaf {
        "sent" | "sent messages" | "sent mail" | "已发送" => "sent".to_string(),
        "drafts" | "draft" | "草稿" | "草稿箱" => "drafts".to_string(),
        "trash" | "deleted" | "deleted messages" | "bin" | "已删除" | "废纸篓" => {
            "trash".to_string()
        }
        "spam" | "junk" | "bulk mail" | "垃圾邮件" => "spam".to_string(),
        "archive" | "archived" | "归档" => "archive".to_string(),
        "starred" | "flagged" | "已加星标" => "starred".to_string(),
        "all mail" | "所有邮件" => "all".to_string(),
        _ => "folder".to_string(),
    }
}

fn attr_to_str(attr: &NameAttribute<'_>) -> String {
    match attr {
        NameAttribute::NoInferiors => "\\NoInferiors".to_string(),
        NameAttribute::NoSelect => "\\NoSelect".to_string(),
        NameAttribute::Marked => "\\Marked".to_string(),
        NameAttribute::Unmarked => "\\Unmarked".to_string(),
        NameAttribute::Custom(c) => c.to_string(),
    }
}

struct ImapAuthMaterial {
    host: String,
    port: u16,
    security: String,
    auth_type: String,
    email: String,
    username: String,
    secret_value: String,
}

fn with_imap_session<R, F>(mat: &ImapAuthMaterial, f: F) -> Result<R, String>
where
    F: FnOnce(&mut dyn ImapOps) -> Result<R, String>,
{
    let tls = TlsConnector::builder()
        .build()
        .map_err(|e| format!("TLS init failed: {e}"))?;
    let host = mat.host.as_str();
    let port = mat.port;

    match mat.security.as_str() {
        "starttls" => {
            let client = imap::connect_starttls((host, port), host, &tls)
                .map_err(|e| format!("STARTTLS 连接失败 ({host}:{port}): {e}"))?;
            let mut session = login_client(client, mat)?;
            let res = f(&mut session);
            let _ = session.logout();
            res
        }
        "none" => {
            let stream = std::net::TcpStream::connect((host, port))
                .map_err(|e| format!("TCP 连接失败 ({host}:{port}): {e}"))?;
            let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(45)));
            let _ = stream.set_write_timeout(Some(std::time::Duration::from_secs(45)));
            let client = imap::Client::new(stream);
            let mut session = login_client(client, mat)?;
            let res = f(&mut session);
            let _ = session.logout();
            res
        }
        _ => {
            let client = imap::connect((host, port), host, &tls)
                .map_err(|e| format!("SSL/TLS 连接失败 ({host}:{port}): {e}"))?;
            let mut session = login_client(client, mat)?;
            let res = f(&mut session);
            let _ = session.logout();
            res
        }
    }
}

fn login_client<T: Read + Write>(
    client: imap::Client<T>,
    mat: &ImapAuthMaterial,
) -> Result<imap::Session<T>, String> {
    if mat.auth_type == "oauth2" {
        let auth = XOAuth2Authenticator::new(mat.email.clone(), mat.secret_value.clone());
        client.authenticate("XOAUTH2", &auth).map_err(|(e, _)| {
            if let Some(diag) = auth.take_diag() {
                format!("OAuth2 登录失败: {e} ({diag})")
            } else {
                format!("OAuth2 登录失败: {e}")
            }
        })
    } else {
        let user = if mat.username.is_empty() {
            &mat.email
        } else {
            &mat.username
        };
        client
            .login(user, &mat.secret_value)
            .map_err(|(e, _)| format!("账号或密码/授权码认证失败: {e}"))
    }
}

struct ListedFolder {
    raw_name: String,
    decoded_name: String,
    folder_type: String,
    noselect: bool,
}

struct FetchedFlags {
    uid: u32,
    is_read: bool,
    is_starred: bool,
}

struct FetchedRaw {
    uid: u32,
    is_read: bool,
    is_starred: bool,
    body: Vec<u8>,
}

trait ImapOps {
    fn list_all_folders(&mut self) -> Result<Vec<ListedFolder>, String>;
    fn select_box(&mut self, path: &str) -> Result<(), String>;
    fn search_all_uids(&mut self) -> Result<Vec<u32>, String>;
    fn fetch_flags_batch(&mut self, uid_set: &str) -> Result<Vec<FetchedFlags>, String>;
    fn fetch_bodies_batch(&mut self, uid_set: &str, headers_only: bool) -> Result<Vec<FetchedRaw>, String>;
    fn store_flags(&mut self, uid_set: &str, op: &str) -> Result<(), String>;
    fn copy_uids(&mut self, uid_set: &str, dest_path: &str) -> Result<(), String>;
    fn expunge_box(&mut self) -> Result<(), String>;
}

impl<T: Read + Write> ImapOps for imap::Session<T> {
    fn list_all_folders(&mut self) -> Result<Vec<ListedFolder>, String> {
        let names = self
            .list(None, Some("*"))
            .map_err(|e| format!("拉取文件夹列表失败: {e}"))?;
        let mut out = Vec::new();
        for name in names.iter() {
            let raw = name.name().to_string();
            let attrs: Vec<String> = name.attributes().iter().map(attr_to_str).collect();
            let noselect = attrs
                .iter()
                .any(|a| a.eq_ignore_ascii_case("\\NoSelect"));
            let decoded = decode_modified_utf7(&raw);
            let ftype = classify_folder_type(&attrs, &decoded);
            out.push(ListedFolder {
                raw_name: raw,
                decoded_name: decoded,
                folder_type: ftype,
                noselect,
            });
        }
        Ok(out)
    }

    fn select_box(&mut self, path: &str) -> Result<(), String> {
        self.select(path)
            .map_err(|e| format!("打开文件夹 {path} 失败: {e}"))?;
        Ok(())
    }

    fn search_all_uids(&mut self) -> Result<Vec<u32>, String> {
        let set = self
            .uid_search("ALL")
            .map_err(|e| format!("搜索邮件 UID 失败: {e}"))?;
        let mut uids: Vec<u32> = set.into_iter().collect();
        uids.sort_unstable();
        Ok(uids)
    }

    fn fetch_flags_batch(&mut self, uid_set: &str) -> Result<Vec<FetchedFlags>, String> {
        let fetches = self
            .uid_fetch(uid_set, "(UID FLAGS)")
            .map_err(|e| format!("同步标记失败: {e}"))?;
        let mut out = Vec::new();
        for f in fetches.iter() {
            if let Some(uid) = f.uid {
                let flags = f.flags();
                let is_read = flags.iter().any(|fl| matches!(fl, Flag::Seen));
                let is_starred = flags.iter().any(|fl| matches!(fl, Flag::Flagged));
                out.push(FetchedFlags {
                    uid,
                    is_read,
                    is_starred,
                });
            }
        }
        Ok(out)
    }

    fn fetch_bodies_batch(
        &mut self,
        uid_set: &str,
        headers_only: bool,
    ) -> Result<Vec<FetchedRaw>, String> {
        let query = if headers_only {
            "(UID FLAGS BODY.PEEK[HEADER])"
        } else {
            "(UID FLAGS BODY.PEEK[])"
        };
        let fetches = self
            .uid_fetch(uid_set, query)
            .map_err(|e| format!("拉取邮件内容失败: {e}"))?;
        let mut out = Vec::new();
        for f in fetches.iter() {
            let Some(uid) = f.uid else { continue };
            let flags = f.flags();
            let is_read = flags.iter().any(|fl| matches!(fl, Flag::Seen));
            let is_starred = flags.iter().any(|fl| matches!(fl, Flag::Flagged));
            let bytes = if headers_only {
                f.header().or_else(|| f.body()).unwrap_or(&[])
            } else {
                f.body().or_else(|| f.header()).unwrap_or(&[])
            };
            out.push(FetchedRaw {
                uid,
                is_read,
                is_starred,
                body: bytes.to_vec(),
            });
        }
        Ok(out)
    }

    fn store_flags(&mut self, uid_set: &str, op: &str) -> Result<(), String> {
        self.uid_store(uid_set, op)
            .map_err(|e| format!("更新邮件标记失败: {e}"))?;
        Ok(())
    }

    fn copy_uids(&mut self, uid_set: &str, dest_path: &str) -> Result<(), String> {
        self.uid_copy(uid_set, dest_path)
            .map_err(|e| format!("移动邮件到 {dest_path} 失败: {e}"))?;
        Ok(())
    }

    fn expunge_box(&mut self) -> Result<(), String> {
        self.expunge().map_err(|e| format!("清理已删除邮件失败: {e}"))?;
        Ok(())
    }
}

async fn resolve_auth_material(
    store: &AppStore,
    oauth: &OAuthManager,
    acc: &AccountPublic,
) -> Result<ImapAuthMaterial, String> {
    let secret_value = if acc.auth_type == "oauth2" {
        oauth
            .ensure_fresh_access_token(store, &acc.id, &acc.oauth_provider)
            .await?
    } else {
        store.get_account_secret(&acc.id)?.password
    };
    Ok(ImapAuthMaterial {
        host: acc.imap_host.clone(),
        port: acc.imap_port,
        security: acc.imap_security.clone(),
        auth_type: acc.auth_type.clone(),
        email: acc.email.clone(),
        username: acc.username.clone(),
        secret_value,
    })
}

pub async fn test_password_connection(
    host: String,
    port: u16,
    security: String,
    username: String,
    email: String,
    password: String,
) -> Result<(), String> {
    let mat = ImapAuthMaterial {
        host,
        port,
        security,
        auth_type: "password".to_string(),
        email,
        username,
        secret_value: password,
    };
    tokio::task::spawn_blocking(move || with_imap_session(&mat, |_s| Ok(())))
        .await
        .map_err(|e| e.to_string())?
}

fn clean_snippet(text: &str) -> String {
    let collapsed: String = text
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let mut out = String::new();
    for ch in collapsed.chars().take(160) {
        out.push(ch);
    }
    out
}

fn strip_html_tags(html: &str) -> String {
    let mut out = String::with_capacity(html.len() / 2);
    let mut in_tag = false;
    let mut in_skip = false;
    let lower = html.to_lowercase();
    let bytes = html.as_bytes();
    let lbytes = lower.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if !in_tag && bytes[i] == b'<' {
            if lbytes[i..].starts_with(b"<script") || lbytes[i..].starts_with(b"<style") {
                in_skip = true;
            } else if lbytes[i..].starts_with(b"</script") || lbytes[i..].starts_with(b"</style") {
                in_skip = false;
            }
            in_tag = true;
            i += 1;
            continue;
        }
        if in_tag {
            if bytes[i] == b'>' {
                in_tag = false;
                out.push(' ');
            }
            i += 1;
            continue;
        }
        if !in_skip {
            let ch = html[i..].chars().next().unwrap_or(' ');
            out.push(ch);
            i += ch.len_utf8();
        } else {
            i += 1;
        }
    }
    out
}

pub(crate) struct ParsedEmail {
    pub(crate) message_id: String,
    pub(crate) thread_key: String,
    pub(crate) subject: String,
    pub(crate) from_name: String,
    pub(crate) from_email: String,
    pub(crate) to_list: Vec<String>,
    pub(crate) cc_list: Vec<String>,
    pub(crate) reply_to: String,
    pub(crate) date_ts: i64,
    pub(crate) snippet: String,
    pub(crate) body_text: String,
    pub(crate) body_html: String,
    pub(crate) attachments: Vec<AttachmentMeta>,
}

pub(crate) fn parse_raw_email(raw: &[u8], full_body: bool) -> ParsedEmail {
    let Some(msg) = MessageParser::default().parse(raw) else {
        return ParsedEmail {
            message_id: String::new(),
            thread_key: String::new(),
            subject: "(无法解析主题)".to_string(),
            from_name: String::new(),
            from_email: String::new(),
            to_list: Vec::new(),
            cc_list: Vec::new(),
            reply_to: String::new(),
            date_ts: chrono::Utc::now().timestamp(),
            snippet: String::new(),
            body_text: String::new(),
            body_html: String::new(),
            attachments: Vec::new(),
        };
    };

    let subject = msg.subject().unwrap_or("(无主题)").to_string();
    let message_id = msg.message_id().unwrap_or("").to_string();
    let thread_key = msg
        .references()
        .as_text()
        .or_else(|| msg.in_reply_to().as_text())
        .map(|s| s.to_string())
        .unwrap_or_else(|| {
            if !message_id.is_empty() {
                message_id.clone()
            } else {
                subject.clone()
            }
        });

    let (from_name, from_email) = msg
        .from()
        .and_then(|al| al.first())
        .map(|a| {
            let email = a.address().unwrap_or("").to_string();
            let name = a
                .name()
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(|| email.split('@').next().unwrap_or(""))
                .to_string();
            (name, email)
        })
        .unwrap_or_default();

    let extract_addrs = |opt: Option<&mail_parser::Address<'_>>| -> Vec<String> {
        let Some(al) = opt else { return Vec::new() };
        al.iter()
            .filter_map(|a| {
                let addr = a.address()?;
                if let Some(name) = a.name().filter(|s| !s.trim().is_empty()) {
                    Some(format!("{name} <{addr}>"))
                } else {
                    Some(addr.to_string())
                }
            })
            .collect()
    };

    let to_list = extract_addrs(msg.to());
    let cc_list = extract_addrs(msg.cc());
    let reply_to = msg
        .reply_to()
        .and_then(|al| al.first())
        .and_then(|a| a.address())
        .unwrap_or("")
        .to_string();
    let date_ts = msg
        .date()
        .map(|d| d.to_timestamp())
        .unwrap_or_else(|| chrono::Utc::now().timestamp());

    let mut body_text = String::new();
    let mut body_html = String::new();
    let mut attachments = Vec::new();
    let mut cid_map: Vec<(String, String)> = Vec::new();

    if full_body {
        body_text = msg
            .body_text(0)
            .map(|c| c.to_string())
            .unwrap_or_default();
        body_html = msg
            .body_html(0)
            .map(|c| c.to_string())
            .unwrap_or_default();

        for (idx, part) in msg.attachments().enumerate() {
            let ct = part
                .content_type()
                .map(|c| match c.subtype() {
                    Some(sub) => format!("{}/{sub}", c.ctype()),
                    None => c.ctype().to_string(),
                })
                .unwrap_or_else(|| "application/octet-stream".to_string());
            let bytes = part.contents();
            if let Some(cid) = part.content_id() {
                let clean_cid = cid.trim_matches(['<', '>', ' ']).to_string();
                if !clean_cid.is_empty() && bytes.len() <= 2 * 1024 * 1024 {
                    let data_url = format!("data:{ct};base64,{}", STANDARD.encode(bytes));
                    cid_map.push((clean_cid, data_url));
                }
            }
            let filename = part
                .attachment_name()
                .map(|s| s.to_string())
                .unwrap_or_else(|| format!("attachment-{}", idx + 1));
            let is_inline = part
                .content_disposition()
                .map(|d| d.ctype().eq_ignore_ascii_case("inline"))
                .unwrap_or(false)
                && part.content_id().is_some();
            if !is_inline {
                attachments.push(AttachmentMeta {
                    index: idx,
                    filename,
                    content_type: ct,
                    size: bytes.len(),
                });
            }
        }

        for (cid, data_url) in cid_map {
            body_html = body_html.replace(&format!("cid:{cid}"), &data_url);
            body_html = body_html.replace(&format!("CID:{cid}"), &data_url);
        }
    }

    let snippet = if !body_text.trim().is_empty() {
        clean_snippet(&body_text)
    } else if !body_html.trim().is_empty() {
        clean_snippet(&strip_html_tags(&body_html))
    } else {
        String::new()
    };

    ParsedEmail {
        message_id,
        thread_key,
        subject,
        from_name,
        from_email,
        to_list,
        cc_list,
        reply_to,
        date_ts,
        snippet,
        body_text,
        body_html,
        attachments,
    }
}

pub async fn sync_account(
    store: Arc<AppStore>,
    oauth: Arc<OAuthManager>,
    account_id: String,
    events_tx: broadcast::Sender<SseEvent>,
) -> Result<(), String> {
    sync_account_with_mode(store, oauth, account_id, events_tx, false).await
}

pub async fn sync_account_with_mode(
    store: Arc<AppStore>,
    oauth: Arc<OAuthManager>,
    account_id: String,
    events_tx: broadcast::Sender<SseEvent>,
    full: bool,
) -> Result<(), String> {
    let Some(acc) = store.get_account(&account_id)? else {
        return Err("账户不存在".to_string());
    };
    if !acc.enabled {
        return Ok(());
    }

    let _ = events_tx.send(SseEvent {
        kind: "sync_status".to_string(),
        payload: serde_json::json!({
            "accountId": account_id,
            "syncing": true,
            "stage": "connecting",
            "error": ""
        }),
    });

    let is_google_oauth = acc.auth_type == "oauth2" && acc.oauth_provider == "google";
    if is_google_oauth && acc.imap_host == "gmail-api" {
        let res = crate::gmail_api::sync_account(
            Arc::clone(&store),
            Arc::clone(&oauth),
            account_id.clone(),
            events_tx.clone(),
            full,
        )
        .await;
        return match res {
            Ok(()) => {
                let _ = store.set_account_sync_result(&account_id, "");
                let _ = events_tx.send(SseEvent {
                    kind: "sync_status".to_string(),
                    payload: serde_json::json!({
                        "accountId": account_id,
                        "syncing": false,
                        "stage": "done",
                        "error": ""
                    }),
                });
                Ok(())
            }
            Err(e) => {
                log_app(&store.data_dir, &format!("gmail api sync failed ({account_id}): {e}"));
                let _ = store.set_account_sync_result(&account_id, &e);
                let _ = events_tx.send(SseEvent {
                    kind: "sync_status".to_string(),
                    payload: serde_json::json!({
                        "accountId": account_id,
                        "syncing": false,
                        "stage": "error",
                        "error": e
                    }),
                });
                Err(e)
            }
        };
    }

    let mat = match resolve_auth_material(&store, &oauth, &acc).await {
        Ok(m) => m,
        Err(e) => {
            let _ = store.set_account_sync_result(&account_id, &e);
            let _ = events_tx.send(SseEvent {
                kind: "sync_status".to_string(),
                payload: serde_json::json!({
                    "accountId": account_id,
                    "syncing": false,
                    "stage": "error",
                    "error": e
                }),
            });
            return Err(e);
        }
    };

    let token_for_fallback = if is_google_oauth {
        Some(mat.secret_value.clone())
    } else {
        None
    };

    let store_bg = Arc::clone(&store);
    let aid_bg = account_id.clone();
    let tx_bg = events_tx.clone();
    let mut sync_res = tokio::task::spawn_blocking(move || {
        with_imap_session(&mat, |session| {
            let listed = session.list_all_folders()?;
            let mut folder_tuples: Vec<(String, String, String)> = Vec::new();
            for lf in &listed {
                if lf.noselect {
                    continue;
                }
                let display = match lf.folder_type.as_str() {
                    "inbox" => "收件箱".to_string(),
                    _ => lf
                        .decoded_name
                        .rsplit(['/', '.'])
                        .next()
                        .unwrap_or(&lf.decoded_name)
                        .to_string(),
                };
                folder_tuples.push((display, lf.raw_name.clone(), lf.folder_type.clone()));
            }
            if folder_tuples.is_empty() {
                folder_tuples.push(("收件箱".to_string(), "INBOX".to_string(), "inbox".to_string()));
            }
            let folders = store_bg.upsert_folders(&aid_bg, &folder_tuples)?;

            let mut target_folders: Vec<Folder> = folders
                .iter()
                .filter(|f| {
                    matches!(
                        f.folder_type.as_str(),
                        "inbox" | "sent" | "drafts" | "archive" | "trash" | "spam"
                    )
                })
                .cloned()
                .collect();
            target_folders.sort_by_key(|f| match f.folder_type.as_str() {
                "inbox" => 0,
                "sent" => 1,
                "drafts" => 2,
                "archive" => 3,
                "spam" => 4,
                "trash" => 5,
                _ => 6,
            });

            let cfg_limit = store_bg.get_settings().sync_limit.clamp(5, 200) as usize;
            for folder in target_folders {
                let is_inbox = folder.folder_type == "inbox";
                let (max_window, full_body_limit) = if full {
                    (
                        if is_inbox { 80usize.max(cfg_limit) } else { 30usize },
                        if is_inbox { 25usize } else { 10usize },
                    )
                } else {
                    (cfg_limit, cfg_limit.min(25))
                };

                if session.select_box(&folder.path).is_err() {
                    continue;
                }
                let all_uids = session.search_all_uids().unwrap_or_default();
                if all_uids.is_empty() {
                    let _ = store_bg.update_folder_counts(&folder.id);
                    continue;
                }
                let start_idx = all_uids.len().saturating_sub(max_window);
                let window_uids: Vec<u32> = all_uids[start_idx..].to_vec();

                let existing_vec = store_bg.existing_folder_uids(&folder.id).unwrap_or_default();
                let existing_map: HashMap<u32, (bool, bool)> = existing_vec
                    .into_iter()
                    .map(|(u, r, s)| (u, (r, s)))
                    .collect();
                let existing_set: HashSet<u32> = existing_map.keys().copied().collect();

                // 1) Update flags on already-cached UIDs inside the window
                let cached_uids: Vec<u32> = window_uids
                    .iter()
                    .copied()
                    .filter(|u| existing_set.contains(u))
                    .collect();
                if !cached_uids.is_empty() {
                    let uid_str = cached_uids
                        .iter()
                        .map(|u| u.to_string())
                        .collect::<Vec<_>>()
                        .join(",");
                    if let Ok(flags) = session.fetch_flags_batch(&uid_str) {
                        for ff in flags {
                            if let Some(&(old_r, old_s)) = existing_map.get(&ff.uid) {
                                if old_r != ff.is_read || old_s != ff.is_starred {
                                    let _ = store_bg.update_message_flags_by_uid(
                                        &folder.id,
                                        ff.uid,
                                        ff.is_read,
                                        ff.is_starred,
                                    );
                                }
                            }
                        }
                    }
                }

                // 2) Fetch new UIDs (newest full_body_limit with BODY.PEEK[], older with HEADER)
                let new_uids: Vec<u32> = window_uids
                    .iter()
                    .copied()
                    .filter(|u| !existing_set.contains(u))
                    .collect();
                if !new_uids.is_empty() {
                    let split_at = new_uids.len().saturating_sub(full_body_limit);
                    let header_uids = &new_uids[..split_at];
                    let body_uids = &new_uids[split_at..];

                    for chunk in header_uids.chunks(20) {
                        let uid_str = chunk
                            .iter()
                            .map(|u| u.to_string())
                            .collect::<Vec<_>>()
                            .join(",");
                        if let Ok(raws) = session.fetch_bodies_batch(&uid_str, true) {
                            for raw in raws {
                                let p = parse_raw_email(&raw.body, false);
                                let _ = store_bg.upsert_message(
                                    &aid_bg,
                                    &folder.id,
                                    raw.uid,
                                    &p.message_id,
                                    &p.thread_key,
                                    &p.subject,
                                    &p.from_name,
                                    &p.from_email,
                                    &p.to_list,
                                    &p.cc_list,
                                    &p.reply_to,
                                    p.date_ts,
                                    &p.snippet,
                                    "",
                                    "",
                                    raw.is_read,
                                    raw.is_starred,
                                    &[],
                                    false,
                                );
                            }
                        }
                    }

                    for chunk in body_uids.chunks(10) {
                        let uid_str = chunk
                            .iter()
                            .map(|u| u.to_string())
                            .collect::<Vec<_>>()
                            .join(",");
                        if let Ok(raws) = session.fetch_bodies_batch(&uid_str, false) {
                            for raw in raws {
                                let p = parse_raw_email(&raw.body, true);
                                let _ = store_bg.upsert_message(
                                    &aid_bg,
                                    &folder.id,
                                    raw.uid,
                                    &p.message_id,
                                    &p.thread_key,
                                    &p.subject,
                                    &p.from_name,
                                    &p.from_email,
                                    &p.to_list,
                                    &p.cc_list,
                                    &p.reply_to,
                                    p.date_ts,
                                    &p.snippet,
                                    &p.body_text,
                                    &p.body_html,
                                    raw.is_read,
                                    raw.is_starred,
                                    &p.attachments,
                                    true,
                                );
                            }
                        }
                    }
                }

                let _ = store_bg.update_folder_counts(&folder.id);
                let _ = tx_bg.send(SseEvent {
                    kind: "messages_updated".to_string(),
                    payload: serde_json::json!({ "accountId": aid_bg, "folderId": folder.id }),
                });
            }

            Ok(())
        })
    })
    .await
    .map_err(|e| e.to_string())?;

    if let Err(ref orig_err) = sync_res {
        if let Some(tok) = token_for_fallback {
            let looks_imap_auth_fail = orig_err.contains("AUTHENTICATIONFAILED")
                || orig_err.contains("Invalid credentials")
                || orig_err.contains("OAuth2 登录失败")
                || orig_err.contains("IMAP");
            if looks_imap_auth_fail {
                match crate::gmail_api::probe_profile(&tok).await {
                    Ok(_) => {
                        let _ = store.set_account_transport(&account_id, "gmail-api", "gmail-api");
                        log_app(
                            &store.data_dir,
                            &format!(
                                "Google IMAP rejected ({account_id}); auto-switched account to Gmail REST API"
                            ),
                        );
                        sync_res = crate::gmail_api::sync_account(
                            Arc::clone(&store),
                            Arc::clone(&oauth),
                            account_id.clone(),
                            events_tx.clone(),
                            full,
                        )
                        .await;
                    }
                    Err(diag) => {
                        sync_res = Err(format!("{orig_err} ｜ {diag}"));
                    }
                }
            }
        }
    }

    match sync_res {
        Ok(()) => {
            let _ = store.set_account_sync_result(&account_id, "");
            let _ = events_tx.send(SseEvent {
                kind: "sync_status".to_string(),
                payload: serde_json::json!({
                    "accountId": account_id,
                    "syncing": false,
                    "stage": "done",
                    "error": ""
                }),
            });
            Ok(())
        }
        Err(e) => {
            log_app(&store.data_dir, &format!("sync failed ({account_id}): {e}"));
            let _ = store.set_account_sync_result(&account_id, &e);
            let _ = events_tx.send(SseEvent {
                kind: "sync_status".to_string(),
                payload: serde_json::json!({
                    "accountId": account_id,
                    "syncing": false,
                    "stage": "error",
                    "error": e
                }),
            });
            Err(e)
        }
    }
}

pub async fn fetch_message_body_on_demand(
    store: &AppStore,
    oauth: &OAuthManager,
    message_id: &str,
) -> Result<(), String> {
    let Some(detail) = store.get_message_detail(message_id)? else {
        return Err("邮件不存在".to_string());
    };
    if detail.body_fetched {
        return Ok(());
    }
    let Some(acc) = store.get_account(&detail.account_id)? else {
        return Err("账户不存在".to_string());
    };
    let Some(folder) = store.get_folder(&detail.folder_id)? else {
        return Err("文件夹不存在".to_string());
    };
    let raw_bytes = if acc.auth_type == "oauth2"
        && acc.oauth_provider == "google"
        && acc.imap_host == "gmail-api"
    {
        let tok = oauth
            .ensure_fresh_access_token(store, &acc.id, "google")
            .await?;
        let rid = store.get_message_remote_id(message_id)?;
        crate::gmail_api::fetch_raw_message(&tok, &rid).await?
    } else {
        let mat = resolve_auth_material(store, oauth, &acc).await?;
        let uid = detail.uid;
        let path = folder.path;

        tokio::task::spawn_blocking(move || {
            with_imap_session(&mat, |session| {
                session.select_box(&path)?;
                let mut raws = session.fetch_bodies_batch(&uid.to_string(), false)?;
                Ok(raws.pop().map(|r| r.body).unwrap_or_default())
            })
        })
        .await
        .map_err(|e| e.to_string())??
    };

    if !raw_bytes.is_empty() {
        let p = parse_raw_email(&raw_bytes, true);
        store.update_message_body(
            message_id,
            &p.snippet,
            &p.body_text,
            &p.body_html,
            &p.attachments,
        )?;
    }
    Ok(())
}

pub async fn fetch_attachment_bytes(
    store: &AppStore,
    oauth: &OAuthManager,
    message_id: &str,
    attachment_idx: usize,
) -> Result<(String, String, Vec<u8>), String> {
    let Some(detail) = store.get_message_detail(message_id)? else {
        return Err("邮件不存在".to_string());
    };
    let Some(acc) = store.get_account(&detail.account_id)? else {
        return Err("账户不存在".to_string());
    };
    let Some(folder) = store.get_folder(&detail.folder_id)? else {
        return Err("文件夹不存在".to_string());
    };
    let raw_bytes = if acc.auth_type == "oauth2"
        && acc.oauth_provider == "google"
        && acc.imap_host == "gmail-api"
    {
        let tok = oauth
            .ensure_fresh_access_token(store, &acc.id, "google")
            .await?;
        let rid = store.get_message_remote_id(message_id)?;
        crate::gmail_api::fetch_raw_message(&tok, &rid).await?
    } else {
        let mat = resolve_auth_material(store, oauth, &acc).await?;
        let uid = detail.uid;
        let path = folder.path;

        tokio::task::spawn_blocking(move || {
            with_imap_session(&mat, |session| {
                session.select_box(&path)?;
                let mut raws = session.fetch_bodies_batch(&uid.to_string(), false)?;
                Ok(raws.pop().map(|r| r.body).unwrap_or_default())
            })
        })
        .await
        .map_err(|e| e.to_string())??
    };

    let msg = MessageParser::default()
        .parse(&raw_bytes)
        .ok_or_else(|| "无法解析邮件附件".to_string())?;
    let part = msg
        .attachment(attachment_idx)
        .ok_or_else(|| "附件不存在".to_string())?;
    let ct = part
        .content_type()
        .map(|c| match c.subtype() {
            Some(sub) => format!("{}/{sub}", c.ctype()),
            None => c.ctype().to_string(),
        })
        .unwrap_or_else(|| "application/octet-stream".to_string());
    let filename = part
        .attachment_name()
        .map(|s| s.to_string())
        .unwrap_or_else(|| format!("attachment-{}", attachment_idx + 1));
    Ok((filename, ct, part.contents().to_vec()))
}

pub async fn sync_triage_to_imap(
    store: Arc<AppStore>,
    oauth: Arc<OAuthManager>,
    action: String,
    message_ids: Vec<String>,
    target_folder_id: String,
) -> Result<(), String> {
    let targets = store.get_triage_targets(&message_ids)?;
    sync_triage_targets_to_imap(store, oauth, action, targets, target_folder_id).await
}

pub async fn sync_triage_targets_to_imap(
    store: Arc<AppStore>,
    oauth: Arc<OAuthManager>,
    action: String,
    targets: Vec<TriageTarget>,
    target_folder_id: String,
) -> Result<(), String> {
    if targets.is_empty() {
        return Ok(());
    }
    let mut grouped: HashMap<(String, String), Vec<(u32, String)>> = HashMap::new();
    for t in targets {
        grouped
            .entry((t.account_id, t.folder_id))
            .or_default()
            .push((t.uid, t.remote_id));
    }

    let mut handles = Vec::with_capacity(grouped.len());
    for ((aid, fid), items) in grouped {
        let store_t = Arc::clone(&store);
        let oauth_t = Arc::clone(&oauth);
        let action_t = action.clone();
        let dest_fid = target_folder_id.clone();
        handles.push(tokio::spawn(async move {
            let res: Result<(), String> = async {
                let Some(acc) = store_t.get_account(&aid)? else {
                    return Ok(());
                };
                let Some(folder) = store_t.get_folder(&fid)? else {
                    return Ok(());
                };
                if acc.auth_type == "oauth2"
                    && acc.oauth_provider == "google"
                    && acc.imap_host == "gmail-api"
                {
                    let tok = oauth_t
                        .ensure_fresh_access_token(&store_t, &acc.id, "google")
                        .await?;
                    let gmail_ids: Vec<String> = items
                        .into_iter()
                        .map(|(_, rid)| rid)
                        .filter(|id| !id.is_empty())
                        .collect();
                    let target_label = if action_t == "move" && !dest_fid.is_empty() {
                        store_t.get_folder(&dest_fid)?.map(|f| f.path)
                    } else {
                        None
                    };
                    return crate::gmail_api::apply_triage(
                        &tok,
                        &action_t,
                        &gmail_ids,
                        target_label.as_deref(),
                    )
                    .await;
                }
                let uids: Vec<u32> = items.into_iter().map(|(u, _)| u).collect();
                let mat = resolve_auth_material(&store_t, &oauth_t, &acc).await?;
                let dest_path = match action_t.as_str() {
                    "archive" => store_t.find_folder_by_type(&aid, "archive")?.map(|f| f.path),
                    "trash" => store_t.find_folder_by_type(&aid, "trash")?.map(|f| f.path),
                    "move" if !dest_fid.is_empty() => store_t.get_folder(&dest_fid)?.map(|f| f.path),
                    _ => None,
                };
                let action_bg = action_t.clone();
                let src_path = folder.path;

                tokio::task::spawn_blocking(move || {
                    with_imap_session(&mat, |session| {
                        session.select_box(&src_path)?;
                        for chunk in uids.chunks(100) {
                            let uid_str = chunk
                                .iter()
                                .map(|u| u.to_string())
                                .collect::<Vec<_>>()
                                .join(",");
                            match action_bg.as_str() {
                                "read" => session.store_flags(&uid_str, "+FLAGS (\\Seen)")?,
                                "unread" => session.store_flags(&uid_str, "-FLAGS (\\Seen)")?,
                                "star" => session.store_flags(&uid_str, "+FLAGS (\\Flagged)")?,
                                "unstar" => session.store_flags(&uid_str, "-FLAGS (\\Flagged)")?,
                                "delete" => {
                                    session.store_flags(&uid_str, "+FLAGS (\\Deleted)")?;
                                }
                                "archive" | "trash" | "move" => {
                                    if let Some(ref dp) = dest_path {
                                        session.copy_uids(&uid_str, dp)?;
                                    }
                                    session.store_flags(&uid_str, "+FLAGS (\\Deleted)")?;
                                }
                                _ => {}
                            }
                        }
                        if matches!(action_bg.as_str(), "delete" | "archive" | "trash" | "move") {
                            let _ = session.expunge_box();
                        }
                        Ok(())
                    })
                })
                .await
                .map_err(|e| e.to_string())?
            }
            .await;

            if let Err(e) = res {
                log_app(
                    &store_t.data_dir,
                    &format!("triage sync failed ({aid}/{action_t}): {e}"),
                );
            }
        }));
    }
    for h in handles {
        let _ = h.await;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_decode_modified_utf7() {
        assert_eq!(decode_modified_utf7("INBOX"), "INBOX");
        assert_eq!(decode_modified_utf7("&XfJT0ZAB-"), "已发送");
        assert_eq!(decode_modified_utf7("A&-B"), "A&B");
    }

    #[test]
    fn test_classify_folder_type() {
        assert_eq!(classify_folder_type(&[], "INBOX"), "inbox");
        assert_eq!(classify_folder_type(&["\\Sent".to_string()], "Custom"), "sent");
        assert_eq!(classify_folder_type(&[], "[Gmail]/Trash"), "trash");
        assert_eq!(classify_folder_type(&[], "已发送"), "sent");
        assert_eq!(classify_folder_type(&[], "Work"), "folder");
    }
}
