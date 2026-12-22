use crate::config::Profile;
use crate::discovery::RuntimeEntry;
use crate::services::ServiceStatus;
use crate::sites::SiteInfo;
use tray_icon::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
pub enum TrayHealth {
    AllRunning,
    Partial,
    Stopped,
    Error,
}

impl TrayHealth {
    /// Green when the 3 core pillars are active: Web Server (Apache or Nginx) + Database (MySQL/MariaDB/PostgreSQL/MongoDB) + PHP.
    pub fn from_stack(services: &[ServiceStatus], has_php: bool) -> Self {
        let web_running = services
            .iter()
            .any(|s| matches!(s.id.as_str(), "apache" | "nginx") && s.running);
        let db_running = services
            .iter()
            .any(|s| matches!(s.id.as_str(), "mysql" | "postgresql" | "mongodb") && s.running);
        let any_running = services.iter().any(|s| s.running);

        if web_running && db_running && has_php {
            Self::AllRunning
        } else if any_running {
            Self::Partial
        } else {
            Self::Stopped
        }
    }

    pub fn badge_rgb(self) -> [u8; 3] {
        match self {
            Self::AllRunning => [16, 185, 129], // Emerald: healthy & running
            Self::Partial => [245, 158, 11],    // Amber: partially running
            Self::Stopped => [100, 116, 139],   // Cool slate: stopped
            Self::Error => [239, 68, 68],       // Crimson: error
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::AllRunning => "All Services Running",
            Self::Partial => "Partially Running",
            Self::Stopped => "Stopped",
            Self::Error => "Service Error",
        }
    }
}

fn clamp01(v: f32) -> f32 {
    v.clamp(0.0, 1.0)
}

fn sd_rounded_box(px: f32, py: f32, cx: f32, cy: f32, hw: f32, hh: f32, r: f32) -> f32 {
    let dx = (px - cx).abs() - hw + r;
    let dy = (py - cy).abs() - hh + r;
    (dx.max(0.0).hypot(dy.max(0.0))) + dx.max(dy).min(0.0) - r
}

fn sd_segment(px: f32, py: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    let dx = x2 - x1;
    let dy = y2 - y1;
    let t = clamp01(((px - x1) * dx + (py - y1) * dy) / (dx * dx + dy * dy));
    (px - (x1 + t * dx)).hypot(py - (y1 + t * dy))
}

fn blend(bg: [f32; 3], fg: [f32; 3], a: f32) -> [f32; 3] {
    let k = clamp01(a);
    [
        bg[0] * (1.0 - k) + fg[0] * k,
        bg[1] * (1.0 - k) + fg[1] * k,
        bg[2] * (1.0 - k) + fg[2] * k,
    ]
}

/// Renders raw 32x32 RGBA bytes for the machined Server Prism icon + live status beacon.
pub fn render_tray_rgba(health: TrayHealth) -> (Vec<u8>, u32, u32) {
    let size: u32 = 32;
    let ss: u32 = 2;
    let badge = health.badge_rgb();
    let badge_f = [badge[0] as f32, badge[1] as f32, badge[2] as f32];
    let mut rgba = vec![0u8; (size * size * 4) as usize];

    for y in 0..size {
        for x in 0..size {
            let mut r = 0.0f32;
            let mut g = 0.0f32;
            let mut b = 0.0f32;
            let mut a = 0.0f32;

            for sy in 0..ss {
                for sx in 0..ss {
                    let u = (x as f32 + (sx as f32 + 0.5) / ss as f32) / size as f32;
                    let v = (y as f32 + (sy as f32 + 0.5) / ss as f32) / size as f32;

                    let d_dot = (u - 0.77).hypot(v - 0.77);
                    if d_dot < 0.23 {
                        let c = if d_dot < 0.165 {
                            badge_f
                        } else {
                            [10.0, 13.0, 22.0]
                        };
                        r += c[0];
                        g += c[1];
                        b += c[2];
                        a += 1.0;
                        continue;
                    }

                    let d_outer = sd_rounded_box(u, v, 0.5, 0.5, 0.45, 0.45, 0.21);
                    if d_outer > 0.0 {
                        continue;
                    }
                    let mut col = [14.0 + v * 8.0, 18.0 + v * 10.0, 30.0 + v * 14.0];
                    if d_outer > -0.03 {
                        col = blend(col, [148.0, 163.0, 184.0], 0.45);
                    }
                    let d_bus = sd_segment(u, v, 0.34, 0.31, 0.66, 0.69);
                    if d_bus < 0.072 {
                        col = blend(col, [59.0, 130.0, 246.0], 1.0);
                    }
                    if sd_rounded_box(u, v, 0.295, 0.50, 0.095, 0.275, 0.045) < 0.0
                        || sd_rounded_box(u, v, 0.705, 0.50, 0.095, 0.275, 0.045) < 0.0
                    {
                        col = [226.0 - v * 48.0, 232.0 - v * 44.0, 240.0 - v * 36.0];
                    }
                    r += col[0];
                    g += col[1];
                    b += col[2];
                    a += 1.0;
                }
            }

            let n = (ss * ss) as f32;
            let idx = ((y * size + x) * 4) as usize;
            if a > 0.01 {
                rgba[idx] = (r / a).clamp(0.0, 255.0) as u8;
                rgba[idx + 1] = (g / a).clamp(0.0, 255.0) as u8;
                rgba[idx + 2] = (b / a).clamp(0.0, 255.0) as u8;
                rgba[idx + 3] = ((a / n) * 255.0).clamp(0.0, 255.0) as u8;
            }
        }
    }

    (rgba, size, size)
}

pub fn render_tray_icon(health: TrayHealth) -> Result<Icon, String> {
    let (rgba, w, h) = render_tray_rgba(health);
    Icon::from_rgba(rgba, w, h).map_err(|e| format!("Tray icon error: {e}"))
}

pub fn compact_tray_header(health: TrayHealth, running: usize, php_short: &str) -> String {
    let base = match health {
        TrayHealth::AllRunning => format!("● Running ({running})"),
        TrayHealth::Partial => format!("◐ Partial ({running})"),
        TrayHealth::Stopped => "○ Stopped".to_string(),
        TrayHealth::Error => "● Error".to_string(),
    };
    if php_short.is_empty() {
        base
    } else {
        format!("{base} • {php_short}")
    }
}

fn short_php_label(profile: &Profile) -> String {
    profile
        .active_versions
        .php
        .as_deref()
        .map(|raw| {
            let ver = raw
                .strip_prefix("php-")
                .unwrap_or(raw)
                .split('-')
                .next()
                .unwrap_or(raw);
            let mut parts = ver.split('.');
            match (parts.next(), parts.next()) {
                (Some(ma), Some(mi)) => format!("PHP {ma}.{mi}"),
                _ => format!("PHP {ver}"),
            }
        })
        .unwrap_or_default()
}

pub fn build_tray_menu(
    profile: &Profile,
    services: &[ServiceStatus],
    sites: &[SiteInfo],
    php_versions: &[RuntimeEntry],
) -> Result<Menu, String> {
    let running_count = services.iter().filter(|s| s.running).count();
    let health = TrayHealth::from_stack(services, profile.active_versions.php.is_some());
    let php_short = short_php_label(profile);

    let menu = Menu::new();
    let header = MenuItem::with_id(
        "status_hdr",
        compact_tray_header(health, running_count, &php_short),
        false,
        None,
    );
    let open_item = MenuItem::with_id("open", "Dashboard", true, None);
    let start_all = MenuItem::with_id("start_all", "Start All", true, None);
    let stop_all = MenuItem::with_id("stop_all", "Stop All", true, None);
    let reload_web = MenuItem::with_id("reload_web", "Reload Web", true, None);

    let localhost_item = MenuItem::with_id("tool::localhost", "Open localhost", true, None);
    let pma_item = MenuItem::with_id("tool::phpmyadmin", "phpMyAdmin", true, None);
    let term_item = MenuItem::with_id("tool::terminal", "Terminal", true, None);
    let www_item = MenuItem::with_id("tool::www", "WWW Folder", true, None);

    // Compact Sites submenu (up to 20 projects, domain only to stay narrow)
    let sites_menu = Submenu::new(format!("Sites ({})", sites.len()), true);
    for site in sites.iter().take(20) {
        let url = if site.ssl_enabled {
            &site.url_https
        } else {
            &site.url_http
        };
        let item = MenuItem::with_id(format!("site::{url}"), site.domain.clone(), true, None);
        let _ = sites_menu.append(&item);
    }
    if !sites.is_empty() {
        let _ = sites_menu.append(&PredefinedMenuItem::separator());
    }
    let _ = sites_menu.append(&MenuItem::with_id("tool::sync", "Sync Hosts & SSL", true, None));

    // Services submenu with native Windows checkmarks
    let services_menu = Submenu::new("Services", true);
    for svc in services {
        if !svc.installed && !svc.running {
            continue;
        }
        let label = format!("{} (:{})", svc.name, svc.port);
        let item = CheckMenuItem::with_id(format!("svc::{}", svc.id), label, true, svc.running, None);
        let _ = services_menu.append(&item);
    }

    // 1-click PHP Version Switcher submenu
    let php_menu = if !php_versions.is_empty() {
        let sm = Submenu::new("PHP Version", true);
        for rt in php_versions {
            let mode = match rt.thread_safe {
                Some(true) => " (TS)",
                Some(false) => " (NTS)",
                None => "",
            };
            let item = CheckMenuItem::with_id(
                format!("php::{}", rt.folder_name),
                format!("{}{mode}", rt.version),
                true,
                rt.is_active,
                None,
            );
            let _ = sm.append(&item);
        }
        Some(sm)
    } else {
        None
    };

    // Compact Tools submenu
    let tools_menu = Submenu::new("Tools", true);
    let _ = tools_menu.append(&MenuItem::with_id("tool::mailpit", "Mailpit (:8025)", true, None));
    let _ = tools_menu.append(&MenuItem::with_id("tool::hosts", "Edit Hosts", true, None));
    let _ = tools_menu.append(&MenuItem::with_id("tool::root", "Root Folder", true, None));
    let _ = tools_menu.append(&MenuItem::with_id("tool::sync", "Sync Hosts & SSL", true, None));

    let check_updates = MenuItem::with_id("check_updates", "Updates…", true, None);
    let quit_item = MenuItem::with_id("quit", "Quit", true, None);

    menu.append_items(&[
        &header,
        &PredefinedMenuItem::separator(),
        &open_item,
        &start_all,
        &stop_all,
        &reload_web,
        &PredefinedMenuItem::separator(),
        &localhost_item,
        &pma_item,
        &term_item,
        &www_item,
        &PredefinedMenuItem::separator(),
        &sites_menu,
        &services_menu,
    ])
    .map_err(|e| format!("Failed building tray menu: {e}"))?;
    if let Some(ref pm) = php_menu {
        let _ = menu.append(pm);
    }
    menu.append_items(&[
        &tools_menu,
        &PredefinedMenuItem::separator(),
        &check_updates,
        &quit_item,
    ])
    .map_err(|e| format!("Failed building tray menu: {e}"))?;

    Ok(menu)
}

pub struct TrayController {
    icon: TrayIcon,
    last_health: TrayHealth,
    last_running_ids: Vec<String>,
    last_site_count: usize,
    last_profile_id: String,
    last_php_version: Option<String>,
}

impl TrayController {
    pub fn create(
        profile: &Profile,
        services: &[ServiceStatus],
        sites: &[SiteInfo],
        php_versions: &[RuntimeEntry],
    ) -> Result<Self, String> {
        let health = TrayHealth::from_stack(services, profile.active_versions.php.is_some());
        let running_ids: Vec<String> = services
            .iter()
            .filter(|s| s.running)
            .map(|s| s.id.clone())
            .collect();
        let running = running_ids.len();
        let icon_img = render_tray_icon(health)?;
        let menu = build_tray_menu(profile, services, sites, php_versions)?;
        let tray = TrayIconBuilder::new()
            .with_icon(icon_img)
            .with_menu(Box::new(menu))
            .with_tooltip(format!(
                "NeoLocalServer v{} — {} ({running} running)",
                env!("CARGO_PKG_VERSION"),
                health.label()
            ))
            .with_menu_on_left_click(false)
            .build()
            .map_err(|e| format!("Tray build failed: {e}"))?;

        Ok(Self {
            icon: tray,
            last_health: health,
            last_running_ids: running_ids,
            last_site_count: sites.len(),
            last_profile_id: profile.id.clone(),
            last_php_version: profile.active_versions.php.clone(),
        })
    }

    pub fn refresh_if_changed(
        &mut self,
        profile: &Profile,
        services: &[ServiceStatus],
        sites: &[SiteInfo],
        php_versions: &[RuntimeEntry],
        force: bool,
    ) {
        let health = TrayHealth::from_stack(services, profile.active_versions.php.is_some());
        let running_ids: Vec<String> = services
            .iter()
            .filter(|s| s.running)
            .map(|s| s.id.clone())
            .collect();
        let running = running_ids.len();
        if !force
            && health == self.last_health
            && running_ids == self.last_running_ids
            && sites.len() == self.last_site_count
            && profile.id == self.last_profile_id
            && profile.active_versions.php == self.last_php_version
        {
            return;
        }
        self.last_health = health;
        self.last_running_ids = running_ids;
        self.last_site_count = sites.len();
        self.last_profile_id = profile.id.clone();
        self.last_php_version = profile.active_versions.php.clone();

        if let Ok(img) = render_tray_icon(health) {
            let _ = self.icon.set_icon(Some(img));
        }
        let _ = self.icon.set_tooltip(Some(format!(
            "NeoLocalServer v{} — {} ({running} running)",
            env!("CARGO_PKG_VERSION"),
            health.label()
        )));
        if let Ok(menu) = build_tray_menu(profile, services, sites, php_versions) {
            self.icon.set_menu(Some(Box::new(menu)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_valid_32x32_rgba_tray_icons() {
        for h in [
            TrayHealth::AllRunning,
            TrayHealth::Partial,
            TrayHealth::Stopped,
            TrayHealth::Error,
        ] {
            let (rgba, w, h_px) = render_tray_rgba(h);
            assert_eq!(w, 32);
            assert_eq!(h_px, 32);
            assert_eq!(rgba.len(), 32 * 32 * 4);
        }
    }

    #[test]
    fn tray_health_turns_green_when_web_db_and_php_are_active() {
        let mk = |id: &str, running: bool| ServiceStatus {
            id: id.into(),
            name: id.into(),
            enabled: true,
            installed: true,
            running,
            external: false,
            pid: None,
            uptime_secs: 0,
            port: 0,
            ssl_port: None,
            ssl_enabled: false,
            ui_port: None,
            active_version: None,
            engine: None,
            executable: None,
            php_mode: None,
        };
        assert_eq!(
            TrayHealth::from_stack(&[mk("apache", true), mk("mysql", true), mk("mailpit", false)], true),
            TrayHealth::AllRunning
        );
        assert_eq!(
            TrayHealth::from_stack(&[mk("nginx", true), mk("mysql", true)], true),
            TrayHealth::AllRunning
        );
        assert_eq!(
            TrayHealth::from_stack(&[mk("apache", true), mk("mysql", false)], true),
            TrayHealth::Partial
        );
        assert_eq!(
            TrayHealth::from_stack(&[mk("apache", true), mk("mysql", true)], false),
            TrayHealth::Partial
        );
        assert_eq!(
            TrayHealth::from_stack(&[mk("apache", false), mk("mysql", false)], true),
            TrayHealth::Stopped
        );
    }

    #[test]
    fn compact_tray_header_stays_narrow() {
        for h in [
            TrayHealth::AllRunning,
            TrayHealth::Partial,
            TrayHealth::Stopped,
            TrayHealth::Error,
        ] {
            let hdr = compact_tray_header(h, 3, "PHP 8.4");
            assert!(hdr.chars().count() <= 30, "header too wide: {hdr}");
        }
    }
}
