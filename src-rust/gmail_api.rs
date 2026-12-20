use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Duration;

use base64::engine::general_purpose::{URL_SAFE, URL_SAFE_NO_PAD};
use base64::Engine;
use serde::Deserialize;
use tokio::sync::broadcast;

use crate::imap_client::parse_raw_email;
use crate::models::{Folder, SseEvent};
use crate::oauth::OAuthManager;
use crate::store::AppStore;

const GMAIL_API_BASE: &str = "https://gmail.googleapis.com/gmail/v1/users/me";

fn build_client(timeout_secs: u64) -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(timeout_secs))
        .build()
        .map_err(|e| format!("初始化 HTTP 客户端失败: {e}"))
}

/// Deterministic FNV-1a 31-bit non-zero hash used as synthetic `messages.uid` for Gmail REST IDs.
pub fn gmail_id_to_uid(gmail_id: &str) -> u32 {
    let mut hash: u32 = 2166136261;
    for b in gmail_id.bytes() {
        hash ^= b as u32;
        hash = hash.wrapping_mul(16777619);
    }
    let masked = hash & 0x7fff_ffff;
    if masked == 0 {
        1
    } else {
        masked
    }
}

pub fn decode_gmail_base64url(input: &str) -> Result<Vec<u8>, String> {
    let cleaned: String = input
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '=')
        .collect();
    URL_SAFE_NO_PAD
        .decode(cleaned.as_bytes())
        .or_else(|_| URL_SAFE.decode(cleaned.as_bytes()))
        .map_err(|e| format!("解码 Gmail 邮件内容失败: {e}"))
}

pub fn classify_gmail_label(id: &str, name: &str) -> Option<(String, String)> {
    match id {
        "INBOX" => Some(("收件箱".to_string(), "inbox".to_string())),
        "SENT" => Some(("已发送".to_string(), "sent".to_string())),
        "DRAFT" => Some(("草稿".to_string(), "drafts".to_string())),
        "TRASH" => Some(("废纸篓".to_string(), "trash".to_string())),
        "SPAM" => Some(("垃圾邮件".to_string(), "spam".to_string())),
        "STARRED" => Some(("星标邮件".to_string(), "starred".to_string())),
        "UNREAD" | "IMPORTANT" | "CHAT" | "YELLOW_STAR" | "ORANGE_STAR" | "RED_STAR"
        | "PURPLE_STAR" | "BLUE_STAR" | "GREEN_STAR" => None,
        _ if id.starts_with("CATEGORY_") => None,
        _ => {
            let trimmed = name.trim();
            if trimmed.is_empty() {
                None
            } else {
                Some((trimmed.to_string(), "folder".to_string()))
            }
        }
    }
}

pub fn diagnose_gmail_api_error(status: u16, body: &str) -> String {
    let (msg, reason) = if let Ok(v) = serde_json::from_str::<serde_json::Value>(body) {
        let m = v
            .pointer("/error/message")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string();
        let r = v
            .pointer("/error/errors/0/reason")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string();
        let status_code = v
            .pointer("/error/status")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string();
        let combined_reason = if !r.is_empty() { r } else { status_code };
        (m, combined_reason)
    } else {
        let truncated: String = body.trim().chars().take(240).collect();
        (truncated, String::new())
    };

    let msg_display = if msg.is_empty() {
        format!("HTTP {status}")
    } else {
        msg.clone()
    };
    let lower_msg = msg.to_ascii_lowercase();
    let lower_reason = reason.to_ascii_lowercase();

    if lower_reason == "accessnotconfigured"
        || lower_msg.contains("has not been used in project")
        || lower_msg.contains("is disabled")
    {
        return format!(
            "该 Google Workspace 账号禁止了 IMAP 协议，且当前 OAuth 项目尚未启用 Gmail API（启用后即可自动走 HTTPS 收发邮件，无需 IMAP）。原始提示：{msg_display}"
        );
    }
    if lower_reason == "insufficientpermissions"
        || lower_msg.contains("access_token_scope_insufficient")
        || lower_msg.contains("insufficient authentication scopes")
    {
        return "Google 授权缺少 Gmail 邮件权限，请删除该账号后重新点击 Google 登录并勾选全部邮件权限。".to_string();
    }
    if lower_reason == "failedprecondition" || lower_msg.contains("mail service not enabled") {
        return format!("Google 服务器返回该账号未开通 Gmail 邮箱服务：{msg_display}");
    }
    if status == 401 || lower_reason == "autherror" {
        return format!("Google OAuth 令牌失效或已被组织策略吊销，请重新授权：{msg_display}");
    }
    format!("Gmail API 请求失败 ({status})：{msg_display}")
}

fn decode_html_entities(input: &str) -> String {
    input
        .replace("&#39;", "'")
        .replace("&#x27;", "'")
        .replace("&quot;", "\"")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&nbsp;", " ")
        .replace("&amp;", "&")
}

fn split_address_header(raw: &str) -> (String, String) {
    let s = raw.trim();
    if let (Some(lt), Some(gt)) = (s.rfind('<'), s.rfind('>')) {
        if gt > lt {
            let email = s[lt + 1..gt].trim().to_string();
            let name = s[..lt].trim().trim_matches('"').trim().to_string();
            let final_name = if name.is_empty() {
                email.split('@').next().unwrap_or("").to_string()
            } else {
                name
            };
            return (final_name, email);
        }
    }
    let email = s.trim_matches('"').trim().to_string();
    let name = email.split('@').next().unwrap_or("").to_string();
    (name, email)
}

fn split_address_list(raw: &str) -> Vec<String> {
    raw.split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .collect()
}

#[derive(Debug, Deserialize)]
struct ProfileResp {
    #[serde(default, rename = "emailAddress")]
    email_address: String,
}

#[derive(Debug, Deserialize)]
struct LabelsResp {
    #[serde(default)]
    labels: Vec<GmailLabel>,
}

#[derive(Debug, Deserialize)]
struct GmailLabel {
    #[serde(default)]
    id: String,
    #[serde(default)]
    name: String,
}

#[derive(Debug, Deserialize)]
struct MessageListResp {
    #[serde(default)]
    messages: Vec<MessageRef>,
}

#[derive(Debug, Deserialize)]
struct MessageRef {
    #[serde(default)]
    id: String,
}

#[derive(Debug, Deserialize)]
struct GmailMessage {
    #[serde(default)]
    id: String,
    #[serde(default, rename = "threadId")]
    thread_id: String,
    #[serde(default, rename = "labelIds")]
    label_ids: Vec<String>,
    #[serde(default)]
    snippet: String,
    #[serde(default, rename = "internalDate")]
    internal_date: String,
    #[serde(default)]
    raw: String,
    #[serde(default)]
    payload: Option<GmailPayload>,
}

#[derive(Debug, Deserialize)]
struct GmailPayload {
    #[serde(default)]
    headers: Vec<GmailHeader>,
}

#[derive(Debug, Deserialize)]
struct GmailHeader {
    #[serde(default)]
    name: String,
    #[serde(default)]
    value: String,
}

pub async fn probe_profile(access_token: &str) -> Result<String, String> {
    let client = build_client(15)?;
    let resp = client
        .get(format!("{GMAIL_API_BASE}/profile"))
        .bearer_auth(access_token)
        .send()
        .await
        .map_err(|e| format!("连接 Gmail API 失败: {e}"))?;
    let status = resp.status().as_u16();
    let body = resp.text().await.unwrap_or_default();
    if !(200..300).contains(&status) {
        return Err(diagnose_gmail_api_error(status, &body));
    }
    let parsed: ProfileResp =
        serde_json::from_str(&body).map_err(|e| format!("解析 Gmail 资料响应失败: {e}"))?;
    Ok(parsed.email_address)
}

async fn list_message_ids(
    client: &reqwest::Client,
    access_token: &str,
    label_id: &str,
    max_results: usize,
    q: Option<&str>,
) -> Result<Vec<String>, String> {
    let mut req = client
        .get(format!("{GMAIL_API_BASE}/messages"))
        .bearer_auth(access_token)
        .query(&[
            ("labelIds", label_id.to_string()),
            ("maxResults", max_results.to_string()),
        ]);
    if let Some(query) = q {
        req = req.query(&[("q", query)]);
    }
    let resp = req
        .send()
        .await
        .map_err(|e| format!("拉取 Gmail 邮件列表失败: {e}"))?;
    let status = resp.status().as_u16();
    let body = resp.text().await.unwrap_or_default();
    if !(200..300).contains(&status) {
        return Err(diagnose_gmail_api_error(status, &body));
    }
    let parsed: MessageListResp =
        serde_json::from_str(&body).map_err(|e| format!("解析 Gmail 邮件列表失败: {e}"))?;
    Ok(parsed.messages.into_iter().map(|m| m.id).collect())
}

async fn fetch_message_json(
    client: &reqwest::Client,
    access_token: &str,
    gmail_id: &str,
    full_raw: bool,
) -> Result<GmailMessage, String> {
    let url = format!("{GMAIL_API_BASE}/messages/{gmail_id}");
    let req = if full_raw {
        client
            .get(&url)
            .bearer_auth(access_token)
            .query(&[("format", "raw")])
    } else {
        client.get(&url).bearer_auth(access_token).query(&[
            ("format", "metadata"),
            ("metadataHeaders", "From"),
            ("metadataHeaders", "To"),
            ("metadataHeaders", "Cc"),
            ("metadataHeaders", "Reply-To"),
            ("metadataHeaders", "Subject"),
            ("metadataHeaders", "Date"),
            ("metadataHeaders", "Message-ID"),
        ])
    };
    let resp = req
        .send()
        .await
        .map_err(|e| format!("拉取 Gmail 邮件详情失败: {e}"))?;
    let status = resp.status().as_u16();
    let body = resp.text().await.unwrap_or_default();
    if !(200..300).contains(&status) {
        return Err(diagnose_gmail_api_error(status, &body));
    }
    serde_json::from_str::<GmailMessage>(&body).map_err(|e| format!("解析 Gmail 邮件详情失败: {e}"))
}

pub async fn fetch_raw_message(access_token: &str, gmail_id: &str) -> Result<Vec<u8>, String> {
    if gmail_id.trim().is_empty() {
        return Err("缺少 Gmail 邮件 ID".to_string());
    }
    let client = build_client(30)?;
    let msg = fetch_message_json(&client, access_token, gmail_id.trim(), true).await?;
    if msg.raw.is_empty() {
        return Err("Gmail API 未返回原始邮件内容".to_string());
    }
    decode_gmail_base64url(&msg.raw)
}

fn store_gmail_message(
    store: &AppStore,
    account_id: &str,
    folder_id: &str,
    msg: &GmailMessage,
    full_raw: bool,
) -> Result<(), String> {
    let uid = gmail_id_to_uid(&msg.id);
    let is_read = !msg.label_ids.iter().any(|l| l == "UNREAD");
    let is_starred = msg.label_ids.iter().any(|l| l == "STARRED");

    let mid = if full_raw && !msg.raw.is_empty() {
        let raw_bytes = decode_gmail_base64url(&msg.raw)?;
        let p = parse_raw_email(&raw_bytes, true);
        store.upsert_message(
            account_id,
            folder_id,
            uid,
            &p.message_id,
            if !p.thread_key.is_empty() {
                &p.thread_key
            } else {
                &msg.thread_id
            },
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
            is_read,
            is_starred,
            &p.attachments,
            true,
        )?
    } else {
        let mut hmap: HashMap<String, String> = HashMap::new();
        if let Some(ref payload) = msg.payload {
            for h in &payload.headers {
                hmap.insert(h.name.to_ascii_lowercase(), h.value.clone());
            }
        }
        let subject = hmap
            .get("subject")
            .cloned()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "(无主题)".to_string());
        let (from_name, from_email) = hmap
            .get("from")
            .map(|s| split_address_header(s))
            .unwrap_or_default();
        let to_list = hmap
            .get("to")
            .map(|s| split_address_list(s))
            .unwrap_or_default();
        let cc_list = hmap
            .get("cc")
            .map(|s| split_address_list(s))
            .unwrap_or_default();
        let reply_to = hmap
            .get("reply-to")
            .map(|s| split_address_header(s).1)
            .unwrap_or_default();
        let message_id = hmap.get("message-id").cloned().unwrap_or_default();
        let date_ts = msg
            .internal_date
            .parse::<i64>()
            .map(|ms| ms / 1000)
            .unwrap_or_else(|_| chrono::Utc::now().timestamp());
        let snippet = decode_html_entities(&msg.snippet);

        store.upsert_message(
            account_id,
            folder_id,
            uid,
            &message_id,
            &msg.thread_id,
            &subject,
            &from_name,
            &from_email,
            &to_list,
            &cc_list,
            &reply_to,
            date_ts,
            &snippet,
            "",
            "",
            is_read,
            is_starred,
            &[],
            false,
        )?
    };

    store.set_message_remote_id(&mid, &msg.id)?;
    Ok(())
}

pub async fn sync_account(
    store: Arc<AppStore>,
    oauth: Arc<OAuthManager>,
    account_id: String,
    events_tx: broadcast::Sender<SseEvent>,
    full: bool,
) -> Result<(), String> {
    let access_token = oauth
        .ensure_fresh_access_token(&store, &account_id, "google")
        .await?;
    let client = build_client(30)?;

    let labels_resp = client
        .get(format!("{GMAIL_API_BASE}/labels"))
        .bearer_auth(&access_token)
        .send()
        .await
        .map_err(|e| format!("拉取 Gmail 标签失败: {e}"))?;
    let l_status = labels_resp.status().as_u16();
    let l_body = labels_resp.text().await.unwrap_or_default();
    if !(200..300).contains(&l_status) {
        return Err(diagnose_gmail_api_error(l_status, &l_body));
    }
    let parsed_labels: LabelsResp =
        serde_json::from_str(&l_body).map_err(|e| format!("解析 Gmail 标签失败: {e}"))?;

    let mut folder_tuples: Vec<(String, String, String)> = Vec::new();
    let mut has_inbox = false;
    for lbl in parsed_labels.labels {
        if let Some((display, ftype)) = classify_gmail_label(&lbl.id, &lbl.name) {
            if ftype == "inbox" {
                has_inbox = true;
            }
            folder_tuples.push((display, lbl.id, ftype));
        }
    }
    if !has_inbox {
        folder_tuples.push(("收件箱".to_string(), "INBOX".to_string(), "inbox".to_string()));
    }

    let folders = store.upsert_folders(&account_id, &folder_tuples)?;
    let mut target_folders: Vec<Folder> = folders
        .into_iter()
        .filter(|f| {
            matches!(
                f.folder_type.as_str(),
                "inbox" | "sent" | "drafts" | "spam" | "trash"
            )
        })
        .collect();
    target_folders.sort_by_key(|f| match f.folder_type.as_str() {
        "inbox" => 0,
        "sent" => 1,
        "drafts" => 2,
        "spam" => 3,
        "trash" => 4,
        _ => 5,
    });

    let cfg_limit = store.get_settings().sync_limit.clamp(5, 200) as usize;
    for folder in target_folders {
        let is_inbox = folder.folder_type == "inbox";
        let (max_results, raw_limit) = if full {
            (
                if is_inbox { 60usize.max(cfg_limit) } else { 25usize },
                if is_inbox { 15usize } else { 8usize },
            )
        } else {
            (cfg_limit, cfg_limit.min(15))
        };

        let ids = match list_message_ids(&client, &access_token, &folder.path, max_results, None)
            .await
        {
            Ok(v) => v,
            Err(e) => {
                if is_inbox {
                    return Err(e);
                }
                continue;
            }
        };

        let existing_rows = store.existing_folder_remote_ids(&folder.id).unwrap_or_default();
        let existing_map: HashMap<String, (String, bool, bool)> = existing_rows
            .into_iter()
            .map(|(local_id, remote_id, is_read, is_starred)| {
                (remote_id, (local_id, is_read, is_starred))
            })
            .collect();

        if is_inbox && !existing_map.is_empty() {
            let unread_set: HashSet<String> =
                list_message_ids(&client, &access_token, "INBOX", 100, Some("is:unread"))
                    .await
                    .unwrap_or_default()
                    .into_iter()
                    .collect();
            let starred_set: HashSet<String> =
                list_message_ids(&client, &access_token, "INBOX", 100, Some("is:starred"))
                    .await
                    .unwrap_or_default()
                    .into_iter()
                    .collect();
            for (remote_id, (local_id, old_read, old_starred)) in &existing_map {
                let new_read = !unread_set.contains(remote_id);
                let new_starred = starred_set.contains(remote_id);
                if *old_read != new_read || *old_starred != new_starred {
                    let _ = store.update_message_flags_by_id(local_id, new_read, new_starred);
                }
            }
        }

        // Gmail list API returns newest first.
        let to_fetch: Vec<(String, bool)> = ids
            .into_iter()
            .enumerate()
            .filter(|(_, id)| !existing_map.contains_key(id))
            .map(|(idx, id)| (id, idx < raw_limit))
            .collect();

        for chunk in to_fetch.chunks(6) {
            let mut handles = Vec::with_capacity(chunk.len());
            for (gid, full_raw) in chunk {
                let c = client.clone();
                let tok = access_token.clone();
                let id_owned = gid.clone();
                let raw_flag = *full_raw;
                handles.push(tokio::spawn(async move {
                    let res = fetch_message_json(&c, &tok, &id_owned, raw_flag).await;
                    (raw_flag, res)
                }));
            }
            for h in handles {
                if let Ok((raw_flag, Ok(msg))) = h.await {
                    let _ = store_gmail_message(&store, &account_id, &folder.id, &msg, raw_flag);
                }
            }
        }

        let _ = store.update_folder_counts(&folder.id);
        let _ = events_tx.send(SseEvent {
            kind: "messages_updated".to_string(),
            payload: serde_json::json!({ "accountId": account_id, "folderId": folder.id }),
        });
    }

    Ok(())
}

pub async fn apply_triage(
    access_token: &str,
    action: &str,
    gmail_ids: &[String],
    target_label: Option<&str>,
) -> Result<(), String> {
    let client = build_client(20)?;
    let clean_ids: Vec<String> = gmail_ids
        .iter()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    if clean_ids.is_empty() {
        return Ok(());
    }
    if clean_ids.len() > 1 && matches!(action, "read" | "unread" | "star" | "unstar" | "archive") {
        let body_template = match action {
            "read" => serde_json::json!({ "removeLabelIds": ["UNREAD"] }),
            "unread" => serde_json::json!({ "addLabelIds": ["UNREAD"] }),
            "star" => serde_json::json!({ "addLabelIds": ["STARRED"] }),
            "unstar" => serde_json::json!({ "removeLabelIds": ["STARRED"] }),
            "archive" => serde_json::json!({ "removeLabelIds": ["INBOX"] }),
            _ => unreachable!(),
        };
        for chunk in clean_ids.chunks(500) {
            let mut payload = body_template.clone();
            payload["ids"] = serde_json::json!(chunk);
            let resp = client
                .post(format!("{GMAIL_API_BASE}/messages/batchModify"))
                .bearer_auth(access_token)
                .json(&payload)
                .send()
                .await
                .map_err(|e| format!("批量同步 Gmail 状态失败: {e}"))?;
            let status = resp.status().as_u16();
            if !(200..300).contains(&status) {
                let body = resp.text().await.unwrap_or_default();
                return Err(diagnose_gmail_api_error(status, &body));
            }
        }
        return Ok(());
    }
    for gid in &clean_ids {
        let resp = match action {
            "read" => client
                .post(format!("{GMAIL_API_BASE}/messages/{gid}/modify"))
                .bearer_auth(access_token)
                .json(&serde_json::json!({ "removeLabelIds": ["UNREAD"] }))
                .send()
                .await,
            "unread" => client
                .post(format!("{GMAIL_API_BASE}/messages/{gid}/modify"))
                .bearer_auth(access_token)
                .json(&serde_json::json!({ "addLabelIds": ["UNREAD"] }))
                .send()
                .await,
            "star" => client
                .post(format!("{GMAIL_API_BASE}/messages/{gid}/modify"))
                .bearer_auth(access_token)
                .json(&serde_json::json!({ "addLabelIds": ["STARRED"] }))
                .send()
                .await,
            "unstar" => client
                .post(format!("{GMAIL_API_BASE}/messages/{gid}/modify"))
                .bearer_auth(access_token)
                .json(&serde_json::json!({ "removeLabelIds": ["STARRED"] }))
                .send()
                .await,
            "archive" => client
                .post(format!("{GMAIL_API_BASE}/messages/{gid}/modify"))
                .bearer_auth(access_token)
                .json(&serde_json::json!({ "removeLabelIds": ["INBOX"] }))
                .send()
                .await,
            "trash" => client
                .post(format!("{GMAIL_API_BASE}/messages/{gid}/trash"))
                .bearer_auth(access_token)
                .send()
                .await,
            "delete" => client
                .delete(format!("{GMAIL_API_BASE}/messages/{gid}"))
                .bearer_auth(access_token)
                .send()
                .await,
            "move" => {
                if let Some(label) = target_label.filter(|l| !l.trim().is_empty()) {
                    client
                        .post(format!("{GMAIL_API_BASE}/messages/{gid}/modify"))
                        .bearer_auth(access_token)
                        .json(&serde_json::json!({
                            "addLabelIds": [label],
                            "removeLabelIds": ["INBOX"]
                        }))
                        .send()
                        .await
                } else {
                    continue;
                }
            }
            _ => continue,
        };
        let resp = resp.map_err(|e| format!("同步 Gmail 状态失败: {e}"))?;
        let status = resp.status().as_u16();
        if !(200..300).contains(&status) {
            let body = resp.text().await.unwrap_or_default();
            return Err(diagnose_gmail_api_error(status, &body));
        }
    }
    Ok(())
}

pub async fn send_raw_message(access_token: &str, raw_rfc2822: &[u8]) -> Result<(), String> {
    let client = build_client(30)?;
    let encoded = URL_SAFE_NO_PAD.encode(raw_rfc2822);
    let resp = client
        .post(format!("{GMAIL_API_BASE}/messages/send"))
        .bearer_auth(access_token)
        .json(&serde_json::json!({ "raw": encoded }))
        .send()
        .await
        .map_err(|e| format!("通过 Gmail API 发送邮件失败: {e}"))?;
    let status = resp.status().as_u16();
    if !(200..300).contains(&status) {
        let body = resp.text().await.unwrap_or_default();
        return Err(diagnose_gmail_api_error(status, &body));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_gmail_id_to_uid_deterministic() {
        let a = gmail_id_to_uid("18f123abc456");
        let b = gmail_id_to_uid("18f123abc456");
        let c = gmail_id_to_uid("18f123abc457");
        assert_eq!(a, b);
        assert_ne!(a, c);
        assert!(a >= 1);
    }

    #[test]
    fn test_decode_gmail_base64url() {
        let encoded = "SGVsbG8sIEdtYWlsIEFQSQ";
        let bytes = decode_gmail_base64url(encoded).unwrap();
        assert_eq!(String::from_utf8(bytes).unwrap(), "Hello, Gmail API");
    }

    #[test]
    fn test_classify_gmail_label() {
        assert_eq!(
            classify_gmail_label("INBOX", "INBOX"),
            Some(("收件箱".to_string(), "inbox".to_string()))
        );
        assert_eq!(
            classify_gmail_label("SENT", "SENT"),
            Some(("已发送".to_string(), "sent".to_string()))
        );
        assert_eq!(classify_gmail_label("UNREAD", "UNREAD"), None);
        assert_eq!(classify_gmail_label("CATEGORY_PROMOTIONS", "Promotions"), None);
        assert_eq!(
            classify_gmail_label("Label_1", "College"),
            Some(("College".to_string(), "folder".to_string()))
        );
    }

    #[test]
    fn test_diagnose_gmail_api_error() {
        let disabled = r#"{"error":{"code":403,"message":"Gmail API has not been used in project 123 before or it is disabled.","errors":[{"reason":"accessNotConfigured"}]}}"#;
        assert!(diagnose_gmail_api_error(403, disabled).contains("尚未启用 Gmail API"));

        let scope = r#"{"error":{"code":403,"message":"Request had insufficient authentication scopes.","status":"ACCESS_TOKEN_SCOPE_INSUFFICIENT"}}"#;
        assert!(diagnose_gmail_api_error(403, scope).contains("缺少 Gmail 邮件权限"));

        let not_enabled = r#"{"error":{"code":400,"message":"Mail service not enabled","errors":[{"reason":"failedPrecondition"}]}}"#;
        assert!(diagnose_gmail_api_error(400, not_enabled).contains("未开通 Gmail 邮箱服务"));

        let auth = r#"{"error":{"code":401,"message":"Invalid Credentials","errors":[{"reason":"authError"}]}}"#;
        assert!(diagnose_gmail_api_error(401, auth).contains("令牌失效"));
    }
}
