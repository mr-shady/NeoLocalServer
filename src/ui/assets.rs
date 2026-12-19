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

pub struct NeoAssets;

impl AssetSource for NeoAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        for (k, bytes) in BRANDS {
            if *k == path {
                return Ok(Some(Cow::Borrowed(bytes)));
            }
        }
        Ok(None)
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        Ok(BRANDS
            .iter()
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
    fn embeds_all_15_official_brand_svgs_and_fonts() {
        assert_eq!(BRANDS.len(), 15);
        assert!(INTER_TTF.len() > 100_000);
        assert!(JETBRAINS_MONO_TTF.len() > 100_000);
        let assets = NeoAssets;
        for (path, _) in BRANDS {
            let data = assets.load(path).unwrap().expect("brand asset missing");
            let text = std::str::from_utf8(&data).expect("SVG must be valid UTF-8");
            assert!(text.contains("<svg"), "{path} must contain <svg");
        }
        assert_eq!(brand_asset_path("mysql", Some("mariadb")), "brands/mariadb.svg");
        assert_eq!(brand_asset_path("mysql", Some("mysql")), "brands/mysql.svg");
        assert_eq!(brand_asset_path("apache", None), "brands/apache.svg");
    }
}
