use gpui::{AssetSource, Result, SharedString};
use std::borrow::Cow;

pub const INTER_TTF: &[u8] = include_bytes!("../../assets/fonts/Inter.ttf");
pub const JETBRAINS_MONO_TTF: &[u8] = include_bytes!("../../assets/fonts/JetBrainsMono.ttf");

const BRANDS: &[(&str, &[u8])] = &[
    ("brands/apache.svg", include_bytes!("../../assets/brands/apache.svg")),
    ("brands/nginx.svg", include_bytes!("../../assets/brands/nginx.svg")),
    ("brands/php.svg", include_bytes!("../../assets/brands/php.svg")),
    ("brands/mariadb.svg", include_bytes!("../../assets/brands/mariadb.svg")),
    ("brands/mysql.svg", include_bytes!("../../assets/brands/mysql.svg")),
    ("brands/postgresql.svg", include_bytes!("../../assets/brands/postgresql.svg")),
    ("brands/mongodb.svg", include_bytes!("../../assets/brands/mongodb.svg")),
    ("brands/redis.svg", include_bytes!("../../assets/brands/redis.svg")),
    ("brands/memcached.svg", include_bytes!("../../assets/brands/memcached.svg")),
    ("brands/mailpit.svg", include_bytes!("../../assets/brands/mailpit.svg")),
    ("brands/phpmyadmin.svg", include_bytes!("../../assets/brands/phpmyadmin.svg")),
    ("brands/nodejs.svg", include_bytes!("../../assets/brands/nodejs.svg")),
    ("brands/python.svg", include_bytes!("../../assets/brands/python.svg")),
    ("brands/cloudflare.svg", include_bytes!("../../assets/brands/cloudflare.svg")),
    ("brands/neolocalserver.svg", include_bytes!("../../assets/brands/neolocalserver.svg")),
];

const LUCIDE: &[(&str, &[u8])] = &[
    ("icons/layout-dashboard.svg", include_bytes!("../../assets/lucide/layout-dashboard.svg")),
    ("icons/globe.svg", include_bytes!("../../assets/lucide/globe.svg")),
    ("icons/layers.svg", include_bytes!("../../assets/lucide/layers.svg")),
    ("icons/database.svg", include_bytes!("../../assets/lucide/database.svg")),
    ("icons/activity.svg", include_bytes!("../../assets/lucide/activity.svg")),
    ("icons/bug.svg", include_bytes!("../../assets/lucide/bug.svg")),
    ("icons/arrow-left-right.svg", include_bytes!("../../assets/lucide/arrow-left-right.svg")),
    ("icons/settings.svg", include_bytes!("../../assets/lucide/settings.svg")),
    ("icons/play.svg", include_bytes!("../../assets/lucide/play.svg")),
    ("icons/square.svg", include_bytes!("../../assets/lucide/square.svg")),
    ("icons/refresh-cw.svg", include_bytes!("../../assets/lucide/refresh-cw.svg")),
    ("icons/terminal.svg", include_bytes!("../../assets/lucide/terminal.svg")),
    ("icons/folder.svg", include_bytes!("../../assets/lucide/folder.svg")),
    ("icons/folder-open.svg", include_bytes!("../../assets/lucide/folder-open.svg")),
    ("icons/file-code.svg", include_bytes!("../../assets/lucide/file-code.svg")),
    ("icons/file-text.svg", include_bytes!("../../assets/lucide/file-text.svg")),
    ("icons/shield-check.svg", include_bytes!("../../assets/lucide/shield-check.svg")),
    ("icons/shield-alert.svg", include_bytes!("../../assets/lucide/shield-alert.svg")),
    ("icons/external-link.svg", include_bytes!("../../assets/lucide/external-link.svg")),
    ("icons/copy.svg", include_bytes!("../../assets/lucide/copy.svg")),
    ("icons/check.svg", include_bytes!("../../assets/lucide/check.svg")),
    ("icons/x.svg", include_bytes!("../../assets/lucide/x.svg")),
    ("icons/plus.svg", include_bytes!("../../assets/lucide/plus.svg")),
    ("icons/minus.svg", include_bytes!("../../assets/lucide/minus.svg")),
    ("icons/trash-2.svg", include_bytes!("../../assets/lucide/trash-2.svg")),
    ("icons/qr-code.svg", include_bytes!("../../assets/lucide/qr-code.svg")),
    ("icons/radio.svg", include_bytes!("../../assets/lucide/radio.svg")),
    ("icons/search.svg", include_bytes!("../../assets/lucide/search.svg")),
    ("icons/layout-grid.svg", include_bytes!("../../assets/lucide/layout-grid.svg")),
    ("icons/list.svg", include_bytes!("../../assets/lucide/list.svg")),
    ("icons/download.svg", include_bytes!("../../assets/lucide/download.svg")),
    ("icons/upload.svg", include_bytes!("../../assets/lucide/upload.svg")),
    ("icons/chevron-down.svg", include_bytes!("../../assets/lucide/chevron-down.svg")),
    ("icons/chevron-up.svg", include_bytes!("../../assets/lucide/chevron-up.svg")),
    ("icons/sliders-horizontal.svg", include_bytes!("../../assets/lucide/sliders-horizontal.svg")),
    ("icons/sparkles.svg", include_bytes!("../../assets/lucide/sparkles.svg")),
    ("icons/server.svg", include_bytes!("../../assets/lucide/server.svg")),
    ("icons/wifi.svg", include_bytes!("../../assets/lucide/wifi.svg")),
    ("icons/info.svg", include_bytes!("../../assets/lucide/info.svg")),
    ("icons/wrench.svg", include_bytes!("../../assets/lucide/wrench.svg")),
    ("icons/save.svg", include_bytes!("../../assets/lucide/save.svg")),
    ("icons/rotate-ccw.svg", include_bytes!("../../assets/lucide/rotate-ccw.svg")),
    ("icons/triangle-alert.svg", include_bytes!("../../assets/lucide/triangle-alert.svg")),
    ("icons/hard-drive.svg", include_bytes!("../../assets/lucide/hard-drive.svg")),
    ("icons/cpu.svg", include_bytes!("../../assets/lucide/cpu.svg")),
    ("icons/memory-stick.svg", include_bytes!("../../assets/lucide/memory-stick.svg")),
    ("icons/link.svg", include_bytes!("../../assets/lucide/link.svg")),
    ("icons/zap.svg", include_bytes!("../../assets/lucide/zap.svg")),
    ("icons/package.svg", include_bytes!("../../assets/lucide/package.svg")),
    ("icons/circle-check.svg", include_bytes!("../../assets/lucide/circle-check.svg")),
    ("icons/circle-arrow-up.svg", include_bytes!("../../assets/lucide/circle-arrow-up.svg")),
    ("icons/git-branch.svg", include_bytes!("../../assets/lucide/git-branch.svg")),
    ("icons/mail.svg", include_bytes!("../../assets/lucide/mail.svg")),
    ("icons/power.svg", include_bytes!("../../assets/lucide/power.svg")),
];

pub struct NeoAssets;

impl AssetSource for NeoAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        for (k, bytes) in BRANDS {
            if *k == path {
                return Ok(Some(Cow::Borrowed(bytes)));
            }
        }
        for (k, bytes) in LUCIDE {
            if *k == path {
                return Ok(Some(Cow::Borrowed(bytes)));
            }
        }
        Ok(None)
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        Ok(BRANDS
            .iter()
            .chain(LUCIDE.iter())
            .filter(|(k, _)| k.starts_with(path))
            .map(|(k, _)| SharedString::from(*k))
            .collect())
    }
}

pub fn register_fonts(cx: &gpui::App) {
    let _ = cx.text_system().add_fonts(vec![
        Cow::Borrowed(INTER_TTF),
        Cow::Borrowed(JETBRAINS_MONO_TTF),
    ]);
}

pub fn brand_asset_path(id: &str, engine: Option<&str>) -> &'static str {
    let key = match (id, engine) {
        ("mysql", Some(e)) if e.to_ascii_lowercase().contains("mariadb") => "mariadb",
        ("mysql", None) => "mariadb",
        _ => id,
    };
    match key {
        "apache" => "brands/apache.svg",
        "nginx" => "brands/nginx.svg",
        "php" => "brands/php.svg",
        "mariadb" => "brands/mariadb.svg",
        "mysql" => "brands/mysql.svg",
        "postgresql" => "brands/postgresql.svg",
        "mongodb" => "brands/mongodb.svg",
        "redis" => "brands/redis.svg",
        "memcached" => "brands/memcached.svg",
        "mailpit" => "brands/mailpit.svg",
        "phpmyadmin" => "brands/phpmyadmin.svg",
        "nodejs" => "brands/nodejs.svg",
        "python" => "brands/python.svg",
        "cloudflare" => "brands/cloudflare.svg",
        _ => "brands/neolocalserver.svg",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embeds_all_15_official_brand_svgs_53_lucide_icons_and_fonts() {
        assert_eq!(BRANDS.len(), 15);
        assert_eq!(LUCIDE.len(), 54);
        assert!(INTER_TTF.len() > 100_000);
        assert!(JETBRAINS_MONO_TTF.len() > 100_000);
        let assets = NeoAssets;
        for (path, _) in BRANDS.iter().chain(LUCIDE.iter()) {
            let data = assets.load(path).unwrap().expect("embedded SVG missing");
            let text = std::str::from_utf8(&data).expect("SVG must be valid UTF-8");
            assert!(text.contains("<svg"), "{path} must contain <svg");
        }
        assert_eq!(brand_asset_path("mysql", Some("mariadb")), "brands/mariadb.svg");
        assert_eq!(brand_asset_path("mysql", Some("mysql")), "brands/mysql.svg");
        assert_eq!(brand_asset_path("apache", None), "brands/apache.svg");
    }
}
