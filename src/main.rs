#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod core;
mod ui;

pub use crate::core::{
    bugs, config, database, debug, discovery, hosts, mcp, migration, monitor, runtime_installer,
    services, sites, ssl, tray, tunnel, updater, util,
};

use crate::core::CoreState;
use crate::ui::app::NeoApp;
use crate::ui::assets::{register_fonts, NeoAssets};
use gpui::{
    px, size, App, AppContext, Application, Bounds, TitlebarOptions, WindowBounds, WindowOptions,
};

#[cfg(windows)]
mod single_instance {
    use std::ffi::c_void;

    const ERROR_ALREADY_EXISTS: u32 = 183;
    const SW_SHOW: i32 = 5;
    const SW_RESTORE: i32 = 9;

    #[link(name = "kernel32")]
    extern "system" {
        fn CreateMutexW(attrs: *const c_void, initial_owner: i32, name: *const u16) -> *mut c_void;
        fn GetLastError() -> u32;
        fn CloseHandle(handle: *mut c_void) -> i32;
    }

    #[link(name = "user32")]
    extern "system" {
        fn FindWindowW(class_name: *const u16, window_name: *const u16) -> *mut c_void;
        fn IsIconic(hwnd: *mut c_void) -> i32;
        fn ShowWindow(hwnd: *mut c_void, cmd_show: i32) -> i32;
        fn SetForegroundWindow(hwnd: *mut c_void) -> i32;
    }

    pub struct Guard(*mut c_void);

    impl Drop for Guard {
        fn drop(&mut self) {
            if !self.0.is_null() {
                unsafe {
                    CloseHandle(self.0);
                }
            }
        }
    }

    fn to_wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    /// Acquires a per-user named mutex. If NeoLocalServer is already running, focuses its existing window and returns None.
    pub fn acquire_or_focus_existing() -> Option<Guard> {
        let mutex_name = to_wide("Local\\NeoLocalServer_SingleInstance_v2");
        unsafe {
            let handle = CreateMutexW(std::ptr::null(), 1, mutex_name.as_ptr());
            if handle.is_null() {
                return Some(Guard(std::ptr::null_mut()));
            }
            if GetLastError() == ERROR_ALREADY_EXISTS {
                let class_name = to_wide("Zed::Window");
                let title = to_wide("NeoLocalServer");
                let mut hwnd = FindWindowW(class_name.as_ptr(), title.as_ptr());
                if hwnd.is_null() {
                    hwnd = FindWindowW(std::ptr::null(), title.as_ptr());
                }
                if !hwnd.is_null() {
                    let cmd = if IsIconic(hwnd) != 0 { SW_RESTORE } else { SW_SHOW };
                    ShowWindow(hwnd, cmd);
                    SetForegroundWindow(hwnd);
                }
                CloseHandle(handle);
                return None;
            }
            Some(Guard(handle))
        }
    }
}

fn main() {
    // Embedded MCP stdio server mode for AI agents (`neo-local-server.exe --mcp`).
    // Runs headless before single-instance locking or GPUI window initialization.
    if std::env::args().any(|a| a == "--mcp") {
        core::mcp::run_mcp_stdio_server();
        return;
    }

    #[cfg(windows)]
    let _instance_guard = match single_instance::acquire_or_focus_existing() {
        Some(g) => g,
        None => return,
    };

    let core = CoreState::init_fast();
    core.spawn_background_watcher();

    Application::new()
        .with_assets(NeoAssets)
        .run(move |cx: &mut App| {
            register_fonts(cx);

            let bounds = Bounds::centered(None, size(px(1260.), px(800.)), cx);
            let core_win = core.clone();
            let _ = cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    window_min_size: Some(size(px(860.), px(580.))),
                    titlebar: Some(TitlebarOptions {
                        title: Some("NeoLocalServer".into()),
                        appears_transparent: false,
                        traffic_light_position: None,
                    }),
                    focus: true,
                    show: true,
                    ..Default::default()
                },
                move |window, cx| cx.new(|cx| NeoApp::new(core_win, window, cx)),
            );
            cx.activate(true);
        });
}
