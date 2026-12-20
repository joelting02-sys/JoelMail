use std::path::{Path, PathBuf};
use std::sync::Mutex;

use chrono::Utc;
use rusqlite::{params, Connection, OptionalExtension};
use uuid::Uuid;

use crate::crypto::{decrypt_string, encrypt_string};
use crate::models::{
    AccountPublic, AccountSecret, AppSettings, AttachmentMeta, Category, Folder, MessageDetail,
    MessageSummary, TriageTarget,
};

const CATEGORY_COLORS: &[&str] = &[
    "#7C3AED", "#2563EB", "#059669", "#D97706", "#E11D48", "#0891B2", "#EA580C", "#64748B",
];

pub struct AppStore {
    conn: Mutex<Connection>,
    pub data_dir: PathBuf,
}

impl AppStore {
    pub fn init(data_dir: PathBuf) -> Result<Self, String> {
        let db_path = data_dir.join("mail.db");
        let conn = Connection::open(&db_path).map_err(|e| format!("open db failed: {e}"))?;
        Self::setup_connection(&conn)?;
        Ok(Self {
            conn: Mutex::new(conn),
            data_dir,
        })
    }

    #[cfg(test)]
    pub fn init_in_memory() -> Result<Self, String> {
        let conn = Connection::open_in_memory().map_err(|e| format!("open memory db: {e}"))?;
        Self::setup_connection(&conn)?;
        Ok(Self {
            conn: Mutex::new(conn),
            data_dir: PathBuf::from("."),
        })
    }

    fn setup_connection(conn: &Connection) -> Result<(), String> {
        conn.execute_batch(
            r#"
            PRAGMA journal_mode = WAL;
            PRAGMA foreign_keys = ON;
            PRAGMA busy_timeout = 5000;

            CREATE TABLE IF NOT EXISTS categories (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                color TEXT NOT NULL DEFAULT '#7C3AED',
                order_index INTEGER NOT NULL DEFAULT 0,
                expanded INTEGER NOT NULL DEFAULT 1
            );

            CREATE TABLE IF NOT EXISTS accounts (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL DEFAULT '',
                display_name TEXT NOT NULL DEFAULT '',
                email TEXT NOT NULL UNIQUE COLLATE NOCASE,
                username TEXT NOT NULL DEFAULT '',
                auth_type TEXT NOT NULL DEFAULT 'oauth2',
                oauth_provider TEXT NOT NULL DEFAULT '',
                imap_host TEXT NOT NULL DEFAULT '',
                imap_port INTEGER NOT NULL DEFAULT 993,
                imap_security TEXT NOT NULL DEFAULT 'tls',
                smtp_host TEXT NOT NULL DEFAULT '',
                smtp_port INTEGER NOT NULL DEFAULT 587,
                smtp_security TEXT NOT NULL DEFAULT 'starttls',
                color TEXT NOT NULL DEFAULT '#7C3AED',
                signature_text TEXT NOT NULL DEFAULT '',
                sync_period_days INTEGER NOT NULL DEFAULT 90,
                sync_interval INTEGER NOT NULL DEFAULT 5,
                enabled INTEGER NOT NULL DEFAULT 1,
                category_id TEXT NOT NULL DEFAULT '',
                order_index INTEGER NOT NULL DEFAULT 0,
                secret_dpapi BLOB,
                last_sync_at INTEGER NOT NULL DEFAULT 0,
                last_error TEXT NOT NULL DEFAULT '',
                created_at INTEGER NOT NULL DEFAULT 0
            );

            CREATE TABLE IF NOT EXISTS folders (
                id TEXT PRIMARY KEY,
                account_id TEXT NOT NULL,
                name TEXT NOT NULL,
                path TEXT NOT NULL,
                folder_type TEXT NOT NULL DEFAULT 'folder',
                uid_validity INTEGER NOT NULL DEFAULT 0,
                total_count INTEGER NOT NULL DEFAULT 0,
                unread_count INTEGER NOT NULL DEFAULT 0,
                UNIQUE(account_id, path),
                FOREIGN KEY(account_id) REFERENCES accounts(id) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS messages (
                id TEXT PRIMARY KEY,
                account_id TEXT NOT NULL,
                folder_id TEXT NOT NULL,
                uid INTEGER NOT NULL,
                message_id TEXT NOT NULL DEFAULT '',
                thread_key TEXT NOT NULL DEFAULT '',
                subject TEXT NOT NULL DEFAULT '',
                from_name TEXT NOT NULL DEFAULT '',
                from_email TEXT NOT NULL DEFAULT '',
                to_json TEXT NOT NULL DEFAULT '[]',
                cc_json TEXT NOT NULL DEFAULT '[]',
                reply_to TEXT NOT NULL DEFAULT '',
                date_ts INTEGER NOT NULL DEFAULT 0,
                snippet TEXT NOT NULL DEFAULT '',
                body_text TEXT NOT NULL DEFAULT '',
                body_html TEXT NOT NULL DEFAULT '',
                is_read INTEGER NOT NULL DEFAULT 0,
                is_starred INTEGER NOT NULL DEFAULT 0,
                has_attachments INTEGER NOT NULL DEFAULT 0,
                attachments_json TEXT NOT NULL DEFAULT '[]',
                raw_size INTEGER NOT NULL DEFAULT 0,
                body_fetched INTEGER NOT NULL DEFAULT 0,
                UNIQUE(folder_id, uid),
                FOREIGN KEY(account_id) REFERENCES accounts(id) ON DELETE CASCADE,
                FOREIGN KEY(folder_id) REFERENCES folders(id) ON DELETE CASCADE
            );

            CREATE INDEX IF NOT EXISTS idx_messages_folder_date ON messages(folder_id, date_ts DESC);
            CREATE INDEX IF NOT EXISTS idx_messages_account_date ON messages(account_id, date_ts DESC);

            CREATE VIRTUAL TABLE IF NOT EXISTS messages_fts USING fts5(
                subject,
                from_name,
                from_email,
                snippet,
                body_text,
                content='messages',
                content_rowid='rowid'
            );

            CREATE TRIGGER IF NOT EXISTS messages_ai AFTER INSERT ON messages BEGIN
                INSERT INTO messages_fts(rowid, subject, from_name, from_email, snippet, body_text)
                VALUES (new.rowid, new.subject, new.from_name, new.from_email, new.snippet, new.body_text);
            END;

            CREATE TRIGGER IF NOT EXISTS messages_ad AFTER DELETE ON messages BEGIN
                INSERT INTO messages_fts(messages_fts, rowid, subject, from_name, from_email, snippet, body_text)
                VALUES ('delete', old.rowid, old.subject, old.from_name, old.from_email, old.snippet, old.body_text);
            END;

            CREATE TRIGGER IF NOT EXISTS messages_au AFTER UPDATE OF subject, from_name, from_email, snippet, body_text ON messages BEGIN
                INSERT INTO messages_fts(messages_fts, rowid, subject, from_name, from_email, snippet, body_text)
                VALUES ('delete', old.rowid, old.subject, old.from_name, old.from_email, old.snippet, old.body_text);
                INSERT INTO messages_fts(rowid, subject, from_name, from_email, snippet, body_text)
                VALUES (new.rowid, new.subject, new.from_name, new.from_email, new.snippet, new.body_text);
            END;

            CREATE TABLE IF NOT EXISTS settings (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );
            "#,
        )
        .map_err(|e| format!("schema init failed: {e}"))?;
        let _ = conn.execute("ALTER TABLE messages ADD COLUMN remote_id TEXT NOT NULL DEFAULT ''", []);
        let _ = conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_messages_folder_remote ON messages(folder_id, remote_id)",
            [],
        );
        Ok(())
    }

    #[allow(dead_code)]
    pub fn attachments_dir(&self) -> PathBuf {
        self.data_dir.join("attachments")
    }

    // ------------------------------------------------------------------------
    // Categories
    // ------------------------------------------------------------------------

    pub fn list_categories(&self) -> Result<Vec<Category>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let mut stmt = conn
            .prepare("SELECT id, name, color, order_index, expanded FROM categories ORDER BY order_index ASC, name ASC")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |row| {
                Ok(Category {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    color: row.get(2)?,
                    order_index: row.get(3)?,
                    expanded: row.get::<_, i32>(4)? != 0,
                })
            })
            .map_err(|e| e.to_string())?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r.map_err(|e| e.to_string())?);
        }
        Ok(out)
    }

    pub fn create_category(&self, name: &str, color: Option<&str>) -> Result<Category, String> {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            return Err("分类名称不能为空".to_string());
        }
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let count: i32 = conn
            .query_row("SELECT COUNT(*) FROM categories", [], |r| r.get(0))
            .unwrap_or(0);
        let picked_color = color
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or(CATEGORY_COLORS[(count as usize) % CATEGORY_COLORS.len()]);
        let cat = Category {
            id: Uuid::new_v4().to_string(),
            name: trimmed.to_string(),
            color: picked_color.to_string(),
            order_index: count,
            expanded: true,
        };
        conn.execute(
            "INSERT INTO categories (id, name, color, order_index, expanded) VALUES (?1, ?2, ?3, ?4, 1)",
            params![cat.id, cat.name, cat.color, cat.order_index],
        )
        .map_err(|e| e.to_string())?;
        Ok(cat)
    }

    pub fn update_category(
        &self,
        id: &str,
        name: Option<&str>,
        color: Option<&str>,
        expanded: Option<bool>,
    ) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        if let Some(n) = name {
            let trimmed = n.trim();
            if !trimmed.is_empty() {
                conn.execute(
                    "UPDATE categories SET name = ?1 WHERE id = ?2",
                    params![trimmed, id],
                )
                .map_err(|e| e.to_string())?;
            }
        }
        if let Some(c) = color {
            if !c.trim().is_empty() {
                conn.execute(
                    "UPDATE categories SET color = ?1 WHERE id = ?2",
                    params![c.trim(), id],
                )
                .map_err(|e| e.to_string())?;
            }
        }
        if let Some(exp) = expanded {
            conn.execute(
                "UPDATE categories SET expanded = ?1 WHERE id = ?2",
                params![if exp { 1 } else { 0 }, id],
            )
            .map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    pub fn delete_category(&self, id: &str) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute(
            "UPDATE accounts SET category_id = '' WHERE category_id = ?1",
            params![id],
        )
        .map_err(|e| e.to_string())?;
        conn.execute("DELETE FROM categories WHERE id = ?1", params![id])
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn reorder_categories(&self, ordered_ids: &[String]) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;
        let mut seen = std::collections::HashSet::new();
        let mut next_idx: i32 = 0;
        for raw_id in ordered_ids {
            let cid = raw_id.trim();
            if cid.is_empty() || !seen.insert(cid.to_string()) {
                continue;
            }
            let changed = tx
                .execute(
                    "UPDATE categories SET order_index = ?1 WHERE id = ?2",
                    params![next_idx, cid],
                )
                .map_err(|e| e.to_string())?;
            if changed > 0 {
                next_idx += 1;
            }
        }
        let remaining: Vec<String> = {
            let mut stmt = tx
                .prepare("SELECT id FROM categories ORDER BY order_index ASC, name ASC")
                .map_err(|e| e.to_string())?;
            let rows = stmt
                .query_map([], |r| r.get::<_, String>(0))
                .map_err(|e| e.to_string())?;
            let mut out = Vec::new();
            for r in rows {
                let rid = r.map_err(|e| e.to_string())?;
                if !seen.contains(&rid) {
                    out.push(rid);
                }
            }
            out
        };
        for rid in remaining {
            tx.execute(
                "UPDATE categories SET order_index = ?1 WHERE id = ?2",
                params![next_idx, rid],
            )
            .map_err(|e| e.to_string())?;
            next_idx += 1;
        }
        tx.commit().map_err(|e| e.to_string())?;
        Ok(())
    }

    // ------------------------------------------------------------------------
    // Accounts
    // ------------------------------------------------------------------------

    fn map_account_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<AccountPublic> {
        Ok(AccountPublic {
            id: row.get(0)?,
            name: row.get(1)?,
            display_name: row.get(2)?,
            email: row.get(3)?,
            username: row.get(4)?,
            auth_type: row.get(5)?,
            oauth_provider: row.get(6)?,
            imap_host: row.get(7)?,
            imap_port: row.get::<_, i32>(8)? as u16,
            imap_security: row.get(9)?,
            smtp_host: row.get(10)?,
            smtp_port: row.get::<_, i32>(11)? as u16,
            smtp_security: row.get(12)?,
            color: row.get(13)?,
            signature_text: row.get(14)?,
            sync_period_days: row.get(15)?,
            sync_interval: row.get(16)?,
            enabled: row.get::<_, i32>(17)? != 0,
            category_id: row.get(18)?,
            order_index: row.get(19)?,
            last_sync_at: row.get(20)?,
            last_error: row.get(21)?,
            created_at: row.get(22)?,
        })
    }

    pub fn list_accounts(&self) -> Result<Vec<AccountPublic>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let mut stmt = conn
            .prepare(
                "SELECT id, name, display_name, email, username, auth_type, oauth_provider,
                        imap_host, imap_port, imap_security, smtp_host, smtp_port, smtp_security,
                        color, signature_text, sync_period_days, sync_interval, enabled,
                        category_id, order_index, last_sync_at, last_error, created_at
                 FROM accounts ORDER BY order_index ASC, created_at ASC",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], Self::map_account_row)
            .map_err(|e| e.to_string())?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r.map_err(|e| e.to_string())?);
        }
        Ok(out)
    }

    pub fn get_account(&self, id: &str) -> Result<Option<AccountPublic>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.query_row(
            "SELECT id, name, display_name, email, username, auth_type, oauth_provider,
                    imap_host, imap_port, imap_security, smtp_host, smtp_port, smtp_security,
                    color, signature_text, sync_period_days, sync_interval, enabled,
                    category_id, order_index, last_sync_at, last_error, created_at
             FROM accounts WHERE id = ?1",
            params![id],
            Self::map_account_row,
        )
        .optional()
        .map_err(|e| e.to_string())
    }

    pub fn get_account_secret(&self, id: &str) -> Result<AccountSecret, String> {
        let blob: Option<Vec<u8>> = {
            let conn = self.conn.lock().map_err(|e| e.to_string())?;
            conn.query_row(
                "SELECT secret_dpapi FROM accounts WHERE id = ?1",
                params![id],
                |row| row.get(0),
            )
            .optional()
            .map_err(|e| e.to_string())?
            .flatten()
        };
        let Some(data) = blob else {
            return Ok(AccountSecret::default());
        };
        if data.is_empty() {
            return Ok(AccountSecret::default());
        }
        let json = decrypt_string(&data)?;
        if json.trim().is_empty() {
            return Ok(AccountSecret::default());
        }
        serde_json::from_str(&json).map_err(|e| format!("parse secret failed: {e}"))
    }

    pub fn save_account_secret(&self, id: &str, secret: &AccountSecret) -> Result<(), String> {
        let json = serde_json::to_string(secret).map_err(|e| e.to_string())?;
        let enc = encrypt_string(&json)?;
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute(
            "UPDATE accounts SET secret_dpapi = ?1 WHERE id = ?2",
            params![enc, id],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn upsert_oauth_account(
        &self,
        provider: &str,
        email: &str,
        category_id: &str,
        secret: &AccountSecret,
    ) -> Result<(AccountPublic, bool), String> {
        let email_clean = email.trim().to_lowercase();
        let (imap_host, imap_port, imap_sec, smtp_host, smtp_port, smtp_sec) = match provider {
            "google" => (
                "imap.gmail.com",
                993u16,
                "tls",
                "smtp.gmail.com",
                587u16,
                "starttls",
            ),
            "microsoft" => (
                "outlook.office365.com",
                993u16,
                "tls",
                "smtp.office365.com",
                587u16,
                "starttls",
            ),
            _ => return Err(format!("Unsupported OAuth provider: {provider}")),
        };

        let existing_id: Option<String> = {
            let conn = self.conn.lock().map_err(|e| e.to_string())?;
            conn.query_row(
                "SELECT id FROM accounts WHERE email = ?1 COLLATE NOCASE",
                params![email_clean],
                |r| r.get(0),
            )
            .optional()
            .map_err(|e| e.to_string())?
        };

        let enc = encrypt_string(&serde_json::to_string(secret).map_err(|e| e.to_string())?)?;
        let now = Utc::now().timestamp();
        let (id, created) = if let Some(eid) = existing_id {
            let conn = self.conn.lock().map_err(|e| e.to_string())?;
            conn.execute(
                "UPDATE accounts
                 SET auth_type = 'oauth2', oauth_provider = ?1, imap_host = ?2, imap_port = ?3,
                     imap_security = ?4, smtp_host = ?5, smtp_port = ?6, smtp_security = ?7,
                     secret_dpapi = ?8, last_error = '',
                     category_id = CASE WHEN ?9 <> '' THEN ?9 ELSE category_id END
                 WHERE id = ?10",
                params![
                    provider,
                    imap_host,
                    imap_port as i32,
                    imap_sec,
                    smtp_host,
                    smtp_port as i32,
                    smtp_sec,
                    enc,
                    category_id,
                    eid
                ],
            )
            .map_err(|e| e.to_string())?;
            (eid, false)
        } else {
            let conn = self.conn.lock().map_err(|e| e.to_string())?;
            let count: i32 = conn
                .query_row("SELECT COUNT(*) FROM accounts", [], |r| r.get(0))
                .unwrap_or(0);
            let local_part = email_clean.split('@').next().unwrap_or(&email_clean);
            let color = CATEGORY_COLORS[(count as usize) % CATEGORY_COLORS.len()];
            let new_id = Uuid::new_v4().to_string();
            conn.execute(
                "INSERT INTO accounts (
                    id, name, display_name, email, username, auth_type, oauth_provider,
                    imap_host, imap_port, imap_security, smtp_host, smtp_port, smtp_security,
                    color, category_id, order_index, secret_dpapi, created_at
                ) VALUES (?1, ?2, ?3, ?4, ?5, 'oauth2', ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17)",
                params![
                    new_id,
                    local_part,
                    local_part,
                    email_clean,
                    email_clean,
                    provider,
                    imap_host,
                    imap_port as i32,
                    imap_sec,
                    smtp_host,
                    smtp_port as i32,
                    smtp_sec,
                    color,
                    category_id,
                    count,
                    enc,
                    now
                ],
            )
            .map_err(|e| e.to_string())?;
            (new_id, true)
        };

        let acc = self
            .get_account(&id)?
            .ok_or_else(|| "account missing after upsert".to_string())?;
        Ok((acc, created))
    }

    #[allow(clippy::too_many_arguments)]
    pub fn create_password_account(
        &self,
        email: &str,
        username: &str,
        password: &str,
        imap_host: &str,
        imap_port: u16,
        imap_security: &str,
        smtp_host: &str,
        smtp_port: u16,
        smtp_security: &str,
        category_id: &str,
    ) -> Result<AccountPublic, String> {
        let email_clean = email.trim().to_lowercase();
        let user_clean = if username.trim().is_empty() {
            email_clean.clone()
        } else {
            username.trim().to_string()
        };
        let secret = AccountSecret {
            password: password.to_string(),
            ..Default::default()
        };
        let enc = encrypt_string(&serde_json::to_string(&secret).map_err(|e| e.to_string())?)?;
        let now = Utc::now().timestamp();

        let new_id = {
            let conn = self.conn.lock().map_err(|e| e.to_string())?;
            let exists: Option<String> = conn
                .query_row(
                    "SELECT id FROM accounts WHERE email = ?1 COLLATE NOCASE",
                    params![email_clean],
                    |r| r.get(0),
                )
                .optional()
                .map_err(|e| e.to_string())?;
            if exists.is_some() {
                return Err("该邮箱账号已经存在".to_string());
            }
            let count: i32 = conn
                .query_row("SELECT COUNT(*) FROM accounts", [], |r| r.get(0))
                .unwrap_or(0);
            let local_part = email_clean.split('@').next().unwrap_or(&email_clean);
            let color = CATEGORY_COLORS[(count as usize) % CATEGORY_COLORS.len()];
            let id = Uuid::new_v4().to_string();
            conn.execute(
                "INSERT INTO accounts (
                    id, name, display_name, email, username, auth_type, oauth_provider,
                    imap_host, imap_port, imap_security, smtp_host, smtp_port, smtp_security,
                    color, category_id, order_index, secret_dpapi, created_at
                ) VALUES (?1, ?2, ?3, ?4, ?5, 'password', '', ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)",
                params![
                    id,
                    local_part,
                    local_part,
                    email_clean,
                    user_clean,
                    imap_host.trim(),
                    imap_port as i32,
                    imap_security.trim(),
                    smtp_host.trim(),
                    smtp_port as i32,
                    smtp_security.trim(),
                    color,
                    category_id,
                    count,
                    enc,
                    now
                ],
            )
            .map_err(|e| e.to_string())?;
            id
        };

        self.get_account(&new_id)?
            .ok_or_else(|| "account missing after insert".to_string())
    }

    #[allow(clippy::too_many_arguments)]
    pub fn update_account(
        &self,
        id: &str,
        name: Option<&str>,
        display_name: Option<&str>,
        color: Option<&str>,
        signature_text: Option<&str>,
        category_id: Option<&str>,
        sync_interval: Option<i32>,
    ) -> Result<AccountPublic, String> {
        {
            let conn = self.conn.lock().map_err(|e| e.to_string())?;
            if let Some(v) = name {
                conn.execute(
                    "UPDATE accounts SET name = ?1 WHERE id = ?2",
                    params![v.trim(), id],
                )
                .map_err(|e| e.to_string())?;
            }
            if let Some(v) = display_name {
                conn.execute(
                    "UPDATE accounts SET display_name = ?1 WHERE id = ?2",
                    params![v.trim(), id],
                )
                .map_err(|e| e.to_string())?;
            }
            if let Some(v) = color {
                if !v.trim().is_empty() {
                    conn.execute(
                        "UPDATE accounts SET color = ?1 WHERE id = ?2",
                        params![v.trim(), id],
                    )
                    .map_err(|e| e.to_string())?;
                }
            }
            if let Some(v) = signature_text {
                conn.execute(
                    "UPDATE accounts SET signature_text = ?1 WHERE id = ?2",
                    params![v, id],
                )
                .map_err(|e| e.to_string())?;
            }
            if let Some(v) = category_id {
                conn.execute(
                    "UPDATE accounts SET category_id = ?1 WHERE id = ?2",
                    params![v.trim(), id],
                )
                .map_err(|e| e.to_string())?;
            }
            if let Some(v) = sync_interval {
                conn.execute(
                    "UPDATE accounts SET sync_interval = ?1 WHERE id = ?2",
                    params![v.clamp(0, 1440), id],
                )
                .map_err(|e| e.to_string())?;
            }
        }
        self.get_account(id)?
            .ok_or_else(|| "account not found".to_string())
    }

    pub fn set_account_category(&self, account_id: &str, category_id: &str) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let cid = category_id.trim();
        if !cid.is_empty() {
            let exists: Option<String> = conn
                .query_row(
                    "SELECT id FROM categories WHERE id = ?1",
                    params![cid],
                    |r| r.get(0),
                )
                .optional()
                .map_err(|e| e.to_string())?;
            if exists.is_none() {
                return Err("目标分类不存在".to_string());
            }
        }
        let next_order: i32 = conn
            .query_row(
                "SELECT COALESCE(MAX(order_index), -1) + 1 FROM accounts WHERE category_id = ?1 AND id != ?2",
                params![cid, account_id],
                |r| r.get(0),
            )
            .unwrap_or(0);
        conn.execute(
            "UPDATE accounts SET category_id = ?1, order_index = ?2 WHERE id = ?3",
            params![cid, next_order, account_id],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn reorder_accounts(&self, category_id: &str, ordered_ids: &[String]) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let cid = category_id.trim();
        if !cid.is_empty() {
            let exists: Option<String> = conn
                .query_row(
                    "SELECT id FROM categories WHERE id = ?1",
                    params![cid],
                    |r| r.get(0),
                )
                .optional()
                .map_err(|e| e.to_string())?;
            if exists.is_none() {
                return Err("目标分类不存在".to_string());
            }
        }
        let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;
        let mut seen = std::collections::HashSet::new();
        let mut next_idx: i32 = 0;
        for raw_id in ordered_ids {
            let aid = raw_id.trim();
            if aid.is_empty() || !seen.insert(aid.to_string()) {
                continue;
            }
            let changed = tx
                .execute(
                    "UPDATE accounts SET category_id = ?1, order_index = ?2 WHERE id = ?3",
                    params![cid, next_idx, aid],
                )
                .map_err(|e| e.to_string())?;
            if changed > 0 {
                next_idx += 1;
            }
        }
        let remaining: Vec<String> = {
            let mut stmt = tx
                .prepare("SELECT id FROM accounts WHERE category_id = ?1 ORDER BY order_index ASC, created_at ASC")
                .map_err(|e| e.to_string())?;
            let rows = stmt
                .query_map(params![cid], |r| r.get::<_, String>(0))
                .map_err(|e| e.to_string())?;
            let mut out = Vec::new();
            for r in rows {
                let rid = r.map_err(|e| e.to_string())?;
                if !seen.contains(&rid) {
                    out.push(rid);
                }
            }
            out
        };
        for rid in remaining {
            tx.execute(
                "UPDATE accounts SET order_index = ?1 WHERE id = ?2",
                params![next_idx, rid],
            )
            .map_err(|e| e.to_string())?;
            next_idx += 1;
        }
        tx.commit().map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn delete_account(&self, id: &str) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute("DELETE FROM accounts WHERE id = ?1", params![id])
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn set_account_sync_result(&self, id: &str, error: &str) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        if error.is_empty() {
            conn.execute(
                "UPDATE accounts SET last_sync_at = ?1, last_error = '' WHERE id = ?2",
                params![Utc::now().timestamp(), id],
            )
            .map_err(|e| e.to_string())?;
        } else {
            conn.execute(
                "UPDATE accounts SET last_error = ?1 WHERE id = ?2",
                params![error, id],
            )
            .map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    // ------------------------------------------------------------------------
    // Folders & Messages
    // ------------------------------------------------------------------------

    pub fn list_folders(&self, account_id: Option<&str>) -> Result<Vec<Folder>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let mut out = Vec::new();
        let sql_all = "SELECT id, account_id, name, path, folder_type, uid_validity, total_count, unread_count
                       FROM folders ORDER BY
                       CASE folder_type
                         WHEN 'inbox' THEN 0
                         WHEN 'starred' THEN 1
                         WHEN 'sent' THEN 2
                         WHEN 'drafts' THEN 3
                         WHEN 'archive' THEN 4
                         WHEN 'spam' THEN 5
                         WHEN 'trash' THEN 6
                         WHEN 'all' THEN 7
                         ELSE 8
                       END, name ASC";
        if let Some(aid) = account_id {
            let mut stmt = conn
                .prepare(&format!(
                    "{}",
                    sql_all.replace("ORDER BY", "WHERE account_id = ?1 ORDER BY")
                ))
                .map_err(|e| e.to_string())?;
            let rows = stmt
                .query_map(params![aid], |r| {
                    Ok(Folder {
                        id: r.get(0)?,
                        account_id: r.get(1)?,
                        name: r.get(2)?,
                        path: r.get(3)?,
                        folder_type: r.get(4)?,
                        uid_validity: r.get::<_, i64>(5)? as u32,
                        total_count: r.get(6)?,
                        unread_count: r.get(7)?,
                    })
                })
                .map_err(|e| e.to_string())?;
            for row in rows {
                out.push(row.map_err(|e| e.to_string())?);
            }
        } else {
            let mut stmt = conn.prepare(sql_all).map_err(|e| e.to_string())?;
            let rows = stmt
                .query_map([], |r| {
                    Ok(Folder {
                        id: r.get(0)?,
                        account_id: r.get(1)?,
                        name: r.get(2)?,
                        path: r.get(3)?,
                        folder_type: r.get(4)?,
                        uid_validity: r.get::<_, i64>(5)? as u32,
                        total_count: r.get(6)?,
                        unread_count: r.get(7)?,
                    })
                })
                .map_err(|e| e.to_string())?;
            for row in rows {
                out.push(row.map_err(|e| e.to_string())?);
            }
        }
        Ok(out)
    }

    pub fn get_folder(&self, folder_id: &str) -> Result<Option<Folder>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.query_row(
            "SELECT id, account_id, name, path, folder_type, uid_validity, total_count, unread_count
             FROM folders WHERE id = ?1",
            params![folder_id],
            |r| {
                Ok(Folder {
                    id: r.get(0)?,
                    account_id: r.get(1)?,
                    name: r.get(2)?,
                    path: r.get(3)?,
                    folder_type: r.get(4)?,
                    uid_validity: r.get::<_, i64>(5)? as u32,
                    total_count: r.get(6)?,
                    unread_count: r.get(7)?,
                })
            },
        )
        .optional()
        .map_err(|e| e.to_string())
    }

    pub fn find_folder_by_type(
        &self,
        account_id: &str,
        folder_type: &str,
    ) -> Result<Option<Folder>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.query_row(
            "SELECT id, account_id, name, path, folder_type, uid_validity, total_count, unread_count
             FROM folders WHERE account_id = ?1 AND folder_type = ?2 LIMIT 1",
            params![account_id, folder_type],
            |r| {
                Ok(Folder {
                    id: r.get(0)?,
                    account_id: r.get(1)?,
                    name: r.get(2)?,
                    path: r.get(3)?,
                    folder_type: r.get(4)?,
                    uid_validity: r.get::<_, i64>(5)? as u32,
                    total_count: r.get(6)?,
                    unread_count: r.get(7)?,
                })
            },
        )
        .optional()
        .map_err(|e| e.to_string())
    }

    pub fn upsert_folders(
        &self,
        account_id: &str,
        items: &[(String, String, String)], // (name, path, folder_type)
    ) -> Result<Vec<Folder>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        for (name, path, ftype) in items {
            let existing: Option<String> = conn
                .query_row(
                    "SELECT id FROM folders WHERE account_id = ?1 AND path = ?2",
                    params![account_id, path],
                    |r| r.get(0),
                )
                .optional()
                .map_err(|e| e.to_string())?;
            if let Some(fid) = existing {
                conn.execute(
                    "UPDATE folders SET name = ?1, folder_type = ?2 WHERE id = ?3",
                    params![name, ftype, fid],
                )
                .map_err(|e| e.to_string())?;
            } else {
                let fid = Uuid::new_v4().to_string();
                conn.execute(
                    "INSERT INTO folders (id, account_id, name, path, folder_type) VALUES (?1, ?2, ?3, ?4, ?5)",
                    params![fid, account_id, name, path, ftype],
                )
                .map_err(|e| e.to_string())?;
            }
        }
        drop(conn);
        self.list_folders(Some(account_id))
    }

    pub fn existing_folder_uids(&self, folder_id: &str) -> Result<Vec<(u32, bool, bool)>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let mut stmt = conn
            .prepare("SELECT uid, is_read, is_starred FROM messages WHERE folder_id = ?1")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![folder_id], |r| {
                Ok((
                    r.get::<_, i64>(0)? as u32,
                    r.get::<_, i32>(1)? != 0,
                    r.get::<_, i32>(2)? != 0,
                ))
            })
            .map_err(|e| e.to_string())?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(|e| e.to_string())?);
        }
        Ok(out)
    }

    pub fn update_message_flags_by_uid(
        &self,
        folder_id: &str,
        uid: u32,
        is_read: bool,
        is_starred: bool,
    ) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute(
            "UPDATE messages SET is_read = ?1, is_starred = ?2 WHERE folder_id = ?3 AND uid = ?4",
            params![
                if is_read { 1 } else { 0 },
                if is_starred { 1 } else { 0 },
                folder_id,
                uid as i64
            ],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn set_account_transport(
        &self,
        account_id: &str,
        imap_host: &str,
        smtp_host: &str,
    ) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute(
            "UPDATE accounts SET imap_host = ?1, smtp_host = ?2 WHERE id = ?3",
            params![imap_host, smtp_host, account_id],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn set_message_remote_id(&self, message_id: &str, remote_id: &str) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute(
            "UPDATE messages SET remote_id = ?1 WHERE id = ?2",
            params![remote_id, message_id],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn get_message_remote_id(&self, message_id: &str) -> Result<String, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.query_row(
            "SELECT remote_id FROM messages WHERE id = ?1",
            params![message_id],
            |r| r.get(0),
        )
        .optional()
        .map_err(|e| e.to_string())
        .map(|o| o.unwrap_or_default())
    }

    pub fn existing_folder_remote_ids(
        &self,
        folder_id: &str,
    ) -> Result<Vec<(String, String, bool, bool)>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let mut stmt = conn
            .prepare(
                "SELECT id, remote_id, is_read, is_starred FROM messages WHERE folder_id = ?1 AND remote_id != ''",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![folder_id], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, i32>(2)? != 0,
                    r.get::<_, i32>(3)? != 0,
                ))
            })
            .map_err(|e| e.to_string())?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(|e| e.to_string())?);
        }
        Ok(out)
    }

    pub fn update_message_flags_by_id(
        &self,
        message_id: &str,
        is_read: bool,
        is_starred: bool,
    ) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute(
            "UPDATE messages SET is_read = ?1, is_starred = ?2 WHERE id = ?3",
            params![
                if is_read { 1 } else { 0 },
                if is_starred { 1 } else { 0 },
                message_id
            ],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    pub fn upsert_message(
        &self,
        account_id: &str,
        folder_id: &str,
        uid: u32,
        message_id: &str,
        thread_key: &str,
        subject: &str,
        from_name: &str,
        from_email: &str,
        to_list: &[String],
        cc_list: &[String],
        reply_to: &str,
        date_ts: i64,
        snippet: &str,
        body_text: &str,
        body_html: &str,
        is_read: bool,
        is_starred: bool,
        attachments: &[AttachmentMeta],
        body_fetched: bool,
    ) -> Result<String, String> {
        let to_json = serde_json::to_string(to_list).unwrap_or_else(|_| "[]".to_string());
        let cc_json = serde_json::to_string(cc_list).unwrap_or_else(|_| "[]".to_string());
        let att_json = serde_json::to_string(attachments).unwrap_or_else(|_| "[]".to_string());
        let has_att = if attachments.is_empty() { 0 } else { 1 };
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let existing: Option<String> = conn
            .query_row(
                "SELECT id FROM messages WHERE folder_id = ?1 AND uid = ?2",
                params![folder_id, uid as i64],
                |r| r.get(0),
            )
            .optional()
            .map_err(|e| e.to_string())?;
        if let Some(id) = existing {
            if body_fetched {
                conn.execute(
                    "UPDATE messages SET subject=?1, from_name=?2, from_email=?3, to_json=?4, cc_json=?5,
                     reply_to=?6, date_ts=?7, snippet=?8, body_text=?9, body_html=?10,
                     is_read=?11, is_starred=?12, has_attachments=?13, attachments_json=?14,
                     body_fetched=1 WHERE id=?15",
                    params![
                        subject,
                        from_name,
                        from_email,
                        to_json,
                        cc_json,
                        reply_to,
                        date_ts,
                        snippet,
                        body_text,
                        body_html,
                        if is_read { 1 } else { 0 },
                        if is_starred { 1 } else { 0 },
                        has_att,
                        att_json,
                        id
                    ],
                )
                .map_err(|e| e.to_string())?;
            } else {
                conn.execute(
                    "UPDATE messages SET is_read=?1, is_starred=?2 WHERE id=?3",
                    params![if is_read { 1 } else { 0 }, if is_starred { 1 } else { 0 }, id],
                )
                .map_err(|e| e.to_string())?;
            }
            Ok(id)
        } else {
            let id = Uuid::new_v4().to_string();
            conn.execute(
                "INSERT INTO messages (
                    id, account_id, folder_id, uid, message_id, thread_key,
                    subject, from_name, from_email, to_json, cc_json, reply_to,
                    date_ts, snippet, body_text, body_html, is_read, is_starred,
                    has_attachments, attachments_json, body_fetched
                ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20, ?21)",
                params![
                    id,
                    account_id,
                    folder_id,
                    uid as i64,
                    message_id,
                    thread_key,
                    subject,
                    from_name,
                    from_email,
                    to_json,
                    cc_json,
                    reply_to,
                    date_ts,
                    snippet,
                    body_text,
                    body_html,
                    if is_read { 1 } else { 0 },
                    if is_starred { 1 } else { 0 },
                    has_att,
                    att_json,
                    if body_fetched { 1 } else { 0 }
                ],
            )
            .map_err(|e| e.to_string())?;
            Ok(id)
        }
    }

    pub fn update_folder_counts(&self, folder_id: &str) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let total: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM messages WHERE folder_id = ?1",
                params![folder_id],
                |r| r.get(0),
            )
            .unwrap_or(0);
        let unread: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM messages WHERE folder_id = ?1 AND is_read = 0",
                params![folder_id],
                |r| r.get(0),
            )
            .unwrap_or(0);
        conn.execute(
            "UPDATE folders SET total_count = ?1, unread_count = ?2 WHERE id = ?3",
            params![total, unread, folder_id],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn update_all_folder_counts_for_account(&self, account_id: &str) -> Result<(), String> {
        let fids: Vec<String> = {
            let conn = self.conn.lock().map_err(|e| e.to_string())?;
            let mut stmt = conn
                .prepare("SELECT id FROM folders WHERE account_id = ?1")
                .map_err(|e| e.to_string())?;
            let rows = stmt
                .query_map(params![account_id], |r| r.get::<_, String>(0))
                .map_err(|e| e.to_string())?;
            let mut v = Vec::new();
            for r in rows {
                v.push(r.map_err(|e| e.to_string())?);
            }
            v
        };
        for fid in fids {
            self.update_folder_counts(&fid)?;
        }
        Ok(())
    }

    fn build_fts_query(raw: &str) -> String {
        let terms: Vec<String> = raw
            .split_whitespace()
            .filter_map(|tok| {
                let clean = tok.replace('"', "");
                if clean.is_empty() {
                    None
                } else {
                    Some(format!("\"{clean}\"*"))
                }
            })
            .collect();
        terms.join(" ")
    }

    #[allow(clippy::too_many_arguments)]
    pub fn list_messages(
        &self,
        scope: &str,
        id: &str,
        filter: &str,
        query: &str,
        sort: &str,
        limit: i64,
        offset: i64,
    ) -> Result<(Vec<MessageSummary>, i64), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let mut where_parts: Vec<String> = Vec::new();
        let mut sql_params: Vec<rusqlite::types::Value> = Vec::new();

        match scope {
            "folder" => {
                where_parts.push("m.folder_id = ?".to_string());
                sql_params.push(id.to_string().into());
            }
            "category" => {
                where_parts.push("a.category_id = ? AND f.folder_type = 'inbox'".to_string());
                sql_params.push(id.to_string().into());
            }
            "account" => {
                where_parts.push("m.account_id = ? AND f.folder_type = 'inbox'".to_string());
                sql_params.push(id.to_string().into());
            }
            _ => {
                where_parts.push("f.folder_type = 'inbox'".to_string());
            }
        }

        match filter {
            "unread" => where_parts.push("m.is_read = 0".to_string()),
            "starred" => where_parts.push("m.is_starred = 1".to_string()),
            _ => {}
        }

        let trimmed_q = query.trim();
        let use_fts = !trimmed_q.is_empty();
        let mut join_fts = "";
        if use_fts {
            join_fts = "JOIN messages_fts ON messages_fts.rowid = m.rowid";
            where_parts.push("messages_fts MATCH ?".to_string());
            let fts_q = Self::build_fts_query(trimmed_q);
            sql_params.push(fts_q.into());
        }

        let where_sql = if where_parts.is_empty() {
            String::new()
        } else {
            format!("WHERE {}", where_parts.join(" AND "))
        };
        let order_dir = if sort == "oldest" { "ASC" } else { "DESC" };

        let count_sql = format!(
            "SELECT COUNT(*) FROM messages m
             JOIN accounts a ON a.id = m.account_id
             JOIN folders f ON f.id = m.folder_id
             {join_fts} {where_sql}"
        );
        let total: i64 = conn
            .query_row(
                &count_sql,
                rusqlite::params_from_iter(sql_params.iter().cloned()),
                |r| r.get(0),
            )
            .unwrap_or(0);

        let list_sql = format!(
            "SELECT m.id, m.account_id, a.email, a.color, m.folder_id, f.folder_type, m.uid,
                    m.subject, m.from_name, m.from_email, m.date_ts, m.snippet,
                    m.is_read, m.is_starred, m.has_attachments, m.body_fetched
             FROM messages m
             JOIN accounts a ON a.id = m.account_id
             JOIN folders f ON f.id = m.folder_id
             {join_fts} {where_sql}
             ORDER BY m.date_ts {order_dir}, m.uid {order_dir}
             LIMIT ? OFFSET ?"
        );
        let mut list_params = sql_params;
        list_params.push(limit.clamp(1, 200).into());
        list_params.push(offset.max(0).into());

        let mut stmt = conn.prepare(&list_sql).map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(rusqlite::params_from_iter(list_params), |r| {
                Ok(MessageSummary {
                    id: r.get(0)?,
                    account_id: r.get(1)?,
                    account_email: r.get(2)?,
                    account_color: r.get(3)?,
                    folder_id: r.get(4)?,
                    folder_type: r.get(5)?,
                    uid: r.get::<_, i64>(6)? as u32,
                    subject: r.get(7)?,
                    from_name: r.get(8)?,
                    from_email: r.get(9)?,
                    date_ts: r.get(10)?,
                    snippet: r.get(11)?,
                    is_read: r.get::<_, i32>(12)? != 0,
                    is_starred: r.get::<_, i32>(13)? != 0,
                    has_attachments: r.get::<_, i32>(14)? != 0,
                    body_fetched: r.get::<_, i32>(15)? != 0,
                })
            })
            .map_err(|e| e.to_string())?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(|e| e.to_string())?);
        }
        Ok((out, total))
    }

    pub fn get_message_detail(&self, id: &str) -> Result<Option<MessageDetail>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.query_row(
            "SELECT m.id, m.account_id, a.email, a.color, m.folder_id, f.folder_type, m.uid,
                    m.message_id, m.thread_key, m.subject, m.from_name, m.from_email,
                    m.to_json, m.cc_json, m.reply_to, m.date_ts, m.snippet,
                    m.body_text, m.body_html, m.is_read, m.is_starred, m.has_attachments,
                    m.attachments_json, m.body_fetched
             FROM messages m
             JOIN accounts a ON a.id = m.account_id
             JOIN folders f ON f.id = m.folder_id
             WHERE m.id = ?1",
            params![id],
            |r| {
                let to_json: String = r.get(12)?;
                let cc_json: String = r.get(13)?;
                let att_json: String = r.get(22)?;
                let to_list: Vec<String> = serde_json::from_str(&to_json).unwrap_or_default();
                let cc_list: Vec<String> = serde_json::from_str(&cc_json).unwrap_or_default();
                let attachments: Vec<AttachmentMeta> =
                    serde_json::from_str(&att_json).unwrap_or_default();
                Ok(MessageDetail {
                    id: r.get(0)?,
                    account_id: r.get(1)?,
                    account_email: r.get(2)?,
                    account_color: r.get(3)?,
                    folder_id: r.get(4)?,
                    folder_type: r.get(5)?,
                    uid: r.get::<_, i64>(6)? as u32,
                    message_id: r.get(7)?,
                    thread_key: r.get(8)?,
                    subject: r.get(9)?,
                    from_name: r.get(10)?,
                    from_email: r.get(11)?,
                    to_list,
                    cc_list,
                    reply_to: r.get(14)?,
                    date_ts: r.get(15)?,
                    snippet: r.get(16)?,
                    body_text: r.get(17)?,
                    body_html: r.get(18)?,
                    is_read: r.get::<_, i32>(19)? != 0,
                    is_starred: r.get::<_, i32>(20)? != 0,
                    has_attachments: r.get::<_, i32>(21)? != 0,
                    attachments,
                    body_fetched: r.get::<_, i32>(23)? != 0,
                })
            },
        )
        .optional()
        .map_err(|e| e.to_string())
    }

    pub fn update_message_body(
        &self,
        id: &str,
        snippet: &str,
        body_text: &str,
        body_html: &str,
        attachments: &[AttachmentMeta],
    ) -> Result<(), String> {
        let att_json = serde_json::to_string(attachments).unwrap_or_else(|_| "[]".to_string());
        let has_att = if attachments.is_empty() { 0 } else { 1 };
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute(
            "UPDATE messages
             SET snippet = ?1, body_text = ?2, body_html = ?3, has_attachments = ?4,
                 attachments_json = ?5, body_fetched = 1
             WHERE id = ?6",
            params![snippet, body_text, body_html, has_att, att_json, id],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn get_triage_targets(&self, message_ids: &[String]) -> Result<Vec<TriageTarget>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let mut stmt = conn
            .prepare("SELECT account_id, folder_id, uid, remote_id FROM messages WHERE id = ?1")
            .map_err(|e| e.to_string())?;
        let mut out = Vec::new();
        for mid in message_ids {
            if let Ok(t) = stmt.query_row(params![mid], |r| {
                Ok(TriageTarget {
                    account_id: r.get(0)?,
                    folder_id: r.get(1)?,
                    uid: r.get::<_, i64>(2)? as u32,
                    remote_id: r.get::<_, String>(3).unwrap_or_default(),
                })
            }) {
                out.push(t);
            }
        }
        Ok(out)
    }

    pub fn apply_local_triage(
        &self,
        action: &str,
        message_ids: &[String],
        target_folder_id: &str,
    ) -> Result<Vec<String>, String> {
        let mut affected_accounts = Vec::new();
        {
            let conn = self.conn.lock().map_err(|e| e.to_string())?;
            for mid in message_ids {
                let row: Option<(String, String)> = conn
                    .query_row(
                        "SELECT account_id, folder_id FROM messages WHERE id = ?1",
                        params![mid],
                        |r| Ok((r.get(0)?, r.get(1)?)),
                    )
                    .optional()
                    .map_err(|e| e.to_string())?;
                let Some((aid, _fid)) = row else { continue };
                if !affected_accounts.contains(&aid) {
                    affected_accounts.push(aid);
                }
                match action {
                    "read" => {
                        conn.execute("UPDATE messages SET is_read = 1 WHERE id = ?1", params![mid])
                            .map_err(|e| e.to_string())?;
                    }
                    "unread" => {
                        conn.execute("UPDATE messages SET is_read = 0 WHERE id = ?1", params![mid])
                            .map_err(|e| e.to_string())?;
                    }
                    "star" => {
                        conn.execute(
                            "UPDATE messages SET is_starred = 1 WHERE id = ?1",
                            params![mid],
                        )
                        .map_err(|e| e.to_string())?;
                    }
                    "unstar" => {
                        conn.execute(
                            "UPDATE messages SET is_starred = 0 WHERE id = ?1",
                            params![mid],
                        )
                        .map_err(|e| e.to_string())?;
                    }
                    "delete" | "trash" | "archive" => {
                        conn.execute("DELETE FROM messages WHERE id = ?1", params![mid])
                            .map_err(|e| e.to_string())?;
                    }
                    "move" if !target_folder_id.is_empty() => {
                        conn.execute(
                            "DELETE FROM messages WHERE id = ?1",
                            params![mid],
                        )
                        .map_err(|e| e.to_string())?;
                    }
                    _ => {}
                }
            }
        }
        for aid in &affected_accounts {
            let _ = self.update_all_folder_counts_for_account(aid);
        }
        Ok(affected_accounts)
    }

    pub fn mark_all_read(&self, scope: &str, id: &str) -> Result<Vec<String>, String> {
        let mut message_ids = Vec::new();
        let mut affected_accounts = Vec::new();
        {
            let conn = self.conn.lock().map_err(|e| e.to_string())?;
            let pairs: Vec<(String, String)> = match scope {
                "folder" => {
                    let mut stmt = conn
                        .prepare("SELECT m.id, m.account_id FROM messages m WHERE m.folder_id = ?1 AND m.is_read = 0")
                        .map_err(|e| e.to_string())?;
                    let rows = stmt
                        .query_map(params![id], |r| Ok((r.get(0)?, r.get(1)?)))
                        .map_err(|e| e.to_string())?;
                    rows.filter_map(Result::ok).collect()
                }
                "category" => {
                    let mut stmt = conn
                        .prepare(
                            "SELECT m.id, m.account_id FROM messages m
                             JOIN accounts a ON a.id = m.account_id
                             JOIN folders f ON f.id = m.folder_id
                             WHERE a.category_id = ?1 AND f.folder_type = 'inbox' AND m.is_read = 0",
                        )
                        .map_err(|e| e.to_string())?;
                    let rows = stmt
                        .query_map(params![id], |r| Ok((r.get(0)?, r.get(1)?)))
                        .map_err(|e| e.to_string())?;
                    rows.filter_map(Result::ok).collect()
                }
                "account" => {
                    let mut stmt = conn
                        .prepare(
                            "SELECT m.id, m.account_id FROM messages m
                             JOIN folders f ON f.id = m.folder_id
                             WHERE m.account_id = ?1 AND f.folder_type = 'inbox' AND m.is_read = 0",
                        )
                        .map_err(|e| e.to_string())?;
                    let rows = stmt
                        .query_map(params![id], |r| Ok((r.get(0)?, r.get(1)?)))
                        .map_err(|e| e.to_string())?;
                    rows.filter_map(Result::ok).collect()
                }
                _ => {
                    let mut stmt = conn
                        .prepare(
                            "SELECT m.id, m.account_id FROM messages m
                             JOIN folders f ON f.id = m.folder_id
                             WHERE f.folder_type = 'inbox' AND m.is_read = 0",
                        )
                        .map_err(|e| e.to_string())?;
                    let rows = stmt
                        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
                        .map_err(|e| e.to_string())?;
                    rows.filter_map(Result::ok).collect()
                }
            };
            if pairs.is_empty() {
                return Ok(Vec::new());
            }
            let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;
            for (mid, aid) in pairs {
                tx.execute("UPDATE messages SET is_read = 1 WHERE id = ?1", params![mid])
                    .map_err(|e| e.to_string())?;
                if !affected_accounts.contains(&aid) {
                    affected_accounts.push(aid);
                }
                message_ids.push(mid);
            }
            tx.commit().map_err(|e| e.to_string())?;
        }
        for aid in &affected_accounts {
            let _ = self.update_all_folder_counts_for_account(aid);
        }
        Ok(message_ids)
    }

    // ------------------------------------------------------------------------
    // Settings
    // ------------------------------------------------------------------------

    pub fn get_settings(&self) -> AppSettings {
        let mut s = AppSettings::default();
        let Ok(conn) = self.conn.lock() else {
            return s;
        };
        let get_val = |k: &str| -> Option<String> {
            conn.query_row("SELECT value FROM settings WHERE key = ?1", params![k], |r| {
                r.get(0)
            })
            .ok()
        };
        if let Some(v) = get_val("theme") {
            s.theme = v;
        }
        if let Some(v) = get_val("ui_scale") {
            if matches!(v.as_str(), "small" | "medium" | "large") {
                s.ui_scale = v;
            }
        }
        if let Some(v) = get_val("list_density") {
            if matches!(v.as_str(), "compact" | "comfortable" | "spacious") {
                s.list_density = v;
            }
        }
        if let Some(v) = get_val("language") {
            if matches!(v.as_str(), "zh-CN" | "en") {
                s.language = v;
            }
        }
        if let Some(v) = get_val("close_to_tray") {
            s.close_to_tray = v != "false";
        }
        if let Some(v) = get_val("dark_mail_content") {
            s.dark_mail_content = v == "true";
        }
        if let Some(v) = get_val("block_remote_images") {
            s.block_remote_images = v != "false";
        }
        if let Some(v) = get_val("show_avatars") {
            s.show_avatars = v != "false";
        }
        if let Some(v) = get_val("mark_read_delay_ms") {
            if let Ok(ms) = v.parse::<i64>() {
                s.mark_read_delay_ms = ms.clamp(-1, 5000);
            }
        }
        if let Some(v) = get_val("sidebar_width") {
            if let Ok(w) = v.parse::<i32>() {
                s.sidebar_width = w.clamp(190, 380);
            }
        }
        if let Some(v) = get_val("list_width") {
            if let Ok(w) = v.parse::<i32>() {
                s.list_width = w.clamp(260, 560);
            }
        }
        if let Some(v) = get_val("sync_limit") {
            if let Ok(n) = v.parse::<i32>() {
                s.sync_limit = n.clamp(5, 200);
            }
        }
        s
    }

    pub fn update_settings(&self, s: &AppSettings) -> Result<AppSettings, String> {
        let pairs = [
            ("theme", s.theme.clone()),
            ("ui_scale", s.ui_scale.clone()),
            ("list_density", s.list_density.clone()),
            ("language", s.language.clone()),
            ("close_to_tray", if s.close_to_tray { "true" } else { "false" }.to_string()),
            (
                "dark_mail_content",
                if s.dark_mail_content { "true" } else { "false" }.to_string(),
            ),
            (
                "block_remote_images",
                if s.block_remote_images { "true" } else { "false" }.to_string(),
            ),
            ("show_avatars", if s.show_avatars { "true" } else { "false" }.to_string()),
            ("mark_read_delay_ms", s.mark_read_delay_ms.clamp(-1, 5000).to_string()),
            ("sidebar_width", s.sidebar_width.clamp(190, 380).to_string()),
            ("list_width", s.list_width.clamp(260, 560).to_string()),
            ("sync_limit", s.sync_limit.clamp(5, 200).to_string()),
        ];
        {
            let conn = self.conn.lock().map_err(|e| e.to_string())?;
            for (k, v) in pairs {
                conn.execute(
                    "INSERT INTO settings (key, value) VALUES (?1, ?2)
                     ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                    params![k, v],
                )
                .map_err(|e| e.to_string())?;
            }
        }
        Ok(self.get_settings())
    }

    #[allow(dead_code)]
    pub fn db_path(&self) -> PathBuf {
        Path::new(&self.data_dir).join("mail.db")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_category_move_and_delete_preserves_account() {
        let store = AppStore::init_in_memory().unwrap();
        let cat = store.create_category("Personal", Some("#059669")).unwrap();
        let acc = store
            .create_password_account(
                "alice@example.com",
                "",
                "secret-pw",
                "imap.example.com",
                993,
                "tls",
                "smtp.example.com",
                587,
                "starttls",
                "",
            )
            .unwrap();
        assert_eq!(acc.category_id, "");
        store.set_account_category(&acc.id, &cat.id).unwrap();
        let moved = store.get_account(&acc.id).unwrap().unwrap();
        assert_eq!(moved.category_id, cat.id);

        store.delete_category(&cat.id).unwrap();
        let after = store.get_account(&acc.id).unwrap().unwrap();
        assert_eq!(after.category_id, "");
        assert_eq!(store.get_account_secret(&acc.id).unwrap().password, "secret-pw");
    }

    #[test]
    fn test_fts5_search_and_category_scope() {
        let store = AppStore::init_in_memory().unwrap();
        let cat = store.create_category("College", None).unwrap();
        let acc = store
            .create_password_account(
                "student@nkl.edu.my",
                "",
                "pw",
                "imap.gmail.com",
                993,
                "tls",
                "smtp.gmail.com",
                587,
                "starttls",
                &cat.id,
            )
            .unwrap();
        let folders = store
            .upsert_folders(&acc.id, &[("Inbox".to_string(), "INBOX".to_string(), "inbox".to_string())])
            .unwrap();
        let inbox = &folders[0];
        store
            .upsert_message(
                &acc.id,
                &inbox.id,
                1,
                "<m1@test>",
                "t1",
                "Quarterly Invoice Ready",
                "OpenAI Billing",
                "billing@openai.com",
                &["student@nkl.edu.my".to_string()],
                &[],
                "",
                1700000000,
                "Your receipt is attached",
                "Your receipt for December is ready to download.",
                "<p>Your receipt</p>",
                false,
                false,
                &[],
                true,
            )
            .unwrap();
        store.update_folder_counts(&inbox.id).unwrap();

        let (rows, total) = store
            .list_messages("category", &cat.id, "all", "Invoice", "newest", 50, 0)
            .unwrap();
        assert_eq!(total, 1);
        assert_eq!(rows[0].subject, "Quarterly Invoice Ready");

        let (body_rows, body_total) = store
            .list_messages("all", "", "unread", "December", "newest", 50, 0)
            .unwrap();
        assert_eq!(body_total, 1);
        assert_eq!(body_rows[0].from_name, "OpenAI Billing");
    }

    #[test]
    fn test_settings_persistence() {
        let store = AppStore::init_in_memory().unwrap();
        let mut s = store.get_settings();
        assert_eq!(s.ui_scale, "medium");
        assert_eq!(s.sync_limit, 10);
        s.ui_scale = "small".to_string();
        s.theme = "dark".to_string();
        s.language = "en".to_string();
        s.close_to_tray = false;
        s.sync_limit = 5;
        let saved = store.update_settings(&s).unwrap();
        assert_eq!(saved.ui_scale, "small");
        assert_eq!(saved.theme, "dark");
        assert_eq!(saved.language, "en");
        assert!(!saved.close_to_tray);
        assert_eq!(saved.sync_limit, 5);
    }

    #[test]
    fn test_mark_all_read_scopes() {
        let store = AppStore::init_in_memory().unwrap();
        let cat1 = store.create_category("Work", Some("#3B6CF5")).unwrap();
        let cat2 = store.create_category("Personal", Some("#059669")).unwrap();
        let mk_acc = |email: &str, cid: &str| {
            store
                .create_password_account(
                    email,
                    "",
                    "pw",
                    "imap.example.com",
                    993,
                    "tls",
                    "smtp.example.com",
                    587,
                    "starttls",
                    cid,
                )
                .unwrap()
        };
        let a1 = mk_acc("a1@example.com", &cat1.id);
        let a2 = mk_acc("a2@example.com", &cat1.id);
        let a3 = mk_acc("a3@example.com", &cat2.id);

        let f1 = store
            .upsert_folders(
                &a1.id,
                &[
                    ("Inbox".to_string(), "INBOX".to_string(), "inbox".to_string()),
                    ("Archive".to_string(), "ARCH".to_string(), "archive".to_string()),
                ],
            )
            .unwrap();
        let f2 = store
            .upsert_folders(&a2.id, &[("Inbox".to_string(), "INBOX".to_string(), "inbox".to_string())])
            .unwrap();
        let f3 = store
            .upsert_folders(&a3.id, &[("Inbox".to_string(), "INBOX".to_string(), "inbox".to_string())])
            .unwrap();

        let add_unread = |aid: &str, fid: &str, uid: u32, subj: &str| {
            store
                .upsert_message(
                    aid,
                    fid,
                    uid,
                    &format!("<{uid}@t>"),
                    &format!("t{uid}"),
                    subj,
                    "S",
                    "s@t.com",
                    &[],
                    &[],
                    "",
                    1700000000 + uid as i64,
                    "snip",
                    "body",
                    "",
                    false,
                    false,
                    &[],
                    true,
                )
                .unwrap()
        };
        let m_a1_in = add_unread(&a1.id, &f1[0].id, 1, "A1 inbox");
        let m_a1_arch = add_unread(&a1.id, &f1[1].id, 2, "A1 arch");
        let m_a2_in = add_unread(&a2.id, &f2[0].id, 3, "A2 inbox");
        let m_a3_in = add_unread(&a3.id, &f3[0].id, 4, "A3 inbox");

        // Scope: account (only affects inbox of a1, not archive)
        let r1 = store.mark_all_read("account", &a1.id).unwrap();
        assert_eq!(r1, vec![m_a1_in]);
        assert!(store.mark_all_read("account", &a1.id).unwrap().is_empty());

        // Scope: folder (archive of a1)
        let r2 = store.mark_all_read("folder", &f1[1].id).unwrap();
        assert_eq!(r2, vec![m_a1_arch]);

        // Scope: category (only remaining unread in cat1 = a2)
        let r3 = store.mark_all_read("category", &cat1.id).unwrap();
        assert_eq!(r3, vec![m_a2_in]);

        // Scope: all (only remaining unread inbox = a3)
        let r4 = store.mark_all_read("all", "").unwrap();
        assert_eq!(r4, vec![m_a3_in]);
        assert!(store.mark_all_read("all", "").unwrap().is_empty());
    }

    #[test]
    fn test_remote_id_and_transport_switch() {
        let store = AppStore::init_in_memory().unwrap();
        let acc = store
            .create_password_account(
                "user@example.com",
                "",
                "pw",
                "imap.gmail.com",
                993,
                "tls",
                "smtp.gmail.com",
                587,
                "starttls",
                "",
            )
            .unwrap();
        store
            .set_account_transport(&acc.id, "gmail-api", "gmail-api")
            .unwrap();
        let updated = store.get_account(&acc.id).unwrap().unwrap();
        assert_eq!(updated.imap_host, "gmail-api");
        assert_eq!(updated.smtp_host, "gmail-api");

        let folders = store
            .upsert_folders(
                &acc.id,
                &[("收件箱".to_string(), "INBOX".to_string(), "inbox".to_string())],
            )
            .unwrap();
        let inbox = &folders[0];
        let mid = store
            .upsert_message(
                &acc.id,
                &inbox.id,
                12345,
                "<g1@test>",
                "t1",
                "Hello Gmail API",
                "Sender",
                "sender@example.com",
                &["user@example.com".to_string()],
                &[],
                "",
                1700000000,
                "Snippet",
                "Body",
                "",
                false,
                false,
                &[],
                true,
            )
            .unwrap();
        store.set_message_remote_id(&mid, "18f123abc").unwrap();
        assert_eq!(store.get_message_remote_id(&mid).unwrap(), "18f123abc");

        let existing = store.existing_folder_remote_ids(&inbox.id).unwrap();
        assert_eq!(existing.len(), 1);
        assert_eq!(existing[0], (mid.clone(), "18f123abc".to_string(), false, false));

        store.update_message_flags_by_id(&mid, true, true).unwrap();
        let existing_after = store.existing_folder_remote_ids(&inbox.id).unwrap();
        assert_eq!(existing_after[0], (mid, "18f123abc".to_string(), true, true));
    }

    #[test]
    fn test_reorder_accounts_and_categories() {
        let store = AppStore::init_in_memory().unwrap();
        let cat_a = store.create_category("A", Some("#3B6CF5")).unwrap();
        let cat_b = store.create_category("B", Some("#059669")).unwrap();
        let mk = |email: &str, cid: &str| {
            store
                .create_password_account(
                    email,
                    "",
                    "pw",
                    "imap.example.com",
                    993,
                    "tls",
                    "smtp.example.com",
                    587,
                    "starttls",
                    cid,
                )
                .unwrap()
        };
        let a1 = mk("a1@example.com", &cat_a.id);
        let a2 = mk("a2@example.com", &cat_a.id);
        let a3 = mk("a3@example.com", &cat_a.id);
        let u1 = mk("u1@example.com", "");

        // Reorder within category A
        store
            .reorder_accounts(&cat_a.id, &[a3.id.clone(), a1.id.clone(), a2.id.clone()])
            .unwrap();
        let ids_a: Vec<String> = store
            .list_accounts()
            .unwrap()
            .into_iter()
            .filter(|x| x.category_id == cat_a.id)
            .map(|x| x.id)
            .collect();
        assert_eq!(ids_a, vec![a3.id.clone(), a1.id.clone(), a2.id.clone()]);

        // Move u1 into index 1 of category A
        store
            .reorder_accounts(
                &cat_a.id,
                &[a3.id.clone(), u1.id.clone(), a1.id.clone(), a2.id.clone()],
            )
            .unwrap();
        let u1_after = store.get_account(&u1.id).unwrap().unwrap();
        assert_eq!(u1_after.category_id, cat_a.id);
        let ids_a2: Vec<String> = store
            .list_accounts()
            .unwrap()
            .into_iter()
            .filter(|x| x.category_id == cat_a.id)
            .map(|x| x.id)
            .collect();
        assert_eq!(
            ids_a2,
            vec![a3.id.clone(), u1.id.clone(), a1.id.clone(), a2.id.clone()]
        );

        // Move a1, a2 to uncategorized in order [a2, a1]
        store
            .reorder_accounts("", &[a2.id.clone(), a1.id.clone()])
            .unwrap();
        let ids_uncat: Vec<String> = store
            .list_accounts()
            .unwrap()
            .into_iter()
            .filter(|x| x.category_id.is_empty())
            .map(|x| x.id)
            .collect();
        assert_eq!(ids_uncat, vec![a2.id.clone(), a1.id.clone()]);

        // Reorder categories [B, A]
        store
            .reorder_categories(&[cat_b.id.clone(), cat_a.id.clone()])
            .unwrap();
        let cat_ids: Vec<String> = store
            .list_categories()
            .unwrap()
            .into_iter()
            .map(|c| c.id)
            .collect();
        assert_eq!(cat_ids, vec![cat_b.id.clone(), cat_a.id.clone()]);

        // Invalid category rejected
        assert!(store
            .reorder_accounts("nonexistent-cat", &[a1.id])
            .is_err());
    }

    #[test]
    fn test_get_triage_targets_before_local_delete() {
        let store = AppStore::init_in_memory().unwrap();
        let acc = store
            .create_password_account(
                "del@example.com",
                "",
                "pw",
                "imap.example.com",
                993,
                "tls",
                "smtp.example.com",
                587,
                "starttls",
                "",
            )
            .unwrap();
        let folders = store
            .upsert_folders(&acc.id, &[("Inbox".to_string(), "INBOX".to_string(), "inbox".to_string())])
            .unwrap();
        let mid = store
            .upsert_message(
                &acc.id,
                &folders[0].id,
                777,
                "<d1@t>",
                "td1",
                "Trash me",
                "S",
                "s@t.com",
                &[],
                &[],
                "",
                1700000777,
                "snip",
                "body",
                "",
                false,
                false,
                &[],
                true,
            )
            .unwrap();
        store.set_message_remote_id(&mid, "gmail-abc-777").unwrap();

        let targets = store.get_triage_targets(&[mid.clone()]).unwrap();
        assert_eq!(targets.len(), 1);
        assert_eq!(targets[0].account_id, acc.id);
        assert_eq!(targets[0].folder_id, folders[0].id);
        assert_eq!(targets[0].uid, 777);
        assert_eq!(targets[0].remote_id, "gmail-abc-777");

        store.apply_local_triage("trash", &[mid.clone()], "").unwrap();
        assert!(store.get_triage_targets(&[mid]).unwrap().is_empty());
    }
}
