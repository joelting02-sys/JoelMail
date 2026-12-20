use std::path::Path;
use std::sync::Arc;

use image::imageops::FilterType;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};
use tao::window::{Icon as WindowIcon, WindowBuilder};
use wry::{WebContext, WebViewBuilder};

use crate::config::{log_app, DEFAULT_HOST};
use crate::server::open_folder_in_explorer;
use crate::store::AppStore;

const APP_ICON_PNG: &[u8] = include_bytes!("../assets/icon.png");

#[derive(Debug, Clone)]
pub enum UserEvent {
    ShowWindow,
    SyncAll,
    OpenDataDir,
    SetTheme(bool),
    ExitApp,
}

#[cfg(windows)]
pub struct SingleInstanceGuard {
    handle: windows_sys::Win32::Foundation::HANDLE,
}

#[cfg(windows)]
impl SingleInstanceGuard {
    pub fn acquire() -> Result<Option<Self>, String> {
        use std::ptr;
        use windows_sys::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS};
        use windows_sys::Win32::System::Threading::CreateMutexW;

        let name: Vec<u16> = "Local\\JoelMailRustDesktopApp\0".encode_utf16().collect();
        let handle = unsafe { CreateMutexW(ptr::null(), 1, name.as_ptr()) };
        if handle.is_null() {
            return Err(format!(
                "CreateMutexW failed: {}",
                std::io::Error::last_os_error()
            ));
        }
        if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
            unsafe {
                windows_sys::Win32::Foundation::CloseHandle(handle);
            }
            return Ok(None);
        }
        Ok(Some(Self { handle }))
    }
}

#[cfg(windows)]
impl Drop for SingleInstanceGuard {
    fn drop(&mut self) {
        unsafe {
            windows_sys::Win32::Foundation::CloseHandle(self.handle);
        }
    }
}

#[cfg(not(windows))]
pub struct SingleInstanceGuard;
#[cfg(not(windows))]
impl SingleInstanceGuard {
    pub fn acquire() -> Result<Option<Self>, String> {
        Ok(Some(Self))
    }
}

pub fn notify_existing_instance(port: u16) {
    let url = format!("http://{DEFAULT_HOST}:{port}/api/window/show");
    if let Ok(rt) = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        rt.block_on(async {
            if let Ok(client) = reqwest::Client::builder()
                .no_proxy()
                .timeout(std::time::Duration::from_secs(2))
                .build()
            {
                let _ = client.post(&url).send().await;
            }
        });
    }
}

fn load_icon_rgba(target_dim: u32) -> Option<(Vec<u8>, u32, u32)> {
    let img = image::load_from_memory_with_format(APP_ICON_PNG, image::ImageFormat::Png).ok()?;
    let resized = if img.width() == target_dim && img.height() == target_dim {
        img.to_rgba8()
    } else {
        img.resize_exact(target_dim, target_dim, FilterType::Lanczos3)
            .to_rgba8()
    };
    let (w, h) = resized.dimensions();
    Some((resized.into_raw(), w, h))
}

#[cfg(windows)]
fn apply_dark_titlebar(window: &tao::window::Window, is_dark: bool) {
    use tao::platform::windows::WindowExtWindows;
    use windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute;

    let hwnd = window.hwnd() as windows_sys::Win32::Foundation::HWND;
    let enabled: i32 = if is_dark { 1 } else { 0 };
    unsafe {
        let hr = DwmSetWindowAttribute(
            hwnd,
            20,
            &enabled as *const i32 as *const _,
            std::mem::size_of::<i32>() as u32,
        );
        if hr != 0 {
            let _ = DwmSetWindowAttribute(
                hwnd,
                19,
                &enabled as *const i32 as *const _,
                std::mem::size_of::<i32>() as u32,
            );
        }
    }
}

#[cfg(not(windows))]
fn apply_dark_titlebar(_window: &tao::window::Window, _is_dark: bool) {}

#[cfg(windows)]
mod win_tray {
    use std::ptr;

    use tao::event_loop::EventLoopProxy;
    use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::UI::Shell::{
        Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyIcon, DestroyMenu,
        DestroyWindow, GetCursorPos, GetWindowLongPtrW, LoadIconW, LoadImageW, PostMessageW,
        RegisterClassW, SetForegroundWindow, SetWindowLongPtrW, TrackPopupMenu, GWLP_USERDATA,
        IDI_APPLICATION, IMAGE_ICON, LR_DEFAULTCOLOR, MF_SEPARATOR, MF_STRING, TPM_BOTTOMALIGN,
        TPM_LEFTALIGN, TPM_RETURNCMD, WM_LBUTTONDBLCLK, WM_LBUTTONUP, WM_NULL, WM_RBUTTONUP,
        WM_USER, WNDCLASSW,
    };

    use super::UserEvent;

    const WM_TRAY_CALLBACK: u32 = WM_USER + 109;
    const CMD_OPEN: usize = 2001;
    const CMD_SYNC: usize = 2002;
    const CMD_DATA_DIR: usize = 2003;
    const CMD_EXIT: usize = 2004;

    pub struct WinTray {
        hwnd: HWND,
        hicon: windows_sys::Win32::UI::WindowsAndMessaging::HICON,
        owns_icon: bool,
    }

    fn to_wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(Some(0)).collect()
    }

    unsafe extern "system" fn tray_wnd_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        if msg == WM_TRAY_CALLBACK {
            let ptr_val = GetWindowLongPtrW(hwnd, GWLP_USERDATA);
            if ptr_val != 0 {
                let proxy = &*(ptr_val as *const EventLoopProxy<UserEvent>);
                match lparam as u32 {
                    WM_LBUTTONDBLCLK | WM_LBUTTONUP => {
                        let _ = proxy.send_event(UserEvent::ShowWindow);
                    }
                    WM_RBUTTONUP => {
                        show_menu(hwnd, proxy);
                    }
                    _ => {}
                }
            }
            return 0;
        }
        DefWindowProcW(hwnd, msg, wparam, lparam)
    }

    unsafe fn show_menu(hwnd: HWND, proxy: &EventLoopProxy<UserEvent>) {
        let hmenu = CreatePopupMenu();
        if hmenu.is_null() {
            return;
        }
        AppendMenuW(hmenu, MF_STRING, CMD_OPEN, to_wide("打开 JoelMail").as_ptr());
        AppendMenuW(hmenu, MF_STRING, CMD_SYNC, to_wide("立即同步所有邮箱").as_ptr());
        AppendMenuW(hmenu, MF_STRING, CMD_DATA_DIR, to_wide("打开数据目录").as_ptr());
        AppendMenuW(hmenu, MF_SEPARATOR, 0, ptr::null());
        AppendMenuW(hmenu, MF_STRING, CMD_EXIT, to_wide("退出").as_ptr());

        let mut pt = POINT { x: 0, y: 0 };
        GetCursorPos(&mut pt);
        SetForegroundWindow(hwnd);
        let cmd = TrackPopupMenu(
            hmenu,
            TPM_LEFTALIGN | TPM_BOTTOMALIGN | TPM_RETURNCMD,
            pt.x,
            pt.y,
            0,
            hwnd,
            ptr::null(),
        );
        PostMessageW(hwnd, WM_NULL, 0, 0);
        DestroyMenu(hmenu);

        match cmd as usize {
            CMD_OPEN => {
                let _ = proxy.send_event(UserEvent::ShowWindow);
            }
            CMD_SYNC => {
                let _ = proxy.send_event(UserEvent::SyncAll);
            }
            CMD_DATA_DIR => {
                let _ = proxy.send_event(UserEvent::OpenDataDir);
            }
            CMD_EXIT => {
                let _ = proxy.send_event(UserEvent::ExitApp);
            }
            _ => {}
        }
    }

    impl WinTray {
        pub fn create(proxy: EventLoopProxy<UserEvent>) -> Result<Self, String> {
            unsafe {
                let hinst = GetModuleHandleW(ptr::null());
                let class_name = to_wide("JoelMailRustTrayClass");
                let wc = WNDCLASSW {
                    lpfnWndProc: Some(tray_wnd_proc),
                    hInstance: hinst,
                    lpszClassName: class_name.as_ptr(),
                    ..std::mem::zeroed()
                };
                RegisterClassW(&wc);

                let hwnd = CreateWindowExW(
                    0,
                    class_name.as_ptr(),
                    class_name.as_ptr(),
                    0,
                    0,
                    0,
                    0,
                    0,
                    ptr::null_mut(),
                    ptr::null_mut(),
                    hinst,
                    ptr::null(),
                );
                if hwnd.is_null() {
                    return Err("CreateWindowExW failed".to_string());
                }
                let boxed = Box::into_raw(Box::new(proxy));
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, boxed as isize);

                let loaded =
                    LoadImageW(hinst, 1usize as *const u16, IMAGE_ICON, 32, 32, LR_DEFAULTCOLOR);
                let (hicon, owns_icon) = if !loaded.is_null() {
                    (loaded as _, true)
                } else {
                    (LoadIconW(ptr::null_mut(), IDI_APPLICATION), false)
                };

                let tip_w = to_wide("JoelMail");
                let mut sz_tip = [0u16; 128];
                let copy_len = tip_w.len().min(127);
                sz_tip[..copy_len].copy_from_slice(&tip_w[..copy_len]);

                let mut nid = NOTIFYICONDATAW {
                    cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
                    hWnd: hwnd,
                    uID: 1,
                    uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
                    uCallbackMessage: WM_TRAY_CALLBACK,
                    hIcon: hicon,
                    szTip: sz_tip,
                    ..std::mem::zeroed()
                };
                if Shell_NotifyIconW(NIM_ADD, &mut nid) == 0 {
                    DestroyWindow(hwnd);
                    if owns_icon && !hicon.is_null() {
                        DestroyIcon(hicon);
                    }
                    return Err("Shell_NotifyIconW failed".to_string());
                }
                Ok(Self {
                    hwnd,
                    hicon,
                    owns_icon,
                })
            }
        }
    }

    impl Drop for WinTray {
        fn drop(&mut self) {
            unsafe {
                let mut nid = NOTIFYICONDATAW {
                    cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
                    hWnd: self.hwnd,
                    uID: 1,
                    ..std::mem::zeroed()
                };
                Shell_NotifyIconW(NIM_DELETE, &mut nid);
                DestroyWindow(self.hwnd);
                if self.owns_icon && !self.hicon.is_null() {
                    DestroyIcon(self.hicon);
                }
            }
        }
    }
}

#[cfg(not(windows))]
mod win_tray {
    use super::UserEvent;
    use tao::event_loop::EventLoopProxy;
    pub struct WinTray;
    impl WinTray {
        pub fn create(_proxy: EventLoopProxy<UserEvent>) -> Result<Self, String> {
            Err("Tray unavailable".to_string())
        }
    }
}

pub fn create_event_loop() -> (
    tao::event_loop::EventLoop<UserEvent>,
    EventLoopProxy<UserEvent>,
) {
    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();
    (event_loop, proxy)
}

struct ActiveWebView {
    webview: wry::WebView,
    _context: wry::WebContext,
}

#[cfg(windows)]
fn bring_window_to_front(window: &tao::window::Window) {
    use tao::platform::windows::WindowExtWindows;
    use windows_sys::Win32::UI::WindowsAndMessaging::SetForegroundWindow;
    unsafe {
        let _ = SetForegroundWindow(window.hwnd() as _);
    }
}

#[cfg(not(windows))]
fn bring_window_to_front(_window: &tao::window::Window) {}

#[cfg(windows)]
fn suspend_webview(active: &ActiveWebView) {
    use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2_3;
    use webview2_com::TrySuspendCompletedHandler;
    use windows_core::Interface;
    use wry::WebViewExtWindows;

    let controller = active.webview.controller();
    unsafe {
        let _ = controller.SetIsVisible(false);
        if let Ok(core) = controller.CoreWebView2() {
            if let Ok(wv3) = core.cast::<ICoreWebView2_3>() {
                let handler = TrySuspendCompletedHandler::create(Box::new(|_err, _ok| Ok(())));
                let _ = wv3.TrySuspend(&handler);
            }
        }
    }
}

#[cfg(not(windows))]
fn suspend_webview(_active: &ActiveWebView) {}

#[cfg(windows)]
fn resume_webview(active: &ActiveWebView) {
    use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2_3;
    use windows_core::Interface;
    use wry::WebViewExtWindows;

    let controller = active.webview.controller();
    unsafe {
        if let Ok(core) = controller.CoreWebView2() {
            if let Ok(wv3) = core.cast::<ICoreWebView2_3>() {
                let _ = wv3.Resume();
            }
        }
        let _ = controller.SetIsVisible(true);
    }
}

#[cfg(not(windows))]
fn resume_webview(_active: &ActiveWebView) {}

fn mount_webview(
    window: &tao::window::Window,
    wv_data_dir: &Path,
    app_url: &str,
    is_dark: bool,
    ipc_proxy: EventLoopProxy<UserEvent>,
) -> Result<ActiveWebView, String> {
    let _ = std::fs::create_dir_all(wv_data_dir);
    let mut context = WebContext::new(Some(wv_data_dir.to_path_buf()));
    let bg = if is_dark {
        (13, 14, 17, 255)
    } else {
        (244, 244, 246, 255)
    };
    let webview = WebViewBuilder::with_web_context(&mut context)
        .with_url(app_url)
        .with_background_color(bg)
        .with_ipc_handler(move |req| {
            let msg = req.body().trim();
            if msg == "theme:dark" {
                let _ = ipc_proxy.send_event(UserEvent::SetTheme(true));
            } else if msg == "theme:light" {
                let _ = ipc_proxy.send_event(UserEvent::SetTheme(false));
            }
        })
        .with_devtools(cfg!(debug_assertions))
        .build(window)
        .map_err(|e| format!("Failed to create WebView2: {e}"))?;
    Ok(ActiveWebView {
        webview,
        _context: context,
    })
}

pub fn run_desktop_shell(
    event_loop: tao::event_loop::EventLoop<UserEvent>,
    proxy: EventLoopProxy<UserEvent>,
    port: u16,
    data_dir: &Path,
    store: Arc<AppStore>,
    start_in_tray: bool,
    on_sync_all: Box<dyn Fn()>,
) -> Result<(), String> {
    let win_icon =
        load_icon_rgba(64).and_then(|(rgba, w, h)| WindowIcon::from_rgba(rgba, w, h).ok());

    let mut builder = WindowBuilder::new()
        .with_title("JoelMail")
        .with_inner_size(tao::dpi::LogicalSize::new(1240.0, 780.0))
        .with_min_inner_size(tao::dpi::LogicalSize::new(940.0, 600.0))
        .with_window_icon(win_icon)
        .with_theme(Some(tao::window::Theme::Light))
        .with_visible(false);
    #[cfg(windows)]
    {
        use tao::platform::windows::WindowBuilderExtWindows;
        let taskbar_icon =
            load_icon_rgba(256).and_then(|(rgba, w, h)| WindowIcon::from_rgba(rgba, w, h).ok());
        builder = builder.with_taskbar_icon(taskbar_icon);
    }
    let window = builder
        .build(&event_loop)
        .map_err(|e| format!("Failed to create window: {e}"))?;

    let mut current_dark = store.get_settings().theme == "dark";
    apply_dark_titlebar(&window, current_dark);

    let wv_data_dir = data_dir.join("webview2");
    let app_url = format!("http://{DEFAULT_HOST}:{port}/");
    let mut tray_icon = win_tray::WinTray::create(proxy.clone()).ok();

    let mut active_ui = if start_in_tray && tray_icon.is_some() {
        log_app(data_dir, "Started in tray hibernation (0 WebView2 processes)");
        None
    } else {
        let ui = mount_webview(&window, &wv_data_dir, &app_url, current_dark, proxy.clone())?;
        log_app(data_dir, "WebView2 window ready");
        window.set_visible(true);
        window.set_focus();
        Some(ui)
    };

    let data_dir_buf = data_dir.to_path_buf();

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                if store.get_settings().close_to_tray && tray_icon.is_some() {
                    window.set_visible(false);
                    if let Some(ref ui) = active_ui {
                        suspend_webview(ui);
                        log_app(
                            &data_dir_buf,
                            "Window hidden to tray; WebView2 suspended (instant wake)",
                        );
                    }
                } else {
                    let _ = active_ui.take();
                    let _ = tray_icon.take();
                    *control_flow = ControlFlow::Exit;
                }
            }
            Event::UserEvent(UserEvent::ShowWindow) => {
                if let Some(ref ui) = active_ui {
                    resume_webview(ui);
                } else {
                    window.set_theme(Some(if current_dark {
                        tao::window::Theme::Dark
                    } else {
                        tao::window::Theme::Light
                    }));
                    apply_dark_titlebar(&window, current_dark);
                    match mount_webview(&window, &wv_data_dir, &app_url, current_dark, proxy.clone())
                    {
                        Ok(ui) => {
                            active_ui = Some(ui);
                            log_app(&data_dir_buf, "WebView2 mounted from tray");
                        }
                        Err(e) => {
                            log_app(&data_dir_buf, &format!("Mount WebView2 failed: {e}"));
                        }
                    }
                }
                window.set_minimized(false);
                window.set_visible(true);
                window.set_focus();
                bring_window_to_front(&window);
            }
            Event::UserEvent(UserEvent::SyncAll) => {
                on_sync_all();
            }
            Event::UserEvent(UserEvent::OpenDataDir) => {
                let _ = std::fs::create_dir_all(&data_dir_buf);
                open_folder_in_explorer(&data_dir_buf);
            }
            Event::UserEvent(UserEvent::SetTheme(is_dark)) => {
                current_dark = is_dark;
                window.set_theme(Some(if is_dark {
                    tao::window::Theme::Dark
                } else {
                    tao::window::Theme::Light
                }));
                apply_dark_titlebar(&window, is_dark);
                if let Some(ref ui) = active_ui {
                    let _ = ui.webview.set_background_color(if is_dark {
                        (13, 14, 17, 255)
                    } else {
                        (244, 244, 246, 255)
                    });
                }
            }
            Event::UserEvent(UserEvent::ExitApp) => {
                let _ = active_ui.take();
                let _ = tray_icon.take();
                *control_flow = ControlFlow::Exit;
            }
            _ => {}
        }
    });
}

#[cfg(test)]
mod tests {
    use super::load_icon_rgba;

    #[test]
    fn test_load_icon_rgba_sizes() {
        let (rgba64, w64, h64) = load_icon_rgba(64).expect("64px icon");
        assert_eq!((w64, h64, rgba64.len()), (64, 64, 64 * 64 * 4));
        let (rgba256, w256, h256) = load_icon_rgba(256).expect("256px taskbar icon");
        assert_eq!((w256, h256, rgba256.len()), (256, 256, 256 * 256 * 4));
    }
}
