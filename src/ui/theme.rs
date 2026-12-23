use gpui::{rgba, Hsla};

#[derive(Clone, Copy)]
#[allow(dead_code)]
pub struct ThemeInfo {
    pub id: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub is_dark: bool,
    pub preview_canvas: u32,
    pub preview_card: u32,
    pub preview_accent: u32,
}

pub const THEMES: &[ThemeInfo] = &[
    ThemeInfo {
        id: "cobalt",
        label: "Obsidian Cobalt",
        description: "Machined obsidian with electric cobalt",
        is_dark: true,
        preview_canvas: 0x080a10ff,
        preview_card: 0x10131cff,
        preview_accent: 0x3b82f6ff,
    },
    ThemeInfo {
        id: "titanium",
        label: "Graphite Amber",
        description: "Brushed dark steel with warm amber",
        is_dark: true,
        preview_canvas: 0x0c0d10ff,
        preview_card: 0x15171cff,
        preview_accent: 0xf59e0bff,
    },
    ThemeInfo {
        id: "nord",
        label: "Nord Frost",
        description: "Calm arctic slate with frost cyan",
        is_dark: true,
        preview_canvas: 0x242933ff,
        preview_card: 0x2e3440ff,
        preview_accent: 0x88c0d0ff,
    },
    ThemeInfo {
        id: "tokyo",
        label: "Tokyo Indigo",
        description: "Crisp night-coding indigo palette",
        is_dark: true,
        preview_canvas: 0x16161eff,
        preview_card: 0x1f2335ff,
        preview_accent: 0x7aa2f7ff,
    },
    ThemeInfo {
        id: "light",
        label: "Studio Light",
        description: "Clean bright cobalt workstation",
        is_dark: false,
        preview_canvas: 0xf5f7fbff,
        preview_card: 0xffffffff,
        preview_accent: 0x2563ebff,
    },
    ThemeInfo {
        id: "paper",
        label: "Alabaster Slate",
        description: "Minimal monochrome light workspace",
        is_dark: false,
        preview_canvas: 0xf4f3efff,
        preview_card: 0xffffffff,
        preview_accent: 0x334155ff,
    },
];

#[derive(Clone, Copy)]
pub struct Palette {
    pub is_dark: bool,
    pub canvas: Hsla,
    pub sidebar: Hsla,
    pub card: Hsla,
    pub elevated: Hsla,
    pub hover: Hsla,
    pub border: Hsla,
    pub border_strong: Hsla,
    pub text: Hsla,
    pub text_secondary: Hsla,
    pub muted: Hsla,
    pub accent: Hsla,
    pub accent_hover: Hsla,
    pub accent_soft: Hsla,
    pub accent_soft_hover: Hsla,
    pub accent_text: Hsla,
    pub success: Hsla,
    pub success_soft: Hsla,
    pub warning: Hsla,
    pub warning_soft: Hsla,
    pub danger: Hsla,
    pub danger_soft: Hsla,
    pub danger_soft_hover: Hsla,
    pub input_bg: Hsla,
    pub backdrop: Hsla,
}

pub fn palette(theme_id: &str) -> Palette {
    match theme_id {
        "titanium" => Palette {
            is_dark: true,
            canvas: rgba(0x0c0d10ff).into(),
            sidebar: rgba(0x111216ff).into(),
            card: rgba(0x15171cff).into(),
            elevated: rgba(0x1d2027ff).into(),
            hover: rgba(0x252932ff).into(),
            border: rgba(0x272a33ff).into(),
            border_strong: rgba(0x3a3f4dff).into(),
            text: rgba(0xf3f4f6ff).into(),
            text_secondary: rgba(0xd1d5dbff).into(),
            muted: rgba(0x8e95a5ff).into(),
            accent: rgba(0xf59e0bff).into(),
            accent_hover: rgba(0xd97706ff).into(),
            accent_soft: rgba(0xf59e0b24).into(),
            accent_soft_hover: rgba(0xf59e0b3c).into(),
            accent_text: rgba(0x111216ff).into(),
            success: rgba(0x10b981ff).into(),
            success_soft: rgba(0x10b98122).into(),
            warning: rgba(0xf59e0bff).into(),
            warning_soft: rgba(0xf59e0b22).into(),
            danger: rgba(0xef4444ff).into(),
            danger_soft: rgba(0xef444424).into(),
            danger_soft_hover: rgba(0xef444440).into(),
            input_bg: rgba(0x0f1014ff).into(),
            backdrop: rgba(0x000000aa).into(),
        },
        "nord" => Palette {
            is_dark: true,
            canvas: rgba(0x242933ff).into(),
            sidebar: rgba(0x292f3bff).into(),
            card: rgba(0x2e3440ff).into(),
            elevated: rgba(0x3b4252ff).into(),
            hover: rgba(0x434c5eff).into(),
            border: rgba(0x434c5eff).into(),
            border_strong: rgba(0x4c566aff).into(),
            text: rgba(0xeceff4ff).into(),
            text_secondary: rgba(0xd8dee9ff).into(),
            muted: rgba(0x9aa5b8ff).into(),
            accent: rgba(0x88c0d0ff).into(),
            accent_hover: rgba(0x81a1c1ff).into(),
            accent_soft: rgba(0x88c0d026).into(),
            accent_soft_hover: rgba(0x88c0d040).into(),
            accent_text: rgba(0x1e222aff).into(),
            success: rgba(0xa3be8cff).into(),
            success_soft: rgba(0xa3be8c26).into(),
            warning: rgba(0xebcb8bff).into(),
            warning_soft: rgba(0xebcb8b24).into(),
            danger: rgba(0xbf616aff).into(),
            danger_soft: rgba(0xbf616a2a).into(),
            danger_soft_hover: rgba(0xbf616a46).into(),
            input_bg: rgba(0x222731ff).into(),
            backdrop: rgba(0x0f1218b0).into(),
        },
        "tokyo" => Palette {
            is_dark: true,
            canvas: rgba(0x16161eff).into(),
            sidebar: rgba(0x1a1b26ff).into(),
            card: rgba(0x1f2335ff).into(),
            elevated: rgba(0x292e42ff).into(),
            hover: rgba(0x323850ff).into(),
            border: rgba(0x2f3549ff).into(),
            border_strong: rgba(0x414868ff).into(),
            text: rgba(0xc0caf5ff).into(),
            text_secondary: rgba(0xa9b1d6ff).into(),
            muted: rgba(0x7882a6ff).into(),
            accent: rgba(0x7aa2f7ff).into(),
            accent_hover: rgba(0x648feaff).into(),
            accent_soft: rgba(0x7aa2f726).into(),
            accent_soft_hover: rgba(0x7aa2f740).into(),
            accent_text: rgba(0x15161eff).into(),
            success: rgba(0x9ece6aff).into(),
            success_soft: rgba(0x9ece6a24).into(),
            warning: rgba(0xe0af68ff).into(),
            warning_soft: rgba(0xe0af6824).into(),
            danger: rgba(0xf7768eff).into(),
            danger_soft: rgba(0xf7768e26).into(),
            danger_soft_hover: rgba(0xf7768e42).into(),
            input_bg: rgba(0x161822ff).into(),
            backdrop: rgba(0x090a10b4).into(),
        },
        "light" => Palette {
            is_dark: false,
            canvas: rgba(0xf5f7fbff).into(),
            sidebar: rgba(0xffffffff).into(),
            card: rgba(0xffffffff).into(),
            elevated: rgba(0xf1f5f9ff).into(),
            hover: rgba(0xe2e8f0ff).into(),
            border: rgba(0xe2e8f0ff).into(),
            border_strong: rgba(0xcbd5e1ff).into(),
            text: rgba(0x0f172aff).into(),
            text_secondary: rgba(0x334155ff).into(),
            muted: rgba(0x64748bff).into(),
            accent: rgba(0x2563ebff).into(),
            accent_hover: rgba(0x1d4ed8ff).into(),
            accent_soft: rgba(0x2563eb1c).into(),
            accent_soft_hover: rgba(0x2563eb30).into(),
            accent_text: rgba(0xffffffff).into(),
            success: rgba(0x059669ff).into(),
            success_soft: rgba(0x10b9811c).into(),
            warning: rgba(0xd97706ff).into(),
            warning_soft: rgba(0xf59e0b1f).into(),
            danger: rgba(0xdc2626ff).into(),
            danger_soft: rgba(0xef44441c).into(),
            danger_soft_hover: rgba(0xef444432).into(),
            input_bg: rgba(0xf8fafcff).into(),
            backdrop: rgba(0x0f172a70).into(),
        },
        "paper" => Palette {
            is_dark: false,
            canvas: rgba(0xf4f3efff).into(),
            sidebar: rgba(0xfaf9f6ff).into(),
            card: rgba(0xffffffff).into(),
            elevated: rgba(0xeeece6ff).into(),
            hover: rgba(0xe4e1d8ff).into(),
            border: rgba(0xe2dfd7ff).into(),
            border_strong: rgba(0xc9c5baff).into(),
            text: rgba(0x1e293bff).into(),
            text_secondary: rgba(0x475569ff).into(),
            muted: rgba(0x64748bff).into(),
            accent: rgba(0x334155ff).into(),
            accent_hover: rgba(0x1e293bff).into(),
            accent_soft: rgba(0x3341551c).into(),
            accent_soft_hover: rgba(0x33415530).into(),
            accent_text: rgba(0xffffffff).into(),
            success: rgba(0x059669ff).into(),
            success_soft: rgba(0x10b9811c).into(),
            warning: rgba(0xd97706ff).into(),
            warning_soft: rgba(0xf59e0b1f).into(),
            danger: rgba(0xdc2626ff).into(),
            danger_soft: rgba(0xef44441c).into(),
            danger_soft_hover: rgba(0xef444432).into(),
            input_bg: rgba(0xfaf9f6ff).into(),
            backdrop: rgba(0x0f172a70).into(),
        },
        // Default: Obsidian Cobalt
        _ => Palette {
            is_dark: true,
            canvas: rgba(0x080a10ff).into(),
            sidebar: rgba(0x0b0e16ff).into(),
            card: rgba(0x10141fff).into(),
            elevated: rgba(0x171c2bff).into(),
            hover: rgba(0x1f263aff).into(),
            border: rgba(0x1e2538ff).into(),
            border_strong: rgba(0x303b57ff).into(),
            text: rgba(0xf1f5f9ff).into(),
            text_secondary: rgba(0xcbd5e1ff).into(),
            muted: rgba(0x8190abff).into(),
            accent: rgba(0x3b82f6ff).into(),
            accent_hover: rgba(0x2563ebff).into(),
            accent_soft: rgba(0x3b82f626).into(),
            accent_soft_hover: rgba(0x3b82f640).into(),
            accent_text: rgba(0xffffffff).into(),
            success: rgba(0x10b981ff).into(),
            success_soft: rgba(0x10b98122).into(),
            warning: rgba(0xf59e0bff).into(),
            warning_soft: rgba(0xf59e0b22).into(),
            danger: rgba(0xef4444ff).into(),
            danger_soft: rgba(0xef444424).into(),
            danger_soft_hover: rgba(0xef444440).into(),
            input_bg: rgba(0x0c0f18ff).into(),
            backdrop: rgba(0x04060cb8).into(),
        },
    }
}

#[derive(Clone, Copy)]
pub struct BadgeColors {
    pub bg: Hsla,
    pub fg: Hsla,
    pub border: Hsla,
    pub dot: Hsla,
}

pub fn site_avatar_colors(name: &str, is_dark: bool) -> BadgeColors {
    let mut hash: u32 = 0;
    for b in name.bytes() {
        hash = hash.wrapping_mul(31).wrapping_add(b as u32);
    }
    let palettes: &[(u32, u32, u32, u32)] = if is_dark {
        &[
            (0x3b82f628, 0x60a5faff, 0x3b82f658, 0x3b82f6ff),
            (0x6366f128, 0x818cf8ff, 0x6366f158, 0x6366f1ff),
            (0xf59e0b28, 0xfbbf24ff, 0xf59e0b58, 0xf59e0bff),
            (0xec489928, 0xf472b6ff, 0xec489958, 0xec4899ff),
            (0x0ea5e928, 0x38bdf8ff, 0x0ea5e958, 0x0ea5e9ff),
            (0xf9731628, 0xfb923cff, 0xf9731658, 0xf97316ff),
            (0xa855f728, 0xc084fcff, 0xa855f758, 0xa855f7ff),
            (0x10b98128, 0x34d399ff, 0x10b98158, 0x10b981ff),
        ]
    } else {
        &[
            (0x2563eb1e, 0x1d4ed8ff, 0x2563eb48, 0x2563ebff),
            (0x4f46e51e, 0x4338caff, 0x4f46e548, 0x4f46e5ff),
            (0xd977061e, 0xb45309ff, 0xd9770648, 0xd97706ff),
            (0xdb27771e, 0xbe185dff, 0xdb277748, 0xdb2777ff),
            (0x0284c71e, 0x0369a1ff, 0x0284c748, 0x0284c7ff),
            (0xea580c1e, 0xc2410cff, 0xea580c48, 0xea580cff),
            (0x9333ea1e, 0x7e22ceff, 0x9333ea48, 0x9333eaff),
            (0x0596691e, 0x047857ff, 0x05966948, 0x059669ff),
        ]
    };
    let (bg, fg, border, dot) = palettes[(hash as usize) % palettes.len()];
    BadgeColors {
        bg: rgba(bg).into(),
        fg: rgba(fg).into(),
        border: rgba(border).into(),
        dot: rgba(dot).into(),
    }
}

pub fn stack_badge_colors(framework: &str, is_dark: bool) -> BadgeColors {
    let key = framework.trim().to_ascii_lowercase();
    let pick = |d: (u32, u32, u32, u32), l: (u32, u32, u32, u32)| {
        let (bg, fg, border, dot) = if is_dark { d } else { l };
        BadgeColors {
            bg: rgba(bg).into(),
            fg: rgba(fg).into(),
            border: rgba(border).into(),
            dot: rgba(dot).into(),
        }
    };
    if key.contains("wordpress") {
        pick(
            (0x0ea5e926, 0x38bdf8ff, 0x0ea5e958, 0x0ea5e9ff),
            (0x0284c71c, 0x0369a1ff, 0x0284c744, 0x0284c7ff),
        )
    } else if key.contains("laravel") {
        pick(
            (0xf43f5e26, 0xfb7185ff, 0xf43f5e58, 0xf43f5eff),
            (0xe11d481c, 0xbe123cff, 0xe11d4844, 0xe11d48ff),
        )
    } else if key.contains("dle") {
        pick(
            (0x8b5cf628, 0xa78bfaff, 0x8b5cf65c, 0x8b5cf6ff),
            (0x7c3aed1c, 0x6d28d9ff, 0x7c3aed44, 0x7c3aedff),
        )
    } else if key.contains("symfony") {
        pick(
            (0x06b6d426, 0x22d3eeff, 0x06b6d458, 0x06b6d4ff),
            (0x0891b21c, 0x0e7490ff, 0x0891b244, 0x0891b2ff),
        )
    } else if key.contains("codeigniter") || key.contains("magento") {
        pick(
            (0xf9731626, 0xfb923cff, 0xf9731658, 0xf97316ff),
            (0xea580c1c, 0xc2410cff, 0xea580c44, 0xea580cff),
        )
    } else if key.contains("drupal") {
        pick(
            (0x3b82f626, 0x60a5faff, 0x3b82f658, 0x3b82f6ff),
            (0x2563eb1c, 0x1d4ed8ff, 0x2563eb44, 0x2563ebff),
        )
    } else if key.contains("joomla") {
        pick(
            (0xec489926, 0xf472b6ff, 0xec489958, 0xec4899ff),
            (0xdb27771c, 0xbe185dff, 0xdb277744, 0xdb2777ff),
        )
    } else if key.contains("node") || key.contains("next") || key.contains("nuxt") {
        pick(
            (0x10b98126, 0x34d399ff, 0x10b98158, 0x10b981ff),
            (0x0596691c, 0x047857ff, 0x05966944, 0x059669ff),
        )
    } else if key.contains("vite") || key.contains("react") || key.contains("vue") {
        pick(
            (0xa855f726, 0xc084fcff, 0xa855f758, 0xa855f7ff),
            (0x9333ea1c, 0x7e22ceff, 0x9333ea44, 0x9333eaff),
        )
    } else if key.contains("php") {
        pick(
            (0x6366f126, 0x818cf8ff, 0x6366f158, 0x6366f1ff),
            (0x4f46e51c, 0x4338caff, 0x4f46e544, 0x4f46e5ff),
        )
    } else if key.contains("static") || key.contains("html") {
        pick(
            (0xf59e0b26, 0xfbbf24ff, 0xf59e0b58, 0xf59e0bff),
            (0xd977061c, 0xb45309ff, 0xd9770644, 0xd97706ff),
        )
    } else {
        site_avatar_colors(&key, is_dark)
    }
}

pub fn rgb_hex_to_colorref(rgb: u32) -> u32 {
    let r = (rgb >> 16) & 0xff;
    let g = (rgb >> 8) & 0xff;
    let b = rgb & 0xff;
    (b << 16) | (g << 8) | r
}

#[cfg(windows)]
fn find_own_main_hwnd() -> *mut std::ffi::c_void {
    use std::ffi::c_void;

    struct Search {
        pid: u32,
        found: *mut c_void,
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn GetCurrentProcessId() -> u32;
    }
    #[link(name = "user32")]
    extern "system" {
        fn EnumWindows(cb: extern "system" fn(*mut c_void, isize) -> i32, lparam: isize) -> i32;
        fn GetWindowThreadProcessId(hwnd: *mut c_void, lpdw_pid: *mut u32) -> u32;
        fn GetWindowTextW(hwnd: *mut c_void, buf: *mut u16, max: i32) -> i32;
    }

    extern "system" fn enum_cb(hwnd: *mut c_void, lparam: isize) -> i32 {
        unsafe {
            let state = &mut *(lparam as *mut Search);
            let mut pid: u32 = 0;
            GetWindowThreadProcessId(hwnd, &mut pid);
            if pid == state.pid {
                let mut buf = [0u16; 64];
                let len = GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
                if len > 0 && String::from_utf16_lossy(&buf[..len as usize]) == "NeoLocalServer" {
                    state.found = hwnd;
                    return 0;
                }
            }
            1
        }
    }

    unsafe {
        let mut state = Search {
            pid: GetCurrentProcessId(),
            found: std::ptr::null_mut(),
        };
        EnumWindows(enum_cb, &mut state as *mut Search as isize);
        state.found
    }
}

/// Hides the main NeoLocalServer window completely from the Taskbar & Alt+Tab (remains live in System Tray).
#[cfg(windows)]
pub fn hide_main_window_to_tray() -> bool {
    use std::ffi::c_void;
    const SW_HIDE: i32 = 0;
    #[link(name = "user32")]
    extern "system" {
        fn ShowWindow(hwnd: *mut c_void, cmd_show: i32) -> i32;
    }
    let hwnd = find_own_main_hwnd();
    if hwnd.is_null() {
        return false;
    }
    unsafe {
        ShowWindow(hwnd, SW_HIDE);
    }
    true
}

/// If the user clicked the native Minimize (_) button, hides the window from the Taskbar so it lives only in System Tray.
#[cfg(windows)]
pub fn hide_if_minimized_to_tray() -> bool {
    use std::ffi::c_void;
    const SW_HIDE: i32 = 0;
    #[link(name = "user32")]
    extern "system" {
        fn IsWindowVisible(hwnd: *mut c_void) -> i32;
        fn IsIconic(hwnd: *mut c_void) -> i32;
        fn ShowWindow(hwnd: *mut c_void, cmd_show: i32) -> i32;
    }
    let hwnd = find_own_main_hwnd();
    if hwnd.is_null() {
        return false;
    }
    unsafe {
        if IsWindowVisible(hwnd) != 0 && IsIconic(hwnd) != 0 {
            ShowWindow(hwnd, SW_HIDE);
            return true;
        }
    }
    false
}

/// Restores the main window from the System Tray back to the screen and Taskbar without unmaximizing it.
#[cfg(windows)]
pub fn show_main_window_from_tray() -> bool {
    use std::ffi::c_void;
    const SW_SHOW: i32 = 5;
    const SW_RESTORE: i32 = 9;
    #[link(name = "user32")]
    extern "system" {
        fn IsIconic(hwnd: *mut c_void) -> i32;
        fn ShowWindow(hwnd: *mut c_void, cmd_show: i32) -> i32;
        fn SetForegroundWindow(hwnd: *mut c_void) -> i32;
    }
    let hwnd = find_own_main_hwnd();
    if hwnd.is_null() {
        return false;
    }
    unsafe {
        let cmd = if IsIconic(hwnd) != 0 { SW_RESTORE } else { SW_SHOW };
        ShowWindow(hwnd, cmd);
        SetForegroundWindow(hwnd);
    }
    true
}

/// Applies the active NeoLocalServer theme's sidebar & text colors to the native Windows titlebar
/// via dynamic `dwmapi.dll!DwmSetWindowAttribute` (zero extra link dependency on MinGW).
#[cfg(windows)]
pub fn apply_windows_titlebar_theme(theme_id: &str) {
    use std::ffi::c_void;

    const DWMWA_USE_IMMERSIVE_DARK_MODE: u32 = 20;
    const DWMWA_CAPTION_COLOR: u32 = 35;
    const DWMWA_TEXT_COLOR: u32 = 36;

    #[link(name = "kernel32")]
    extern "system" {
        fn LoadLibraryW(name: *const u16) -> *mut c_void;
        fn GetProcAddress(module: *mut c_void, proc_name: *const u8) -> *mut c_void;
    }

    type DwmSetAttrFn = unsafe extern "system" fn(*mut c_void, u32, *const c_void, u32) -> i32;

    let (is_dark, caption_rgb, text_rgb) = match theme_id {
        "obsidian" => (true, 0x100f0d_u32, 0xf3f2ef_u32),
        "nord" => (true, 0x242933_u32, 0xeceff4_u32),
        "tokyo" => (true, 0x16161e_u32, 0xd8def4_u32),
        "paper" => (false, 0xffffff_u32, 0x0f172a_u32),
        "slate" => (false, 0xf8fafc_u32, 0x0f172a_u32),
        _ => (true, 0x0b0e16_u32, 0xf1f5f9_u32), // midnight (default)
    };

    let dll_name: Vec<u16> = "dwmapi.dll".encode_utf16().chain(std::iter::once(0)).collect();
    unsafe {
        let hwnd = find_own_main_hwnd();
        if hwnd.is_null() {
            return;
        }
        let dwm = LoadLibraryW(dll_name.as_ptr());
        if dwm.is_null() {
            return;
        }
        let sym = GetProcAddress(dwm, b"DwmSetWindowAttribute\0".as_ptr());
        if sym.is_null() {
            return;
        }
        let set_attr: DwmSetAttrFn = std::mem::transmute(sym);
        let dark_val: i32 = if is_dark { 1 } else { 0 };
        let cap_col = rgb_hex_to_colorref(caption_rgb);
        let txt_col = rgb_hex_to_colorref(text_rgb);
        let _ = set_attr(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            &dark_val as *const _ as *const c_void,
            std::mem::size_of::<i32>() as u32,
        );
        let _ = set_attr(
            hwnd,
            DWMWA_CAPTION_COLOR,
            &cap_col as *const _ as *const c_void,
            std::mem::size_of::<u32>() as u32,
        );
        let _ = set_attr(
            hwnd,
            DWMWA_TEXT_COLOR,
            &txt_col as *const _ as *const c_void,
            std::mem::size_of::<u32>() as u32,
        );
    }
}

#[cfg(not(windows))]
pub fn apply_windows_titlebar_theme(_theme_id: &str) {}
#[cfg(not(windows))]
pub fn hide_main_window_to_tray() -> bool {
    false
}
#[cfg(not(windows))]
pub fn hide_if_minimized_to_tray() -> bool {
    false
}
#[cfg(not(windows))]
pub fn show_main_window_from_tray() -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_rgb_hex_to_win32_colorref() {
        assert_eq!(rgb_hex_to_colorref(0x0b0e16), 0x00160e0b);
        assert_eq!(rgb_hex_to_colorref(0xffffff), 0x00ffffff);
        assert_eq!(rgb_hex_to_colorref(0x0d1220), 0x0020120d);
    }

    #[test]
    fn all_6_studio_themes_and_stack_badges_resolve() {
        assert_eq!(THEMES.len(), 6);
        for t in THEMES {
            let p = palette(t.id);
            assert_eq!(p.is_dark, t.is_dark);
        }
        for fw in ["WordPress", "Laravel", "DLE", "Symfony", "Node / JS", "PHP", "Static"] {
            let b = stack_badge_colors(fw, true);
            assert!(b.fg.a > 0.9);
        }
    }
}
