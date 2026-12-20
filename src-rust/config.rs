use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

use chrono::Local;

pub const DEFAULT_HOST: &str = "127.0.0.1";
pub const DEFAULT_PORT: u16 = 19872;
const MAX_LOG_BYTES: u64 = 1024 * 1024;

pub fn resolve_data_dir() -> PathBuf {
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        if !local.trim().is_empty() {
            return PathBuf::from(local).join("com.joel.mail.rust");
        }
    }
    if let Ok(home) = std::env::var("USERPROFILE") {
        if !home.trim().is_empty() {
            return PathBuf::from(home)
                .join("AppData")
                .join("Local")
                .join("com.joel.mail.rust");
        }
    }
    PathBuf::from("data")
}

pub fn ensure_data_dirs(data_dir: &Path) -> Result<(), String> {
    fs::create_dir_all(data_dir).map_err(|e| format!("create data dir failed: {e}"))?;
    fs::create_dir_all(data_dir.join("attachments"))
        .map_err(|e| format!("create attachments dir failed: {e}"))?;
    fs::create_dir_all(data_dir.join("webview2"))
        .map_err(|e| format!("create webview2 dir failed: {e}"))?;
    Ok(())
}

pub fn log_app(data_dir: &Path, msg: &str) {
    let path = data_dir.join("app.log");
    if let Ok(meta) = fs::metadata(&path) {
        if meta.len() > MAX_LOG_BYTES {
            let bak = data_dir.join("app.log.bak");
            let _ = fs::remove_file(&bak);
            let _ = fs::rename(&path, &bak);
        }
    }
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(&path) {
        let ts = Local::now().format("%Y-%m-%d %H:%M:%S");
        let _ = writeln!(f, "[{ts}] {msg}");
    }
}
