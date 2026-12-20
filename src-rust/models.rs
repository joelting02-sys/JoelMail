use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Category {
    pub id: String,
    pub name: String,
    pub color: String,
    pub order_index: i32,
    pub expanded: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountPublic {
    pub id: String,
    pub name: String,
    pub display_name: String,
    pub email: String,
    pub username: String,
    pub auth_type: String,
    pub oauth_provider: String,
    pub imap_host: String,
    pub imap_port: u16,
    pub imap_security: String,
    pub smtp_host: String,
    pub smtp_port: u16,
    pub smtp_security: String,
    pub color: String,
    pub signature_text: String,
    pub sync_period_days: i32,
    pub sync_interval: i32,
    pub enabled: bool,
    pub category_id: String,
    pub order_index: i32,
    pub last_sync_at: i64,
    pub last_error: String,
    pub created_at: i64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountSecret {
    pub access_token: String,
    pub refresh_token: String,
    pub password: String,
    pub expires_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Folder {
    pub id: String,
    pub account_id: String,
    pub name: String,
    pub path: String,
    pub folder_type: String,
    pub uid_validity: u32,
    pub total_count: i64,
    pub unread_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AttachmentMeta {
    pub index: usize,
    pub filename: String,
    pub content_type: String,
    pub size: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MessageSummary {
    pub id: String,
    pub account_id: String,
    pub account_email: String,
    pub account_color: String,
    pub folder_id: String,
    pub folder_type: String,
    pub uid: u32,
    pub subject: String,
    pub from_name: String,
    pub from_email: String,
    pub date_ts: i64,
    pub snippet: String,
    pub is_read: bool,
    pub is_starred: bool,
    pub has_attachments: bool,
    pub body_fetched: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MessageDetail {
    pub id: String,
    pub account_id: String,
    pub account_email: String,
    pub account_color: String,
    pub folder_id: String,
    pub folder_type: String,
    pub uid: u32,
    pub message_id: String,
    pub thread_key: String,
    pub subject: String,
    pub from_name: String,
    pub from_email: String,
    pub to_list: Vec<String>,
    pub cc_list: Vec<String>,
    pub reply_to: String,
    pub date_ts: i64,
    pub snippet: String,
    pub body_text: String,
    pub body_html: String,
    pub is_read: bool,
    pub is_starred: bool,
    pub has_attachments: bool,
    pub attachments: Vec<AttachmentMeta>,
    pub body_fetched: bool,
}

fn default_sync_limit() -> i32 {
    10
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub theme: String,
    pub ui_scale: String,
    pub list_density: String,
    pub language: String,
    pub close_to_tray: bool,
    pub dark_mail_content: bool,
    pub block_remote_images: bool,
    pub show_avatars: bool,
    pub mark_read_delay_ms: i64,
    pub sidebar_width: i32,
    pub list_width: i32,
    #[serde(default = "default_sync_limit")]
    pub sync_limit: i32,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            theme: "system".to_string(),
            ui_scale: "medium".to_string(),
            list_density: "comfortable".to_string(),
            language: "zh-CN".to_string(),
            close_to_tray: true,
            dark_mail_content: false,
            block_remote_images: true,
            show_avatars: true,
            mark_read_delay_ms: 800,
            sidebar_width: 248,
            list_width: 340,
            sync_limit: 10,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EmailConfigSuggestion {
    pub domain: String,
    pub provider_id: String,
    pub provider_name: String,
    pub auth_method: String,
    pub oauth_provider: String,
    pub imap_host: String,
    pub imap_port: u16,
    pub imap_security: String,
    pub smtp_host: String,
    pub smtp_port: u16,
    pub smtp_security: String,
    pub mx_host: String,
    pub no_mx: bool,
    pub google_site_verified: bool,
    pub parent_mx_provider: String,
    pub note_code: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TriageRequest {
    pub action: String, // "read" | "unread" | "star" | "unstar" | "archive" | "trash" | "delete" | "move"
    pub message_ids: Vec<String>,
    #[serde(default)]
    pub target_folder_id: String,
}

#[derive(Debug, Clone)]
pub struct TriageTarget {
    pub account_id: String,
    pub folder_id: String,
    pub uid: u32,
    pub remote_id: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SendAttachment {
    pub filename: String,
    pub content_type: String,
    pub content_base64: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SendMailRequest {
    pub account_id: String,
    pub to: Vec<String>,
    #[serde(default)]
    pub cc: Vec<String>,
    #[serde(default)]
    pub bcc: Vec<String>,
    pub subject: String,
    #[serde(default)]
    pub body_text: String,
    #[serde(default)]
    pub body_html: String,
    #[serde(default)]
    pub in_reply_to: String,
    #[serde(default)]
    pub references: String,
    #[serde(default)]
    pub attachments: Vec<SendAttachment>,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncStatusInfo {
    pub account_id: String,
    pub syncing: bool,
    pub stage: String,
    pub progress: String,
    pub error: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OAuthConfiguredFlags {
    pub google: bool,
    pub microsoft: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SseEvent {
    pub kind: String,
    pub payload: serde_json::Value,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BootstrapResponse {
    pub categories: Vec<Category>,
    pub accounts: Vec<AccountPublic>,
    pub folders: Vec<Folder>,
    pub settings: AppSettings,
    pub oauth_configured: OAuthConfiguredFlags,
    pub syncing_accounts: Vec<String>,
    pub data_dir: String,
}
