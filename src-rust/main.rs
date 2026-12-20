#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod autodiscover;
mod config;
mod crypto;
mod gmail_api;
mod imap_client;
mod mcp;
mod models;
mod oauth;
mod server;
mod smtp_client;
mod store;

use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use chrono::Utc;
use tokio::net::TcpListener;
use tokio::sync::broadcast;

use crate::app::{
    create_event_loop, notify_existing_instance, run_desktop_shell, SingleInstanceGuard,
};
use crate::config::{ensure_data_dirs, log_app, resolve_data_dir, DEFAULT_HOST, DEFAULT_PORT};
use crate::oauth::OAuthManager;
use crate::server::{start_server, AppState};
use crate::store::AppStore;

fn parse_cli() -> (bool, bool, u16) {
    let args: Vec<String> = std::env::args().collect();
    let mut headless = false;
    let mut start_in_tray = false;
    let mut port = DEFAULT_PORT;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--headless" => headless = true,
            "--tray" | "--minimized" | "--background" => start_in_tray = true,
            "--port" if i + 1 < args.len() => {
                if let Ok(p) = args[i + 1].parse::<u16>() {
                    port = p;
                }
                i += 1;
            }
            _ => {}
        }
        i += 1;
    }
    (headless, start_in_tray, port)
}

#[cfg(windows)]
fn show_error_dialog(msg: &str) {
    use std::ptr;
    use windows_sys::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR, MB_OK};
    let text: Vec<u16> = msg.encode_utf16().chain(Some(0)).collect();
    let title: Vec<u16> = "JoelMail\0".encode_utf16().collect();
    unsafe {
        MessageBoxW(
            ptr::null_mut(),
            text.as_ptr(),
            title.as_ptr(),
            MB_OK | MB_ICONERROR,
        );
    }
}

#[cfg(not(windows))]
fn show_error_dialog(msg: &str) {
    eprintln!("{msg}");
}

fn main() {
    let raw_args: Vec<String> = std::env::args().collect();
    if mcp::should_run_mcp(&raw_args) {
        mcp::run_mcp_stdio(&raw_args);
        return;
    }

    let (headless, start_in_tray, port) = parse_cli();

    let _guard = match SingleInstanceGuard::acquire() {
        Ok(Some(g)) => g,
        Ok(None) => {
            notify_existing_instance(port);
            return;
        }
        Err(e) => {
            if !headless {
                show_error_dialog(&format!("单实例检查失败：{e}"));
            }
            return;
        }
    };

    let data_dir = resolve_data_dir();
    if let Err(e) = ensure_data_dirs(&data_dir) {
        if !headless {
            show_error_dialog(&e);
        }
        std::process::exit(1);
    }

    let store = match AppStore::init(data_dir.clone()) {
        Ok(s) => Arc::new(s),
        Err(e) => {
            if !headless {
                show_error_dialog(&format!("初始化本地数据库失败：{e}"));
            }
            std::process::exit(1);
        }
    };

    log_app(&data_dir, &format!("JoelMail starting on {DEFAULT_HOST}:{port}"));

    let rt = match tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
    {
        Ok(r) => r,
        Err(e) => {
            show_error_dialog(&format!("Tokio runtime init failed: {e}"));
            std::process::exit(1);
        }
    };

    let (events_tx, _) = broadcast::channel(128);
    let oauth = Arc::new(OAuthManager::new());
    let syncing_accounts = Arc::new(Mutex::new(HashSet::new()));

    let listener = match rt.block_on(TcpListener::bind((DEFAULT_HOST, port))) {
        Ok(l) => l,
        Err(e) => {
            show_error_dialog(&format!("无法绑定本地端口 {DEFAULT_HOST}:{port}：{e}"));
            std::process::exit(1);
        }
    };

    if headless {
        let state = AppState {
            store,
            oauth,
            events_tx,
            syncing_accounts,
            proxy: None,
        };
        let _ = rt.block_on(start_server(listener, state));
        return;
    }

    let (event_loop, proxy) = create_event_loop();
    let state = AppState {
        store: Arc::clone(&store),
        oauth,
        events_tx,
        syncing_accounts,
        proxy: Some(proxy.clone()),
    };

    let state_srv = state.clone();
    rt.spawn(async move {
        let _ = start_server(listener, state_srv).await;
    });

    // Periodic background mail sync (checks every 60s)
    let state_sync = state.clone();
    rt.spawn(async move {
        loop {
            tokio::time::sleep(Duration::from_secs(60)).await;
            let now = Utc::now().timestamp();
            if let Ok(accounts) = state_sync.store.list_accounts() {
                for acc in accounts {
                    if !acc.enabled || acc.sync_interval <= 0 {
                        continue;
                    }
                    let due = now - acc.last_sync_at >= (acc.sync_interval as i64) * 60;
                    if due {
                        state_sync.spawn_sync(acc.id);
                    }
                }
            }
        }
    });

    let state_tray = state.clone();
    let _rt_handle = rt.handle().clone();
    if let Err(e) = run_desktop_shell(
        event_loop,
        proxy,
        port,
        &data_dir,
        store,
        start_in_tray,
        Box::new(move || {
            if let Ok(accounts) = state_tray.store.list_accounts() {
                for acc in accounts {
                    if acc.enabled {
                        state_tray.spawn_sync(acc.id);
                    }
                }
            }
        }),
    ) {
        log_app(&data_dir, &format!("Desktop shell error: {e}"));
        show_error_dialog(&e);
    }
}
