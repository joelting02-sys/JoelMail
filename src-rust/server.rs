use std::collections::{HashMap, HashSet};
use std::convert::Infallible;
use std::sync::{Arc, Mutex};

use axum::extract::{Path, Query, State};
use axum::http::{header, StatusCode};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, patch, post, put};
use axum::{Json, Router};
use serde::Deserialize;
use tao::event_loop::EventLoopProxy;
use tokio::net::TcpListener;
use tokio::sync::broadcast;
use tokio_stream::wrappers::BroadcastStream;
use tokio_stream::StreamExt;

use crate::app::UserEvent;
use crate::autodiscover::detect_email_config;
use crate::imap_client::{
    fetch_attachment_bytes, fetch_message_body_on_demand, sync_account_with_mode,
    sync_triage_targets_to_imap, test_password_connection,
};
use crate::models::{AppSettings, BootstrapResponse, SendMailRequest, SseEvent, TriageRequest};
use crate::oauth::{configured_flags, OAuthManager};
use crate::smtp_client::send_mail;
use crate::store::AppStore;

const UI_INDEX_HTML: &str = include_str!("../ui/index.html");
const UI_STYLES_CSS: &str = include_str!("../ui/styles.css");
const UI_APP_JS: &str = include_str!("../ui/app.js");
const UI_FAVICON_SVG: &str = include_str!("../ui/favicon.svg");

#[derive(Clone)]
pub struct AppState {
    pub store: Arc<AppStore>,
    pub oauth: Arc<OAuthManager>,
    pub events_tx: broadcast::Sender<SseEvent>,
    pub syncing_accounts: Arc<Mutex<HashSet<String>>>,
    pub proxy: Option<EventLoopProxy<UserEvent>>,
}

impl AppState {
    pub fn spawn_sync(&self, account_id: String) {
        self.spawn_sync_mode(account_id, false);
    }

    pub fn spawn_sync_mode(&self, account_id: String, full: bool) {
        {
            let mut set = match self.syncing_accounts.lock() {
                Ok(g) => g,
                Err(_) => return,
            };
            if set.contains(&account_id) {
                return;
            }
            set.insert(account_id.clone());
        }
        let store = Arc::clone(&self.store);
        let oauth = Arc::clone(&self.oauth);
        let tx = self.events_tx.clone();
        let syncing = Arc::clone(&self.syncing_accounts);
        tokio::spawn(async move {
            let _ = sync_account_with_mode(store, oauth, account_id.clone(), tx, full).await;
            if let Ok(mut set) = syncing.lock() {
                set.remove(&account_id);
            }
        });
    }
}

pub async fn start_server(listener: TcpListener, state: AppState) -> Result<(), String> {
    let app = Router::new()
        .route("/", get(serve_index))
        .route("/styles.css", get(serve_css))
        .route("/app.js", get(serve_js))
        .route("/favicon.svg", get(serve_favicon))
        .route("/api/bootstrap", get(api_bootstrap))
        .route("/api/events", get(api_events))
        .route("/api/categories", get(api_list_categories).post(api_create_category))
        .route("/api/categories/reorder", put(api_reorder_categories))
        .route("/api/categories/{id}", patch(api_update_category).delete(api_delete_category))
        .route("/api/categories/{id}/sync", post(api_sync_category))
        .route("/api/accounts", get(api_list_accounts).post(api_create_password_account))
        .route("/api/accounts/reorder", put(api_reorder_accounts))
        .route("/api/accounts/detect", post(api_detect_email))
        .route("/api/accounts/oauth/start", post(api_oauth_start))
        .route("/api/accounts/oauth/cancel", post(api_oauth_cancel))
        .route("/api/accounts/{id}", patch(api_update_account).delete(api_delete_account))
        .route("/api/accounts/{id}/category", patch(api_set_account_category))
        .route("/api/accounts/{id}/sync", post(api_sync_account))
        .route("/api/sync/all", post(api_sync_all))
        .route("/api/messages", get(api_list_messages))
        .route("/api/messages/{id}", get(api_get_message))
        .route("/api/messages/{id}/attachments/{idx}", get(api_download_attachment))
        .route("/api/messages/triage", post(api_triage_messages))
        .route("/api/messages/mark-all-read", post(api_mark_all_read))
        .route("/api/send", post(api_send_mail))
        .route("/api/settings", get(api_get_settings).put(api_update_settings))
        .route("/api/open-url", post(api_open_url))
        .route("/api/mcp/status", get(api_mcp_status))
        .route("/api/mcp/test", post(api_mcp_test))
        .route("/api/window/show", post(api_window_show))
        .with_state(state);

    axum::serve(listener, app)
        .await
        .map_err(|e| format!("axum server failed: {e}"))
}

async fn serve_index() -> Response {
    (
        [
            (header::CONTENT_TYPE, "text/html; charset=utf-8"),
            (header::CACHE_CONTROL, "no-store, max-age=0"),
        ],
        UI_INDEX_HTML,
    )
        .into_response()
}

async fn serve_css() -> Response {
    (
        [
            (header::CONTENT_TYPE, "text/css; charset=utf-8"),
            (header::CACHE_CONTROL, "no-store, max-age=0"),
        ],
        UI_STYLES_CSS,
    )
        .into_response()
}

async fn serve_js() -> Response {
    (
        [
            (header::CONTENT_TYPE, "application/javascript; charset=utf-8"),
            (header::CACHE_CONTROL, "no-store, max-age=0"),
        ],
        UI_APP_JS,
    )
        .into_response()
}

async fn serve_favicon() -> Response {
    (
        [
            (header::CONTENT_TYPE, "image/svg+xml"),
            (header::CACHE_CONTROL, "no-store, max-age=0"),
        ],
        UI_FAVICON_SVG,
    )
        .into_response()
}

fn err_resp(status: StatusCode, msg: impl Into<String>) -> Response {
    (
        status,
        Json(serde_json::json!({ "error": msg.into() })),
    )
        .into_response()
}

async fn api_bootstrap(State(state): State<AppState>) -> Response {
    let categories = state.store.list_categories().unwrap_or_default();
    let accounts = state.store.list_accounts().unwrap_or_default();
    let folders = state.store.list_folders(None).unwrap_or_default();
    let settings = state.store.get_settings();
    let syncing_accounts: Vec<String> = state
        .syncing_accounts
        .lock()
        .map(|s| s.iter().cloned().collect())
        .unwrap_or_default();
    Json(BootstrapResponse {
        categories,
        accounts,
        folders,
        settings,
        oauth_configured: configured_flags(),
        syncing_accounts,
        data_dir: state.store.data_dir.to_string_lossy().to_string(),
    })
    .into_response()
}

async fn api_events(
    State(state): State<AppState>,
) -> Sse<impl tokio_stream::Stream<Item = Result<Event, Infallible>>> {
    let rx = state.events_tx.subscribe();
    let stream = BroadcastStream::new(rx).filter_map(|msg| match msg {
        Ok(ev) => {
            let data = serde_json::to_string(&ev.payload).unwrap_or_else(|_| "{}".to_string());
            Some(Ok(Event::default().event(ev.kind).data(data)))
        }
        Err(_) => None,
    });
    Sse::new(stream).keep_alive(KeepAlive::default())
}

async fn api_list_categories(State(state): State<AppState>) -> Response {
    match state.store.list_categories() {
        Ok(list) => Json(list).into_response(),
        Err(e) => err_resp(StatusCode::INTERNAL_SERVER_ERROR, e),
    }
}

#[derive(Deserialize)]
struct CreateCatReq {
    name: String,
    color: Option<String>,
}

async fn api_create_category(
    State(state): State<AppState>,
    Json(req): Json<CreateCatReq>,
) -> Response {
    match state.store.create_category(&req.name, req.color.as_deref()) {
        Ok(cat) => Json(cat).into_response(),
        Err(e) => err_resp(StatusCode::BAD_REQUEST, e),
    }
}

#[derive(Deserialize)]
struct UpdateCatReq {
    name: Option<String>,
    color: Option<String>,
    expanded: Option<bool>,
}

async fn api_update_category(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<UpdateCatReq>,
) -> Response {
    match state
        .store
        .update_category(&id, req.name.as_deref(), req.color.as_deref(), req.expanded)
    {
        Ok(()) => Json(serde_json::json!({ "ok": true })).into_response(),
        Err(e) => err_resp(StatusCode::BAD_REQUEST, e),
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ReorderCategoriesReq {
    ordered_ids: Vec<String>,
}

async fn api_reorder_categories(
    State(state): State<AppState>,
    Json(req): Json<ReorderCategoriesReq>,
) -> Response {
    match state.store.reorder_categories(&req.ordered_ids) {
        Ok(()) => Json(serde_json::json!({ "ok": true })).into_response(),
        Err(e) => err_resp(StatusCode::BAD_REQUEST, e),
    }
}

async fn api_delete_category(State(state): State<AppState>, Path(id): Path<String>) -> Response {
    match state.store.delete_category(&id) {
        Ok(()) => Json(serde_json::json!({ "ok": true })).into_response(),
        Err(e) => err_resp(StatusCode::BAD_REQUEST, e),
    }
}

fn is_full_sync(q: &HashMap<String, String>) -> bool {
    q.get("full")
        .map(|v| v == "true" || v == "1")
        .unwrap_or(false)
}

async fn api_sync_category(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let full = is_full_sync(&q);
    if let Ok(accounts) = state.store.list_accounts() {
        for acc in accounts {
            if acc.category_id == id {
                state.spawn_sync_mode(acc.id, full);
            }
        }
    }
    Json(serde_json::json!({ "ok": true })).into_response()
}

async fn api_list_accounts(State(state): State<AppState>) -> Response {
    match state.store.list_accounts() {
        Ok(list) => Json(list).into_response(),
        Err(e) => err_resp(StatusCode::INTERNAL_SERVER_ERROR, e),
    }
}

#[derive(Deserialize)]
struct DetectReq {
    email: String,
}

async fn api_detect_email(Json(req): Json<DetectReq>) -> Response {
    let suggestion = detect_email_config(&req.email).await;
    Json(suggestion).into_response()
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct OAuthStartReq {
    provider: String,
    #[serde(default)]
    category_id: String,
    #[serde(default)]
    login_hint: String,
}

async fn api_oauth_start(
    State(state): State<AppState>,
    Json(req): Json<OAuthStartReq>,
) -> Response {
    match state
        .oauth
        .start_flow(
            req.provider,
            req.category_id,
            req.login_hint,
            Arc::clone(&state.store),
            state.events_tx.clone(),
        )
        .await
    {
        Ok(auth_url) => {
            open_url_system(&auth_url);
            Json(serde_json::json!({ "authUrl": auth_url })).into_response()
        }
        Err(e) => err_resp(StatusCode::BAD_REQUEST, e),
    }
}

async fn api_oauth_cancel(State(state): State<AppState>) -> Response {
    state.oauth.cancel().await;
    Json(serde_json::json!({ "ok": true })).into_response()
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CreatePasswordAccountReq {
    email: String,
    #[serde(default)]
    username: String,
    password: String,
    imap_host: String,
    #[serde(default = "default_imap_port")]
    imap_port: u16,
    #[serde(default = "default_tls")]
    imap_security: String,
    smtp_host: String,
    #[serde(default = "default_smtp_port")]
    smtp_port: u16,
    #[serde(default = "default_starttls")]
    smtp_security: String,
    #[serde(default)]
    category_id: String,
}

fn default_imap_port() -> u16 {
    993
}
fn default_smtp_port() -> u16 {
    587
}
fn default_tls() -> String {
    "tls".to_string()
}
fn default_starttls() -> String {
    "starttls".to_string()
}

async fn api_create_password_account(
    State(state): State<AppState>,
    Json(req): Json<CreatePasswordAccountReq>,
) -> Response {
    if req.email.trim().is_empty() || !req.email.contains('@') {
        return err_resp(StatusCode::BAD_REQUEST, "请输入有效的邮箱地址");
    }
    if req.password.is_empty() {
        return err_resp(StatusCode::BAD_REQUEST, "请输入密码或授权码");
    }
    if req.imap_host.trim().is_empty() || req.smtp_host.trim().is_empty() {
        return err_resp(StatusCode::BAD_REQUEST, "请填写 IMAP 和 SMTP 服务器地址");
    }
    let test_user = if req.username.trim().is_empty() {
        req.email.trim().to_string()
    } else {
        req.username.trim().to_string()
    };
    if let Err(e) = test_password_connection(
        req.imap_host.trim().to_string(),
        req.imap_port,
        req.imap_security.trim().to_string(),
        test_user.clone(),
        req.email.trim().to_string(),
        req.password.clone(),
    )
    .await
    {
        return err_resp(StatusCode::BAD_REQUEST, e);
    }

    match state.store.create_password_account(
        &req.email,
        &test_user,
        &req.password,
        &req.imap_host,
        req.imap_port,
        &req.imap_security,
        &req.smtp_host,
        req.smtp_port,
        &req.smtp_security,
        &req.category_id,
    ) {
        Ok(acc) => {
            state.spawn_sync(acc.id.clone());
            Json(acc).into_response()
        }
        Err(e) => err_resp(StatusCode::BAD_REQUEST, e),
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct UpdateAccountReq {
    name: Option<String>,
    display_name: Option<String>,
    color: Option<String>,
    signature_text: Option<String>,
    category_id: Option<String>,
    sync_interval: Option<i32>,
}

async fn api_update_account(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<UpdateAccountReq>,
) -> Response {
    match state.store.update_account(
        &id,
        req.name.as_deref(),
        req.display_name.as_deref(),
        req.color.as_deref(),
        req.signature_text.as_deref(),
        req.category_id.as_deref(),
        req.sync_interval,
    ) {
        Ok(acc) => Json(acc).into_response(),
        Err(e) => err_resp(StatusCode::BAD_REQUEST, e),
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SetCatReq {
    category_id: String,
}

async fn api_set_account_category(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<SetCatReq>,
) -> Response {
    match state.store.set_account_category(&id, &req.category_id) {
        Ok(()) => Json(serde_json::json!({ "ok": true })).into_response(),
        Err(e) => err_resp(StatusCode::BAD_REQUEST, e),
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ReorderAccountsReq {
    category_id: String,
    ordered_ids: Vec<String>,
}

async fn api_reorder_accounts(
    State(state): State<AppState>,
    Json(req): Json<ReorderAccountsReq>,
) -> Response {
    match state.store.reorder_accounts(&req.category_id, &req.ordered_ids) {
        Ok(()) => Json(serde_json::json!({ "ok": true })).into_response(),
        Err(e) => err_resp(StatusCode::BAD_REQUEST, e),
    }
}

async fn api_delete_account(State(state): State<AppState>, Path(id): Path<String>) -> Response {
    match state.store.delete_account(&id) {
        Ok(()) => Json(serde_json::json!({ "ok": true })).into_response(),
        Err(e) => err_resp(StatusCode::BAD_REQUEST, e),
    }
}

async fn api_sync_account(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    state.spawn_sync_mode(id, is_full_sync(&q));
    Json(serde_json::json!({ "ok": true })).into_response()
}

async fn api_sync_all(
    State(state): State<AppState>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let full = is_full_sync(&q);
    if let Ok(accounts) = state.store.list_accounts() {
        for acc in accounts {
            if acc.enabled {
                state.spawn_sync_mode(acc.id, full);
            }
        }
    }
    Json(serde_json::json!({ "ok": true })).into_response()
}

async fn api_list_messages(
    State(state): State<AppState>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let scope = q.get("scope").map(String::as_str).unwrap_or("all");
    let id = q.get("id").map(String::as_str).unwrap_or("");
    let filter = q.get("filter").map(String::as_str).unwrap_or("all");
    let search = q.get("q").map(String::as_str).unwrap_or("");
    let sort = q.get("sort").map(String::as_str).unwrap_or("newest");
    let limit = q
        .get("limit")
        .and_then(|s| s.parse::<i64>().ok())
        .unwrap_or(60);
    let offset = q
        .get("offset")
        .and_then(|s| s.parse::<i64>().ok())
        .unwrap_or(0);

    match state
        .store
        .list_messages(scope, id, filter, search, sort, limit, offset)
    {
        Ok((items, total)) => Json(serde_json::json!({ "items": items, "total": total })).into_response(),
        Err(e) => err_resp(StatusCode::BAD_REQUEST, e),
    }
}

async fn api_get_message(State(state): State<AppState>, Path(id): Path<String>) -> Response {
    let detail_opt = match state.store.get_message_detail(&id) {
        Ok(d) => d,
        Err(e) => return err_resp(StatusCode::INTERNAL_SERVER_ERROR, e),
    };
    let Some(detail) = detail_opt else {
        return err_resp(StatusCode::NOT_FOUND, "邮件不存在");
    };
    if !detail.body_fetched {
        let _ = fetch_message_body_on_demand(&state.store, &state.oauth, &id).await;
    }
    match state.store.get_message_detail(&id) {
        Ok(Some(d)) => Json(d).into_response(),
        _ => Json(detail).into_response(),
    }
}

async fn api_download_attachment(
    State(state): State<AppState>,
    Path((id, idx)): Path<(String, usize)>,
) -> Response {
    match fetch_attachment_bytes(&state.store, &state.oauth, &id, idx).await {
        Ok((filename, ct, bytes)) => {
            let safe_name = filename.replace(['"', '\r', '\n'], "_");
            (
                [
                    (header::CONTENT_TYPE, ct),
                    (
                        header::CONTENT_DISPOSITION,
                        format!("attachment; filename=\"{safe_name}\""),
                    ),
                ],
                bytes,
            )
                .into_response()
        }
        Err(e) => err_resp(StatusCode::BAD_REQUEST, e),
    }
}

async fn api_triage_messages(
    State(state): State<AppState>,
    Json(req): Json<TriageRequest>,
) -> Response {
    if req.message_ids.is_empty() {
        return Json(serde_json::json!({ "ok": true })).into_response();
    }
    let store = Arc::clone(&state.store);
    let oauth = Arc::clone(&state.oauth);
    let action = req.action.clone();
    let dest = req.target_folder_id.clone();

    // Capture remote UID / Gmail ID targets BEFORE local delete/archive/trash removes SQLite rows.
    let targets = store.get_triage_targets(&req.message_ids).unwrap_or_default();
    let _ = store.apply_local_triage(&req.action, &req.message_ids, &req.target_folder_id);
    let tx = state.events_tx.clone();
    tokio::spawn(async move {
        let _ = sync_triage_targets_to_imap(store, oauth, action, targets, dest).await;
        let _ = tx.send(SseEvent {
            kind: "messages_updated".to_string(),
            payload: serde_json::json!({}),
        });
    });
    let _ = state.events_tx.send(SseEvent {
        kind: "messages_updated".to_string(),
        payload: serde_json::json!({}),
    });
    Json(serde_json::json!({ "ok": true })).into_response()
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct MarkAllReadReq {
    scope: String,
    id: Option<String>,
}

async fn api_mark_all_read(
    State(state): State<AppState>,
    Json(req): Json<MarkAllReadReq>,
) -> Response {
    let id = req.id.unwrap_or_default();
    let ids = match state.store.mark_all_read(&req.scope, &id) {
        Ok(v) => v,
        Err(e) => return err_resp(StatusCode::BAD_REQUEST, e),
    };
    let count = ids.len();
    if !ids.is_empty() {
        let store = Arc::clone(&state.store);
        let oauth = Arc::clone(&state.oauth);
        let tx = state.events_tx.clone();
        let targets = store.get_triage_targets(&ids).unwrap_or_default();
        let syncing = Arc::clone(&state.syncing_accounts);
        let mut locked_aids: Vec<String> = Vec::new();
        if let Ok(mut set) = syncing.lock() {
            for t in &targets {
                if !locked_aids.contains(&t.account_id) && set.insert(t.account_id.clone()) {
                    locked_aids.push(t.account_id.clone());
                }
            }
        }
        tokio::spawn(async move {
            let _ = sync_triage_targets_to_imap(
                store,
                oauth,
                "read".to_string(),
                targets,
                String::new(),
            )
            .await;
            if let Ok(mut set) = syncing.lock() {
                for aid in &locked_aids {
                    set.remove(aid);
                }
            }
            let _ = tx.send(SseEvent {
                kind: "messages_updated".to_string(),
                payload: serde_json::json!({}),
            });
        });
        let _ = state.events_tx.send(SseEvent {
            kind: "messages_updated".to_string(),
            payload: serde_json::json!({}),
        });
    }
    Json(serde_json::json!({ "ok": true, "markedCount": count })).into_response()
}

async fn api_send_mail(
    State(state): State<AppState>,
    Json(req): Json<SendMailRequest>,
) -> Response {
    let account_id = req.account_id.clone();
    match send_mail(Arc::clone(&state.store), Arc::clone(&state.oauth), req).await {
        Ok(()) => {
            state.spawn_sync(account_id);
            Json(serde_json::json!({ "ok": true })).into_response()
        }
        Err(e) => err_resp(StatusCode::BAD_REQUEST, e),
    }
}

async fn api_get_settings(State(state): State<AppState>) -> Response {
    Json(state.store.get_settings()).into_response()
}

async fn api_update_settings(
    State(state): State<AppState>,
    Json(req): Json<AppSettings>,
) -> Response {
    match state.store.update_settings(&req) {
        Ok(saved) => Json(saved).into_response(),
        Err(e) => err_resp(StatusCode::BAD_REQUEST, e),
    }
}

#[derive(Deserialize)]
struct OpenUrlReq {
    url: String,
}

async fn api_open_url(Json(req): Json<OpenUrlReq>) -> Response {
    let trimmed = req.url.trim();
    if !(trimmed.starts_with("https://")
        || trimmed.starts_with("http://")
        || trimmed.starts_with("mailto:"))
    {
        return err_resp(StatusCode::BAD_REQUEST, "仅支持打开 http/https/mailto 链接");
    }
    open_url_system(trimmed);
    Json(serde_json::json!({ "ok": true })).into_response()
}

async fn api_mcp_status() -> Response {
    Json(crate::mcp::build_mcp_status()).into_response()
}

async fn api_mcp_test() -> Response {
    let res = tokio::task::spawn_blocking(crate::mcp::run_mcp_self_test)
        .await
        .unwrap_or_else(|e| serde_json::json!({ "success": false, "error": e.to_string() }));
    Json(res).into_response()
}

async fn api_window_show(State(state): State<AppState>) -> Response {
    if let Some(ref proxy) = state.proxy {
        let _ = proxy.send_event(UserEvent::ShowWindow);
    }
    Json(serde_json::json!({ "ok": true })).into_response()
}

#[cfg(windows)]
pub fn open_url_system(url: &str) {
    use std::ptr;
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    let op: Vec<u16> = "open\0".encode_utf16().collect();
    let target: Vec<u16> = url.encode_utf16().chain(Some(0)).collect();
    unsafe {
        ShellExecuteW(
            ptr::null_mut(),
            op.as_ptr(),
            target.as_ptr(),
            ptr::null(),
            ptr::null(),
            SW_SHOWNORMAL,
        );
    }
}

#[cfg(not(windows))]
pub fn open_url_system(_url: &str) {}

#[cfg(windows)]
pub fn open_folder_in_explorer(path: &std::path::Path) {
    use std::ptr;
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    let op: Vec<u16> = "open\0".encode_utf16().collect();
    let target: Vec<u16> = path
        .to_string_lossy()
        .encode_utf16()
        .chain(Some(0))
        .collect();
    unsafe {
        ShellExecuteW(
            ptr::null_mut(),
            op.as_ptr(),
            target.as_ptr(),
            ptr::null(),
            ptr::null(),
            SW_SHOWNORMAL,
        );
    }
}

#[cfg(not(windows))]
pub fn open_folder_in_explorer(_path: &std::path::Path) {}
