use std::io::{self, BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tokio::sync::broadcast;

use crate::config::{ensure_data_dirs, resolve_data_dir};
use crate::imap_client::{
    fetch_attachment_bytes, fetch_message_body_on_demand, sync_account, sync_triage_to_imap,
};
use crate::models::{AccountPublic, Folder, SendAttachment, SendMailRequest};
use crate::oauth::OAuthManager;
use crate::smtp_client::send_mail;
use crate::store::AppStore;

pub const MCP_SERVER_NAME: &str = "joel-mail";
pub const MCP_SERVER_VERSION: &str = "1.0.0";
pub const DEFAULT_MAGPIE_AGENTS: &str = "agy,antigravity,claude,codex,dsh";

#[cfg(windows)]
fn trim_working_set() {
    extern "system" {
        fn GetCurrentProcess() -> isize;
        fn SetProcessWorkingSetSize(h: isize, min: usize, max: usize) -> i32;
    }
    unsafe {
        let _ = SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX);
    }
}

#[cfg(not(windows))]
fn trim_working_set() {}

pub fn should_run_mcp(args: &[String]) -> bool {
    if args.iter().any(|a| a == "--mcp") {
        return true;
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(stem) = exe.file_stem().and_then(|s| s.to_str()) {
            if stem.eq_ignore_ascii_case("JoelMailMCP") {
                return true;
            }
        }
    }
    false
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct McpToolSummary {
    pub name: String,
    pub description: String,
}

pub fn mcp_tool_summaries() -> Vec<McpToolSummary> {
    vec![
        McpToolSummary {
            name: "mail_list_accounts".into(),
            description: "List accounts, custom categories, and inbox unread counts.".into(),
        },
        McpToolSummary {
            name: "mail_list_folders".into(),
            description: "List folders with unread/total counts for an account.".into(),
        },
        McpToolSummary {
            name: "mail_sync".into(),
            description: "Sync an account, category, or all enabled accounts on demand.".into(),
        },
        McpToolSummary {
            name: "mail_list_messages".into(),
            description: "List emails from Unified Inbox, a category, or an account folder.".into(),
        },
        McpToolSummary {
            name: "mail_search".into(),
            description: "Full-text local SQLite FTS5 search across accounts or groups.".into(),
        },
        McpToolSummary {
            name: "mail_read_message".into(),
            description: "Read a full message (fetching body on demand if missing).".into(),
        },
        McpToolSummary {
            name: "mail_send".into(),
            description: "Compose and send an email (SMTP/OAuth2 or Gmail REST API).".into(),
        },
        McpToolSummary {
            name: "mail_reply".into(),
            description: "Reply or reply-all to an existing message with threading headers.".into(),
        },
        McpToolSummary {
            name: "mail_triage".into(),
            description: "Batch mark read/unread, star/unstar, archive, trash, or move mail.".into(),
        },
        McpToolSummary {
            name: "mail_download_attachment".into(),
            description: "Download an attachment to disk and return its saved path.".into(),
        },
    ]
}

fn tool_definitions() -> Value {
    json!([
        {
            "name": "mail_list_accounts",
            "description": "List all configured JoelMail email accounts, custom categories, and inbox unread/total counts.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "include_folders": {
                        "type": "boolean",
                        "description": "Include full folder list for each account (default false)."
                    }
                }
            }
        },
        {
            "name": "mail_list_folders",
            "description": "List all folders (inbox, sent, drafts, trash, archive, spam, custom) with unread/total counts for an account.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "account": {
                        "type": "string",
                        "description": "Account ID, email address, or name. Optional if only one account exists."
                    }
                }
            }
        },
        {
            "name": "mail_sync",
            "description": "Fetch fresh mail on demand (supports IMAP and Gmail REST API). Syncs a specific account, a category group, or all enabled accounts.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "account": { "type": "string", "description": "Optional account ID, email, or name." },
                    "category": { "type": "string", "description": "Optional category ID or name." },
                    "folder": { "type": "string", "description": "Optional folder hint (retained for compatibility)." },
                    "fetch_bodies": { "type": "boolean", "description": "Retained for compatibility." }
                }
            }
        },
        {
            "name": "mail_list_messages",
            "description": "List emails from Unified Inbox (default), a custom category group, or a specific account folder.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "account": { "type": "string" },
                    "category": { "type": "string" },
                    "folder": { "type": "string" },
                    "filter": { "type": "string", "enum": ["", "all", "unread", "starred"] },
                    "sort_order": { "type": "string", "enum": ["newest", "oldest"] },
                    "limit": { "type": "integer", "description": "Max items (default 20, max 100)." },
                    "offset": { "type": "integer", "description": "Pagination offset (default 0)." },
                    "sync_first": { "type": "boolean", "description": "Sync target account/group before listing." }
                }
            }
        },
        {
            "name": "mail_search",
            "description": "Search emails across Unified Inbox, a category group, or an account/folder using local SQLite FTS5.",
            "inputSchema": {
                "type": "object",
                "required": ["query"],
                "properties": {
                    "query": { "type": "string" },
                    "account": { "type": "string" },
                    "category": { "type": "string" },
                    "folder": { "type": "string" },
                    "filter": { "type": "string", "enum": ["", "all", "unread", "starred"] },
                    "limit": { "type": "integer" },
                    "offset": { "type": "integer" }
                }
            }
        },
        {
            "name": "mail_read_message",
            "description": "Read a full email message by message_id. Fetches missing body on demand.",
            "inputSchema": {
                "type": "object",
                "required": ["message_id"],
                "properties": {
                    "message_id": { "type": "string" },
                    "include_html": { "type": "boolean" },
                    "mark_read": { "type": "boolean" }
                }
            }
        },
        {
            "name": "mail_send",
            "description": "Compose and send an email via SMTP/OAuth2 or Gmail REST API.",
            "inputSchema": {
                "type": "object",
                "required": ["to", "subject"],
                "properties": {
                    "account": { "type": "string" },
                    "to": { "type": "array", "items": { "type": "string" } },
                    "cc": { "type": "array", "items": { "type": "string" } },
                    "bcc": { "type": "array", "items": { "type": "string" } },
                    "subject": { "type": "string" },
                    "text_body": { "type": "string" },
                    "html_body": { "type": "string" },
                    "attachments": { "type": "array", "items": { "type": "string" } },
                    "append_signature": { "type": "boolean" }
                }
            }
        },
        {
            "name": "mail_reply",
            "description": "Reply (or reply-all) to an existing email message with threading headers.",
            "inputSchema": {
                "type": "object",
                "required": ["message_id", "text_body"],
                "properties": {
                    "message_id": { "type": "string" },
                    "text_body": { "type": "string" },
                    "html_body": { "type": "string" },
                    "reply_all": { "type": "boolean" },
                    "cc": { "type": "array", "items": { "type": "string" } },
                    "attachments": { "type": "array", "items": { "type": "string" } },
                    "quote_original": { "type": "boolean" },
                    "account": { "type": "string" }
                }
            }
        },
        {
            "name": "mail_triage",
            "description": "Batch update message flags or move messages locally and on the remote server.",
            "inputSchema": {
                "type": "object",
                "required": ["message_ids", "action"],
                "properties": {
                    "message_ids": { "type": "array", "items": { "type": "string" } },
                    "action": {
                        "type": "string",
                        "enum": ["mark_read", "mark_unread", "read", "unread", "star", "unstar", "archive", "trash", "delete", "move"]
                    },
                    "dest_folder": { "type": "string" }
                }
            }
        },
        {
            "name": "mail_download_attachment",
            "description": "Download an email attachment to local disk and return its saved file path.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "attachment_id": { "type": "string", "description": "Format: <message_id>:<index>" },
                    "message_id": { "type": "string" },
                    "filename": { "type": "string" },
                    "save_path": { "type": "string" }
                }
            }
        }
    ])
}

#[derive(Debug, Deserialize)]
struct JsonRpcReq {
    #[serde(default)]
    id: Option<Value>,
    method: String,
    #[serde(default)]
    params: Value,
}

fn rpc_ok(id: Value, result: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "result": result })
}

fn rpc_err(id: Value, code: i64, message: impl Into<String>) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message.into() } })
}

/// Reads either a newline-delimited JSON-RPC frame or a Content-Length framed message.
fn read_frame<R: BufRead>(r: &mut R) -> io::Result<Option<(Vec<u8>, bool)>> {
    loop {
        let mut line = String::new();
        let n = r.read_line(&mut line)?;
        if n == 0 {
            return Ok(None);
        }
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Some(rest) = trimmed
            .len()
            .checked_sub("content-length:".len())
            .and_then(|_| {
                if trimmed
                    .get(..15)
                    .map(|p| p.eq_ignore_ascii_case("content-length:"))
                    .unwrap_or(false)
                {
                    Some(trimmed[15..].trim())
                } else {
                    None
                }
            })
        {
            let content_len: usize = rest
                .parse()
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, format!("Invalid Content-Length: {e}")))?;
            loop {
                let mut hdr = String::new();
                if r.read_line(&mut hdr)? == 0 {
                    return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "Unexpected EOF in headers"));
                }
                if hdr.trim().is_empty() {
                    break;
                }
            }
            let mut buf = vec![0u8; content_len];
            r.read_exact(&mut buf)?;
            return Ok(Some((buf, true)));
        }
        return Ok(Some((trimmed.as_bytes().to_vec(), false)));
    }
}

fn write_frame<W: Write>(w: &mut W, payload: &Value, use_content_length: bool) -> io::Result<()> {
    let bytes = serde_json::to_vec(payload)
        .map_err(|e| io::Error::new(io::ErrorKind::Other, e.to_string()))?;
    if use_content_length {
        write!(w, "Content-Length: {}\r\n\r\n", bytes.len())?;
        w.write_all(&bytes)?;
    } else {
        w.write_all(&bytes)?;
        w.write_all(b"\n")?;
    }
    w.flush()
}

pub fn handle_non_tool_message(raw: &[u8]) -> Option<Result<Value, (String, Value, Value)>> {
    let req: JsonRpcReq = match serde_json::from_slice(raw) {
        Ok(r) => r,
        Err(e) => return Some(Ok(rpc_err(Value::Null, -32700, format!("parse error: {e}")))),
    };
    let Some(id) = req.id else {
        return None;
    };
    let resp = match req.method.as_str() {
        "initialize" => {
            let proto = req
                .params
                .get("protocolVersion")
                .and_then(|v| v.as_str())
                .filter(|s| !s.trim().is_empty())
                .unwrap_or("2024-11-05");
            rpc_ok(
                id,
                json!({
                    "protocolVersion": proto,
                    "capabilities": { "tools": { "listChanged": false } },
                    "serverInfo": { "name": MCP_SERVER_NAME, "version": MCP_SERVER_VERSION },
                    "instructions": "JoelMail on-demand MCP server. Opens SQLite/IMAP/Gmail REST resources lazily only during tools/call and trims memory immediately afterward."
                }),
            )
        }
        "ping" | "notifications/initialized" | "notifications/cancelled" => rpc_ok(id, json!({})),
        "tools/list" => {
            trim_working_set();
            rpc_ok(id, json!({ "tools": tool_definitions() }))
        }
        "resources/list" => rpc_ok(id, json!({ "resources": [] })),
        "prompts/list" => rpc_ok(id, json!({ "prompts": [] })),
        "tools/call" => {
            let name = req
                .params
                .get("name")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let args = req
                .params
                .get("arguments")
                .cloned()
                .unwrap_or_else(|| json!({}));
            return Some(Err((name, args, id)));
        }
        other => rpc_err(id, -32601, format!("method not found: {other}")),
    };
    Some(Ok(resp))
}

pub fn run_mcp_stdio(args: &[String]) {
    if args.iter().any(|a| a == "--version") {
        println!("JoelMailMCP {MCP_SERVER_VERSION}");
        return;
    }

    // Minimal startup: zero DB/IMAP handles opened until a tools/call arrives.
    trim_working_set();

    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut reader = BufReader::with_capacity(64 * 1024, stdin.lock());
    let mut writer = io::BufWriter::with_capacity(64 * 1024, stdout.lock());

    let mut rt: Option<tokio::runtime::Runtime> = None;

    loop {
        let frame = match read_frame(&mut reader) {
            Ok(Some(f)) => f,
            Ok(None) => break,
            Err(_) => break,
        };
        let (payload, use_cl) = frame;
        let reply = match handle_non_tool_message(&payload) {
            None => continue,
            Some(Ok(val)) => val,
            Some(Err((tool_name, tool_args, id))) => {
                if rt.is_none() {
                    rt = tokio::runtime::Builder::new_multi_thread()
                        .worker_threads(2)
                        .enable_all()
                        .build()
                        .ok();
                }
                let res = match rt.as_ref() {
                    Some(r) => r.block_on(execute_tool_lazy(&tool_name, tool_args)),
                    None => Err("failed to initialize tokio runtime".to_string()),
                };
                trim_working_set();
                match res {
                    Ok(data) => {
                        let text = serde_json::to_string_pretty(&data).unwrap_or_else(|_| "{}".into());
                        rpc_ok(
                            id,
                            json!({
                                "content": [{ "type": "text", "text": text }],
                                "isError": false
                            }),
                        )
                    }
                    Err(e) => rpc_ok(
                        id,
                        json!({
                            "content": [{ "type": "text", "text": e }],
                            "isError": true
                        }),
                    ),
                }
            }
        };
        if write_frame(&mut writer, &reply, use_cl).is_err() {
            break;
        }
    }
}

async fn execute_tool_lazy(name: &str, args: Value) -> Result<Value, String> {
    let data_dir = resolve_data_dir();
    ensure_data_dirs(&data_dir)?;
    let store = Arc::new(AppStore::init(data_dir)?);
    let oauth = Arc::new(OAuthManager::new());
    let (tx, _) = broadcast::channel(32);

    let out = match name {
        "mail_list_accounts" => tool_list_accounts(&store, &args),
        "mail_list_folders" => tool_list_folders(&store, &args),
        "mail_sync" => tool_sync(Arc::clone(&store), Arc::clone(&oauth), tx, &args).await,
        "mail_list_messages" => {
            tool_list_messages(Arc::clone(&store), Arc::clone(&oauth), tx, &args).await
        }
        "mail_search" => tool_search(&store, &args),
        "mail_read_message" => tool_read_message(Arc::clone(&store), Arc::clone(&oauth), &args).await,
        "mail_send" => tool_send(Arc::clone(&store), Arc::clone(&oauth), &args).await,
        "mail_reply" => tool_reply(Arc::clone(&store), Arc::clone(&oauth), &args).await,
        "mail_triage" => tool_triage(Arc::clone(&store), Arc::clone(&oauth), &args).await,
        "mail_download_attachment" => {
            tool_download_attachment(Arc::clone(&store), Arc::clone(&oauth), &args).await
        }
        other => Err(format!("unknown tool: {other}")),
    };

    drop(oauth);
    drop(store);
    out
}

fn find_account(store: &AppStore, key: &str) -> Result<AccountPublic, String> {
    let accounts = store.list_accounts()?;
    if accounts.is_empty() {
        return Err("尚未配置任何邮箱账户".to_string());
    }
    let q = key.trim();
    if q.is_empty() {
        if accounts.len() == 1 {
            return Ok(accounts[0].clone());
        }
        return Err("存在多个邮箱账户，请指定 account（邮箱地址、名称或 ID）".to_string());
    }
    let lower = q.to_ascii_lowercase();
    if let Some(a) = accounts.iter().find(|a| {
        a.id == q
            || a.email.eq_ignore_ascii_case(q)
            || a.name.eq_ignore_ascii_case(q)
            || a.email.to_ascii_lowercase().contains(&lower)
    }) {
        return Ok(a.clone());
    }
    Err(format!("未找到匹配的邮箱账户：{q}"))
}

fn resolve_folder(store: &AppStore, account_id: &str, hint: &str) -> Result<Folder, String> {
    let folders = store.list_folders(Some(account_id))?;
    let q = hint.trim();
    let target = if q.is_empty() { "inbox" } else { q };
    if let Some(f) = folders.iter().find(|f| {
        f.id == target
            || f.path.eq_ignore_ascii_case(target)
            || f.folder_type.eq_ignore_ascii_case(target)
            || f.name.eq_ignore_ascii_case(target)
    }) {
        return Ok(f.clone());
    }
    Err(format!("未找到目录：{target}"))
}

fn find_category_id(store: &AppStore, hint: &str) -> Result<String, String> {
    let q = hint.trim();
    let cats = store.list_categories()?;
    if let Some(c) = cats
        .iter()
        .find(|c| c.id == q || c.name.eq_ignore_ascii_case(q))
    {
        return Ok(c.id.clone());
    }
    Err(format!("未找到分类：{q}"))
}

fn arg_str(args: &Value, key: &str) -> String {
    args.get(key)
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string()
}

fn arg_bool(args: &Value, key: &str, default: bool) -> bool {
    args.get(key).and_then(|v| v.as_bool()).unwrap_or(default)
}

fn arg_i64(args: &Value, key: &str, default: i64) -> i64 {
    args.get(key).and_then(|v| v.as_i64()).unwrap_or(default)
}

fn arg_str_vec(args: &Value, key: &str) -> Vec<String> {
    args.get(key)
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|x| x.as_str())
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect()
        })
        .unwrap_or_default()
}

fn tool_list_accounts(store: &AppStore, args: &Value) -> Result<Value, String> {
    let include_folders = arg_bool(args, "include_folders", false);
    let categories = store.list_categories()?;
    let accounts = store.list_accounts()?;
    let all_folders = store.list_folders(None)?;

    let acc_json: Vec<Value> = accounts
        .iter()
        .map(|a| {
            let f_list: Vec<&Folder> = all_folders.iter().filter(|f| f.account_id == a.id).collect();
            let inbox = f_list.iter().find(|f| f.folder_type == "inbox");
            let mut obj = json!({
                "id": a.id,
                "name": a.name,
                "displayName": a.display_name,
                "email": a.email,
                "authType": a.auth_type,
                "oauthProvider": a.oauth_provider,
                "transport": if a.imap_host == "gmail-api" { "gmail-api" } else { "imap" },
                "categoryId": a.category_id,
                "enabled": a.enabled,
                "lastSyncAt": a.last_sync_at,
                "lastError": a.last_error,
                "inboxUnread": inbox.map(|f| f.unread_count).unwrap_or(0),
                "inboxTotal": inbox.map(|f| f.total_count).unwrap_or(0),
            });
            if include_folders {
                obj["folders"] = serde_json::to_value(&f_list).unwrap_or_else(|_| json!([]));
            }
            obj
        })
        .collect();

    Ok(json!({
        "categories": categories,
        "accounts": acc_json
    }))
}

fn tool_list_folders(store: &AppStore, args: &Value) -> Result<Value, String> {
    let acc = find_account(store, &arg_str(args, "account"))?;
    let folders = store.list_folders(Some(&acc.id))?;
    Ok(json!({ "account": acc.email, "folders": folders }))
}

async fn tool_sync(
    store: Arc<AppStore>,
    oauth: Arc<OAuthManager>,
    tx: broadcast::Sender<crate::models::SseEvent>,
    args: &Value,
) -> Result<Value, String> {
    let acc_hint = arg_str(args, "account");
    let cat_hint = arg_str(args, "category");

    let target_ids: Vec<(String, String)> = if !acc_hint.is_empty() {
        let a = find_account(&store, &acc_hint)?;
        vec![(a.id, a.email)]
    } else if !cat_hint.is_empty() {
        let cid = find_category_id(&store, &cat_hint)?;
        store
            .list_accounts()?
            .into_iter()
            .filter(|a| a.enabled && a.category_id == cid)
            .map(|a| (a.id, a.email))
            .collect()
    } else {
        store
            .list_accounts()?
            .into_iter()
            .filter(|a| a.enabled)
            .map(|a| (a.id, a.email))
            .collect()
    };

    let mut results = Vec::new();
    for (aid, email) in target_ids {
        match sync_account(Arc::clone(&store), Arc::clone(&oauth), aid, tx.clone()).await {
            Ok(()) => results.push(json!({ "email": email, "ok": true })),
            Err(e) => results.push(json!({ "email": email, "ok": false, "error": e })),
        }
    }
    Ok(json!({ "results": results }))
}

async fn tool_list_messages(
    store: Arc<AppStore>,
    oauth: Arc<OAuthManager>,
    tx: broadcast::Sender<crate::models::SseEvent>,
    args: &Value,
) -> Result<Value, String> {
    if arg_bool(args, "sync_first", false) {
        let _ = tool_sync(Arc::clone(&store), Arc::clone(&oauth), tx, args).await;
    }
    let acc_hint = arg_str(args, "account");
    let cat_hint = arg_str(args, "category");
    let folder_hint = arg_str(args, "folder");

    let (scope, id) = if !folder_hint.is_empty() {
        let acc = find_account(&store, &acc_hint)?;
        let f = resolve_folder(&store, &acc.id, &folder_hint)?;
        ("folder".to_string(), f.id)
    } else if !acc_hint.is_empty() {
        let acc = find_account(&store, &acc_hint)?;
        ("account".to_string(), acc.id)
    } else if !cat_hint.is_empty() {
        let cid = find_category_id(&store, &cat_hint)?;
        ("category".to_string(), cid)
    } else {
        ("all".to_string(), String::new())
    };

    let filter = match arg_str(args, "filter").as_str() {
        "unread" => "unread",
        "starred" => "starred",
        _ => "all",
    };
    let sort = match arg_str(args, "sort_order").as_str() {
        "oldest" => "oldest",
        _ => "newest",
    };
    let limit = arg_i64(args, "limit", 20).clamp(1, 100);
    let offset = arg_i64(args, "offset", 0).max(0);

    let (items, total) = store.list_messages(&scope, &id, filter, "", sort, limit, offset)?;
    Ok(json!({ "scope": scope, "total": total, "items": items }))
}

fn tool_search(store: &AppStore, args: &Value) -> Result<Value, String> {
    let query = arg_str(args, "query");
    if query.is_empty() {
        return Err("query 不能为空".to_string());
    }
    let acc_hint = arg_str(args, "account");
    let cat_hint = arg_str(args, "category");
    let folder_hint = arg_str(args, "folder");

    let (scope, id) = if !folder_hint.is_empty() {
        let acc = find_account(store, &acc_hint)?;
        let f = resolve_folder(store, &acc.id, &folder_hint)?;
        ("folder".to_string(), f.id)
    } else if !acc_hint.is_empty() {
        let acc = find_account(store, &acc_hint)?;
        ("account".to_string(), acc.id)
    } else if !cat_hint.is_empty() {
        let cid = find_category_id(store, &cat_hint)?;
        ("category".to_string(), cid)
    } else {
        ("all".to_string(), String::new())
    };

    let filter = match arg_str(args, "filter").as_str() {
        "unread" => "unread",
        "starred" => "starred",
        _ => "all",
    };
    let limit = arg_i64(args, "limit", 20).clamp(1, 100);
    let offset = arg_i64(args, "offset", 0).max(0);

    let (items, total) = store.list_messages(&scope, &id, filter, &query, "newest", limit, offset)?;
    Ok(json!({ "query": query, "scope": scope, "total": total, "items": items }))
}

async fn tool_read_message(
    store: Arc<AppStore>,
    oauth: Arc<OAuthManager>,
    args: &Value,
) -> Result<Value, String> {
    let mid = arg_str(args, "message_id");
    if mid.is_empty() {
        return Err("请提供 message_id".to_string());
    }
    let include_html = arg_bool(args, "include_html", false);
    let mark_read = arg_bool(args, "mark_read", false);

    let detail = store
        .get_message_detail(&mid)?
        .ok_or_else(|| format!("邮件不存在：{mid}"))?;
    if !detail.body_fetched {
        let _ = fetch_message_body_on_demand(&store, &oauth, &mid).await;
    }
    let mut final_detail = store
        .get_message_detail(&mid)?
        .ok_or_else(|| format!("邮件不存在：{mid}"))?;

    if mark_read && !final_detail.is_read {
        let ids = vec![mid.clone()];
        let _ = sync_triage_to_imap(Arc::clone(&store), Arc::clone(&oauth), "read".into(), ids.clone(), String::new()).await;
        if let Ok(accs) = store.apply_local_triage("read", &ids, "") {
            for aid in accs {
                if let Ok(fs) = store.list_folders(Some(&aid)) {
                    for f in fs {
                        let _ = store.update_folder_counts(&f.id);
                    }
                }
            }
        }
        final_detail.is_read = true;
    }

    let atts: Vec<Value> = final_detail
        .attachments
        .iter()
        .map(|a| {
            json!({
                "attachmentId": format!("{}:{}", final_detail.id, a.index),
                "index": a.index,
                "filename": a.filename,
                "contentType": a.content_type,
                "size": a.size
            })
        })
        .collect();

    let mut obj = json!({
        "id": final_detail.id,
        "accountId": final_detail.account_id,
        "accountEmail": final_detail.account_email,
        "folderId": final_detail.folder_id,
        "subject": final_detail.subject,
        "fromName": final_detail.from_name,
        "fromEmail": final_detail.from_email,
        "to": final_detail.to_list,
        "cc": final_detail.cc_list,
        "replyTo": final_detail.reply_to,
        "dateTs": final_detail.date_ts,
        "isRead": final_detail.is_read,
        "isStarred": final_detail.is_starred,
        "bodyText": final_detail.body_text,
        "snippet": final_detail.snippet,
        "attachments": atts
    });
    if include_html {
        obj["bodyHtml"] = json!(final_detail.body_html);
    }
    Ok(obj)
}

fn load_attachments_from_paths(paths: &[String]) -> Result<Vec<SendAttachment>, String> {
    let mut out = Vec::new();
    for p in paths {
        let path = Path::new(p);
        let bytes = std::fs::read(path).map_err(|e| format!("读取附件 {p} 失败: {e}"))?;
        let filename = path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("attachment")
            .to_string();
        out.push(SendAttachment {
            filename,
            content_type: "application/octet-stream".to_string(),
            content_base64: STANDARD.encode(bytes),
        });
    }
    Ok(out)
}

async fn tool_send(
    store: Arc<AppStore>,
    oauth: Arc<OAuthManager>,
    args: &Value,
) -> Result<Value, String> {
    let acc = find_account(&store, &arg_str(args, "account"))?;
    let to = arg_str_vec(args, "to");
    if to.is_empty() {
        return Err("to 不能为空".to_string());
    }
    let cc = arg_str_vec(args, "cc");
    let bcc = arg_str_vec(args, "bcc");
    let subject = arg_str(args, "subject");
    let mut body_text = args
        .get("text_body")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let mut body_html = args
        .get("html_body")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    if arg_bool(args, "append_signature", true) && !acc.signature_text.trim().is_empty() {
        body_text = format!("{body_text}\n\n--\n{}", acc.signature_text.trim());
        if !body_html.is_empty() {
            let sig_html = acc.signature_text.trim().replace('\n', "<br>");
            body_html = format!("{body_html}<br><br>--<br>{sig_html}");
        }
    }
    let attachments = load_attachments_from_paths(&arg_str_vec(args, "attachments"))?;
    let req = SendMailRequest {
        account_id: acc.id.clone(),
        to,
        cc,
        bcc,
        subject,
        body_text,
        body_html,
        in_reply_to: String::new(),
        references: String::new(),
        attachments,
    };
    send_mail(store, oauth, req).await?;
    Ok(json!({ "ok": true, "from": acc.email }))
}

async fn tool_reply(
    store: Arc<AppStore>,
    oauth: Arc<OAuthManager>,
    args: &Value,
) -> Result<Value, String> {
    let mid = arg_str(args, "message_id");
    if mid.is_empty() {
        return Err("message_id 不能为空".to_string());
    }
    let orig = store
        .get_message_detail(&mid)?
        .ok_or_else(|| format!("原邮件不存在：{mid}"))?;
    let acc_override = arg_str(args, "account");
    let acc = if acc_override.is_empty() {
        store
            .get_account(&orig.account_id)?
            .ok_or_else(|| "原邮件账户不存在".to_string())?
    } else {
        find_account(&store, &acc_override)?
    };
    let reply_all = arg_bool(args, "reply_all", false);
    let to_addr = if !orig.reply_to.trim().is_empty() {
        orig.reply_to.clone()
    } else {
        orig.from_email.clone()
    };
    if to_addr.trim().is_empty() {
        return Err("无法确定回复收件人地址".to_string());
    }
    let mut cc = arg_str_vec(args, "cc");
    if reply_all {
        for addr in &orig.cc_list {
            if !addr.to_ascii_lowercase().contains(&acc.email.to_ascii_lowercase()) {
                cc.push(addr.clone());
            }
        }
    }
    let subject = if orig.subject.to_ascii_lowercase().starts_with("re:") {
        orig.subject.clone()
    } else {
        format!("Re: {}", orig.subject)
    };
    let mut body_text = args
        .get("text_body")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let body_html = args
        .get("html_body")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    if arg_bool(args, "quote_original", true) {
        let quoted_src = if !orig.body_text.is_empty() {
            &orig.body_text
        } else {
            &orig.snippet
        };
        let quoted: String = quoted_src
            .lines()
            .map(|l| format!("> {l}"))
            .collect::<Vec<_>>()
            .join("\n");
        body_text = format!(
            "{body_text}\n\nOn {}, {} wrote:\n{quoted}",
            orig.date_ts, orig.from_email
        );
    }
    let attachments = load_attachments_from_paths(&arg_str_vec(args, "attachments"))?;
    let req = SendMailRequest {
        account_id: acc.id.clone(),
        to: vec![to_addr.clone()],
        cc,
        bcc: Vec::new(),
        subject,
        body_text,
        body_html,
        in_reply_to: orig.message_id.clone(),
        references: orig.thread_key.clone(),
        attachments,
    };
    send_mail(store, oauth, req).await?;
    Ok(json!({ "ok": true, "from": acc.email, "to": to_addr }))
}

async fn tool_triage(
    store: Arc<AppStore>,
    oauth: Arc<OAuthManager>,
    args: &Value,
) -> Result<Value, String> {
    let ids = arg_str_vec(args, "message_ids");
    if ids.is_empty() {
        return Err("message_ids 不能为空".to_string());
    }
    let raw_action = arg_str(args, "action");
    let action = match raw_action.as_str() {
        "mark_read" | "read" => "read",
        "mark_unread" | "unread" => "unread",
        "star" => "star",
        "unstar" => "unstar",
        "archive" => "archive",
        "trash" => "trash",
        "delete" => "delete",
        "move" => "move",
        other => return Err(format!("不支持的 action：{other}")),
    };
    let dest = arg_str(args, "dest_folder");
    // Sync to remote first while local message rows (and remote_id / uid) are still intact.
    let _ = sync_triage_to_imap(
        Arc::clone(&store),
        Arc::clone(&oauth),
        action.to_string(),
        ids.clone(),
        dest.clone(),
    )
    .await;
    let affected = store.apply_local_triage(action, &ids, &dest)?;
    for aid in &affected {
        if let Ok(fs) = store.list_folders(Some(aid)) {
            for f in fs {
                let _ = store.update_folder_counts(&f.id);
            }
        }
    }
    Ok(json!({ "ok": true, "action": action, "count": ids.len() }))
}

async fn tool_download_attachment(
    store: Arc<AppStore>,
    oauth: Arc<OAuthManager>,
    args: &Value,
) -> Result<Value, String> {
    let att_id = arg_str(args, "attachment_id");
    let (mid, idx) = if let Some((m, i_str)) = att_id.rsplit_once(':') {
        let parsed: usize = i_str
            .parse()
            .map_err(|_| format!("无效的 attachment_id：{att_id}"))?;
        (m.to_string(), parsed)
    } else {
        let m = arg_str(args, "message_id");
        let fname = arg_str(args, "filename");
        if m.is_empty() {
            return Err("请提供 attachment_id 或 message_id + filename".to_string());
        }
        let detail = store
            .get_message_detail(&m)?
            .ok_or_else(|| format!("邮件不存在：{m}"))?;
        let found = detail
            .attachments
            .iter()
            .find(|a| fname.is_empty() || a.filename.eq_ignore_ascii_case(&fname))
            .ok_or_else(|| format!("未找到匹配附件：{fname}"))?;
        (m, found.index)
    };

    let (filename, content_type, bytes) = fetch_attachment_bytes(&store, &oauth, &mid, idx).await?;
    let save_path_arg = arg_str(args, "save_path");
    let out_path: PathBuf = if !save_path_arg.is_empty() {
        PathBuf::from(save_path_arg)
    } else {
        let dir = resolve_data_dir().join("attachments");
        std::fs::create_dir_all(&dir).map_err(|e| format!("创建附件目录失败: {e}"))?;
        let safe_name = filename.replace(['\\', '/', ':', '*', '?', '"', '<', '>', '|'], "_");
        dir.join(safe_name)
    };
    if let Some(parent) = out_path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    std::fs::write(&out_path, &bytes).map_err(|e| format!("保存附件失败: {e}"))?;
    Ok(json!({
        "ok": true,
        "filename": filename,
        "contentType": content_type,
        "size": bytes.len(),
        "savedPath": out_path.to_string_lossy()
    }))
}

// ==================== Status & Self-Test Helpers for Settings UI ====================

pub fn resolve_mcp_exe_path() -> (PathBuf, bool) {
    let mut candidates = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("JoelMailMCP.exe"));
        }
    }
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        candidates.push(PathBuf::from(local).join("JoelMail").join("JoelMailMCP.exe"));
    }
    for p in &candidates {
        if p.is_file() {
            return (p.clone(), true);
        }
    }
    let fallback = candidates
        .into_iter()
        .next()
        .unwrap_or_else(|| PathBuf::from("JoelMailMCP.exe"));
    (fallback, false)
}

fn check_magpie_registered() -> (bool, Vec<String>, i64) {
    let Some(home) = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")) else {
        return (false, Vec::new(), 60);
    };
    let lib_path = PathBuf::from(home)
        .join(".config")
        .join("magpie")
        .join("library.json");
    let Ok(raw) = std::fs::read_to_string(lib_path) else {
        return (false, Vec::new(), 60);
    };
    let Ok(v) = serde_json::from_str::<Value>(&raw) else {
        return (false, Vec::new(), 60);
    };
    if let Some(arr) = v.get("mcp").and_then(|x| x.as_array()) {
        for item in arr {
            if item.get("name").and_then(|x| x.as_str()) == Some(MCP_SERVER_NAME) {
                let agents = item
                    .get("agents")
                    .and_then(|x| x.as_array())
                    .map(|a| {
                        a.iter()
                            .filter_map(|x| x.as_str().map(|s| s.to_string()))
                            .collect()
                    })
                    .unwrap_or_default();
                let idle = item
                    .get("idleTimeout")
                    .and_then(|x| x.as_i64())
                    .unwrap_or(60);
                return (true, agents, idle);
            }
        }
    }
    (false, Vec::new(), 60)
}

pub fn build_mcp_status() -> Value {
    let (exe_path, exists) = resolve_mcp_exe_path();
    let exe_str = exe_path.to_string_lossy().to_string();
    let (registered, agents, idle_sec) = check_magpie_registered();
    let escaped_json = serde_json::to_string(&exe_str).unwrap_or_else(|_| "\"\"".into());
    let toml_path = exe_str.replace('\'', "''");

    let snippets = json!([
        {
            "label": "Magpie CLI",
            "code": format!(r#"magpie library mcp add {MCP_SERVER_NAME} "{exe_str}" agents={DEFAULT_MAGPIE_AGENTS} idle={idle_sec}"#)
        },
        {
            "label": "JSON (Antigravity / Claude)",
            "code": format!("{{\n  \"mcpServers\": {{\n    \"{MCP_SERVER_NAME}\": {{\n      \"command\": {escaped_json},\n      \"args\": []\n    }}\n  }}\n}}")
        },
        {
            "label": "Codex TOML",
            "code": format!("[mcp_servers.{MCP_SERVER_NAME}]\ncommand = '{toml_path}'\nargs = []")
        }
    ]);

    json!({
        "serverName": MCP_SERVER_NAME,
        "transport": "stdio",
        "executablePath": exe_str,
        "executableExists": exists,
        "idleTimeoutSec": idle_sec,
        "magpieRegistered": registered,
        "magpieAgents": agents,
        "tools": mcp_tool_summaries(),
        "snippets": snippets
    })
}

pub fn run_mcp_self_test() -> Value {
    use std::process::{Command, Stdio};

    let started = Instant::now();
    let (exe_path, exists) = resolve_mcp_exe_path();
    let mut cmd = if exists {
        Command::new(&exe_path)
    } else if let Ok(cur) = std::env::current_exe() {
        let mut c = Command::new(cur);
        c.arg("--mcp");
        c
    } else {
        return json!({ "success": false, "error": "找不到 JoelMailMCP.exe" });
    };
    cmd.stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => return json!({ "success": false, "error": format!("启动 MCP 失败: {e}") }),
    };

    let mut stdin = match child.stdin.take() {
        Some(s) => s,
        None => {
            let _ = child.kill();
            return json!({ "success": false, "error": "无法打开 stdin 管道" });
        }
    };
    let stdout = match child.stdout.take() {
        Some(s) => s,
        None => {
            let _ = child.kill();
            return json!({ "success": false, "error": "无法打开 stdout 管道" });
        }
    };
    let mut reader = BufReader::new(stdout);

    let send_and_recv = |stdin: &mut std::process::ChildStdin,
                         reader: &mut BufReader<std::process::ChildStdout>,
                         msg: Value|
     -> Result<Value, String> {
        write_frame(stdin, &msg, false).map_err(|e| format!("写入失败: {e}"))?;
        let Some((bytes, _)) = read_frame(reader).map_err(|e| format!("读取失败: {e}"))? else {
            return Err("MCP 提前关闭了输出流".to_string());
        };
        serde_json::from_slice(&bytes).map_err(|e| format!("解析响应失败: {e}"))
    };

    let result = (|| -> Result<Value, String> {
        let init = send_and_recv(
            &mut stdin,
            &mut reader,
            json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "initialize",
                "params": { "protocolVersion": "2024-11-05", "capabilities": {}, "clientInfo": { "name": "self-test", "version": "1.0" } }
            }),
        )?;
        let server_name = init
            .pointer("/result/serverInfo/name")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();

        let _ = write_frame(
            &mut stdin,
            &json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }),
            false,
        );

        let list = send_and_recv(
            &mut stdin,
            &mut reader,
            json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list", "params": {} }),
        )?;
        let tool_count = list
            .pointer("/result/tools")
            .and_then(|v| v.as_array())
            .map(|a| a.len())
            .unwrap_or(0);

        let call = send_and_recv(
            &mut stdin,
            &mut reader,
            json!({
                "jsonrpc": "2.0",
                "id": 3,
                "method": "tools/call",
                "params": { "name": "mail_list_accounts", "arguments": {} }
            }),
        )?;
        let is_err = call
            .pointer("/result/isError")
            .and_then(|v| v.as_bool())
            .unwrap_or(true);
        if is_err {
            let txt = call
                .pointer("/result/content/0/text")
                .and_then(|v| v.as_str())
                .unwrap_or("tools/call failed");
            return Err(txt.to_string());
        }
        let body_txt = call
            .pointer("/result/content/0/text")
            .and_then(|v| v.as_str())
            .unwrap_or("{}");
        let parsed: Value = serde_json::from_str(body_txt).unwrap_or_else(|_| json!({}));
        let account_count = parsed
            .get("accounts")
            .and_then(|v| v.as_array())
            .map(|a| a.len())
            .unwrap_or(0);
        let category_count = parsed
            .get("categories")
            .and_then(|v| v.as_array())
            .map(|a| a.len())
            .unwrap_or(0);

        Ok(json!({
            "success": true,
            "serverName": server_name,
            "toolCount": tool_count,
            "accountCount": account_count,
            "categoryCount": category_count,
            "elapsedMs": started.elapsed().as_millis() as u64
        }))
    })();

    drop(stdin);
    let _ = child.wait();

    match result {
        Ok(v) => v,
        Err(e) => json!({
            "success": false,
            "elapsedMs": started.elapsed().as_millis() as u64,
            "error": e
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mcp_initialize_and_tools_list() {
        let init_req = serde_json::to_vec(&json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": { "protocolVersion": "2024-11-05" }
        }))
        .unwrap();
        let init_resp = match handle_non_tool_message(&init_req) {
            Some(Ok(v)) => v,
            _ => panic!("expected ok initialize response"),
        };
        assert_eq!(
            init_resp.pointer("/result/serverInfo/name").and_then(|v| v.as_str()),
            Some("joel-mail")
        );

        let list_req = serde_json::to_vec(&json!({
            "jsonrpc": "2.0",
            "id": 2,
            "method": "tools/list",
            "params": {}
        }))
        .unwrap();
        let list_resp = match handle_non_tool_message(&list_req) {
            Some(Ok(v)) => v,
            _ => panic!("expected ok tools/list response"),
        };
        let tools = list_resp
            .pointer("/result/tools")
            .and_then(|v| v.as_array())
            .unwrap();
        assert_eq!(tools.len(), 10);
        let names: Vec<&str> = tools
            .iter()
            .filter_map(|t| t.get("name").and_then(|x| x.as_str()))
            .collect();
        assert!(names.contains(&"mail_list_accounts"));
        assert!(names.contains(&"mail_download_attachment"));
        assert!(names.contains(&"mail_reply"));
    }

    #[test]
    fn test_mcp_content_length_framing() {
        let body = r#"{"jsonrpc":"2.0","id":7,"method":"ping"}"#;
        let framed = format!("Content-Length: {}\r\n\r\n{body}", body.len());
        let mut reader = BufReader::new(framed.as_bytes());
        let (bytes, use_cl) = read_frame(&mut reader).unwrap().unwrap();
        assert!(use_cl);
        assert_eq!(std::str::from_utf8(&bytes).unwrap(), body);
        let mut out = Vec::new();
        write_frame(&mut out, &json!({"ok": true}), true).unwrap();
        let s = String::from_utf8(out).unwrap();
        assert!(s.starts_with("Content-Length: "));
        assert!(s.ends_with("{\"ok\":true}"));
    }
}
