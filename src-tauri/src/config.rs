use crate::util::{atomic_write, default_root_dir, legacy_appdata_dir, neo_data_dir, silent_cmd};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

fn default_theme() -> String {
    "cobalt".into()
}

pub fn normalize_theme(raw: &str) -> String {
    match raw.trim().to_ascii_lowercase().as_str() {
        "cobalt" | "obsidian" | "dark" | "emerald" => "cobalt".into(),
        "titanium" => "titanium".into(),
        "nord" => "nord".into(),
        "tokyo" => "tokyo".into(),
        "light" => "light".into(),
        "paper" => "paper".into(),
        "system" => "system".into(),
        _ => "cobalt".into(),
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServicePortConfig {
    pub enabled: bool,
    pub port: u16,
    #[serde(default)]
    pub ssl_port: Option<u16>,
    #[serde(default)]
    pub ssl_enabled: bool,
    #[serde(default)]
    pub ui_port: Option<u16>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ActiveVersions {
    pub apache: Option<String>,
    pub nginx: Option<String>,
    pub php: Option<String>,
    pub mysql: Option<String>,
    pub redis: Option<String>,
    pub memcached: Option<String>,
    pub mailpit: Option<String>,
    pub nodejs: Option<String>,
    pub python: Option<String>,
    pub postgresql: Option<String>,
    pub mongodb: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SiteOverride {
    #[serde(default)]
    pub custom_domain: Option<String>,
    #[serde(default)]
    pub php_version: Option<String>,
    #[serde(default = "default_true")]
    pub ssl_enabled: bool,
    #[serde(default)]
    pub doc_root_override: Option<String>,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Profile {
    pub id: String,
    pub name: String,
    pub root_dir: String,
    pub document_root: String,
    pub data_dir: String,
    #[serde(default)]
    pub ssl_dir: Option<String>,
    #[serde(default)]
    pub etc_dir: Option<String>,
    #[serde(default = "default_hostname_template")]
    pub hostname_template: String,
    #[serde(default = "default_true")]
    pub auto_vhosts: bool,
    #[serde(default = "default_true")]
    pub auto_sync_sites: bool,
    #[serde(default)]
    pub db_root_password: String,
    #[serde(default = "default_true")]
    pub phpmyadmin_enabled: bool,
    #[serde(default)]
    pub active_phpmyadmin: Option<String>,
    #[serde(default)]
    pub linked_from: Option<String>,
    #[serde(default = "default_services")]
    pub services: HashMap<String, ServicePortConfig>,
    #[serde(default)]
    pub active_versions: ActiveVersions,
    #[serde(default)]
    pub site_overrides: HashMap<String, SiteOverride>,
}

fn default_hostname_template() -> String {
    "{name}.test".to_string()
}

pub fn default_services() -> HashMap<String, ServicePortConfig> {
    let mut m = HashMap::new();
    m.insert(
        "apache".into(),
        ServicePortConfig {
            enabled: true,
            port: 80,
            ssl_port: Some(443),
            ssl_enabled: true,
            ui_port: None,
        },
    );
    m.insert(
        "nginx".into(),
        ServicePortConfig {
            enabled: false,
            port: 8080,
            ssl_port: Some(8443),
            ssl_enabled: false,
            ui_port: None,
        },
    );
    m.insert(
        "mysql".into(),
        ServicePortConfig {
            enabled: true,
            port: 3306,
            ssl_port: None,
            ssl_enabled: false,
            ui_port: None,
        },
    );
    m.insert(
        "redis".into(),
        ServicePortConfig {
            enabled: false,
            port: 6379,
            ssl_port: None,
            ssl_enabled: false,
            ui_port: None,
        },
    );
    m.insert(
        "memcached".into(),
        ServicePortConfig {
            enabled: true,
            port: 11211,
            ssl_port: None,
            ssl_enabled: false,
            ui_port: None,
        },
    );
    m.insert(
        "mailpit".into(),
        ServicePortConfig {
            enabled: true,
            port: 1025,
            ssl_port: None,
            ssl_enabled: false,
            ui_port: Some(8025),
        },
    );
    m.insert(
        "postgresql".into(),
        ServicePortConfig {
            enabled: false,
            port: 5432,
            ssl_port: None,
            ssl_enabled: false,
            ui_port: None,
        },
    );
    m.insert(
        "mongodb".into(),
        ServicePortConfig {
            enabled: false,
            port: 27017,
            ssl_port: None,
            ssl_enabled: false,
            ui_port: None,
        },
    );
    m
}

impl Profile {
    pub fn default_standalone() -> Self {
        let root = default_root_dir();
        Self {
            id: "default".into(),
            name: "NeoLocalServer".into(),
            root_dir: root.to_string_lossy().into_owned(),
            document_root: root.join("www").to_string_lossy().into_owned(),
            data_dir: root.join("data").to_string_lossy().into_owned(),
            ssl_dir: None,
            etc_dir: None,
            hostname_template: "{name}.test".into(),
            auto_vhosts: true,
            auto_sync_sites: true,
            db_root_password: String::new(),
            phpmyadmin_enabled: true,
            active_phpmyadmin: None,
            linked_from: None,
            services: default_services(),
            active_versions: ActiveVersions::default(),
            site_overrides: HashMap::new(),
        }
    }

    pub fn resolved_ssl_dir(&self) -> PathBuf {
        if let Some(ref s) = self.ssl_dir {
            if !s.trim().is_empty() {
                return PathBuf::from(s);
            }
        }
        if self.linked_from.is_some() {
            neo_data_dir().join("ssl").join(&self.id)
        } else {
            PathBuf::from(&self.root_dir).join("etc").join("ssl")
        }
    }

    pub fn resolved_etc_dir(&self) -> PathBuf {
        if let Some(ref e) = self.etc_dir {
            if !e.trim().is_empty() {
                return PathBuf::from(e);
            }
        }
        if self.linked_from.is_some() {
            neo_data_dir().join("etc").join(&self.id)
        } else {
            PathBuf::from(&self.root_dir).join("etc")
        }
    }

    pub fn domain_for_site(&self, site_name: &str) -> String {
        if let Some(ov) = self.site_overrides.get(site_name) {
            if let Some(ref cd) = ov.custom_domain {
                if !cd.trim().is_empty() {
                    return cd.trim().to_ascii_lowercase();
                }
            }
        }
        self.hostname_template
            .replace("{name}", &site_name.to_ascii_lowercase())
    }
}

/// Ensures root_dir/{bin,www,data,etc,backup} exist and writes a crisp built-in www/index.php if empty.
pub fn ensure_default_workspace(profile: &Profile) {
    let root = Path::new(&profile.root_dir);
    for sub in ["bin", "www", "data", "etc", "backup", "tmp"] {
        let _ = fs::create_dir_all(root.join(sub));
    }
    let www = Path::new(&profile.document_root);
    let _ = fs::create_dir_all(www);
    let _ = fs::create_dir_all(Path::new(&profile.data_dir));

    let has_index = www.join("index.php").is_file() || www.join("index.html").is_file();
    if !has_index {
        let tpl = r#"<?php
$dirs = array_filter(glob(__DIR__ . '/*'), fn($p) => is_dir($p) && !str_starts_with(basename($p), '.'));
sort($dirs);
?><!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>NeoLocalServer — Localhost</title>
<style>
  *{box-sizing:border-box}
  body{margin:0;min-height:100vh;font-family:Inter,'Segoe UI',system-ui,sans-serif;background:#071311;color:#ecfdf5;padding:48px 24px}
  .wrap{max-width:960px;margin:0 auto}
  .head{display:flex;flex-wrap:wrap;justify-content:space-between;align-items:center;gap:16px;padding-bottom:24px;border-bottom:1px solid rgba(52,211,153,.18)}
  .brand{display:flex;align-items:center;gap:12px}
  .badge{width:42px;height:42px;border-radius:12px;background:linear-gradient(135deg,#0d2b24,#071a17);border:1px solid rgba(16,185,129,.55);display:grid;place-items:center;font-weight:800;font-size:20px;color:#34d399}
  h1{margin:0;font-size:22px;letter-spacing:-.02em}
  .sub{margin:2px 0 0;font-size:13px;color:#94a3b8}
  .stats{display:grid;grid-template-columns:repeat(auto-fit,minmax(160px,1fr));gap:12px;margin:24px 0}
  .stat{background:#0c1f1b;border:1px solid rgba(255,255,255,.08);border-radius:12px;padding:14px 16px}
  .stat label{display:block;font-size:11px;text-transform:uppercase;letter-spacing:.06em;color:#94a3b8}
  .stat strong{display:block;margin-top:4px;font-family:ui-monospace,Consolas,monospace;font-size:15px;color:#34d399}
  .grid{display:grid;grid-template-columns:repeat(auto-fill,minmax(220px,1fr));gap:12px;margin-top:16px}
  .site{display:flex;align-items:center;gap:12px;padding:14px;background:#0c1f1b;border:1px solid rgba(255,255,255,.08);border-radius:12px;color:inherit;text-decoration:none;transition:.15s}
  .site:hover{border-color:#10b981;transform:translateY(-1px)}
  .av{width:34px;height:34px;border-radius:9px;background:rgba(16,185,129,.16);color:#34d399;display:grid;place-items:center;font-weight:700;font-size:14px;flex-shrink:0}
  .meta b{display:block;font-size:14px}
  .meta span{font-family:ui-monospace,Consolas,monospace;font-size:12px;color:#94a3b8}
  .empty{padding:36px;text-align:center;border:1px dashed rgba(255,255,255,.15);border-radius:12px;color:#94a3b8;font-size:13px}
</style>
</head>
<body>
<div class="wrap">
  <div class="head">
    <div class="brand">
      <div class="badge">N</div>
      <div>
        <h1>NeoLocalServer</h1>
        <p class="sub">Local Development Environment • Document Root: <code><?= htmlspecialchars(__DIR__) ?></code></p>
      </div>
    </div>
    <a class="site" style="padding:8px 14px" href="/phpmyadmin">phpMyAdmin →</a>
  </div>
  <div class="stats">
    <div class="stat"><label>PHP Version</label><strong><?= PHP_VERSION ?></strong></div>
    <div class="stat"><label>Server Software</label><strong><?= htmlspecialchars($_SERVER['SERVER_SOFTWARE'] ?? 'CLI') ?></strong></div>
    <div class="stat"><label>Memory Limit</label><strong><?= ini_get('memory_limit') ?></strong></div>
    <div class="stat"><label>Projects</label><strong><?= count($dirs) ?></strong></div>
  </div>
  <h2 style="font-size:13px;text-transform:uppercase;letter-spacing:.08em;color:#94a3b8;margin:24px 0 8px">Local Projects</h2>
  <?php if (empty($dirs)): ?>
    <div class="empty">Create a folder inside <code><?= htmlspecialchars(__DIR__) ?></code> and NeoLocalServer will automatically configure <code>.test</code> domains and HTTPS.</div>
  <?php else: ?>
    <div class="grid">
      <?php foreach ($dirs as $d): $name = basename($d); $host = strtolower($name) . '.test'; ?>
        <a class="site" href="http://<?= htmlspecialchars($host) ?>">
          <div class="av"><?= strtoupper(substr($name, 0, 1)) ?></div>
          <div class="meta"><b><?= htmlspecialchars($name) ?></b><span><?= htmlspecialchars($host) ?></span></div>
        </a>
      <?php endforeach; ?>
    </div>
  <?php endif; ?>
</div>
</body>
</html>
"#;
        let _ = fs::write(www.join("index.php"), tpl);
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub active_profile_id: String,
    pub profiles: Vec<Profile>,
    #[serde(default = "default_theme")]
    pub theme: String,
    #[serde(default)]
    pub run_at_startup: bool,
    #[serde(default = "default_true")]
    pub minimize_to_tray: bool,
    #[serde(default)]
    pub start_all_on_launch: bool,
    #[serde(default)]
    pub auto_backup_hours: u32,
    #[serde(default = "default_true")]
    pub auto_check_updates: bool,
    #[serde(default)]
    pub last_seen_version: Option<String>,
    #[serde(default)]
    pub setup_wizard_completed: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        let def = Profile::default_standalone();
        Self {
            active_profile_id: def.id.clone(),
            profiles: vec![def],
            theme: default_theme(),
            run_at_startup: false,
            minimize_to_tray: true,
            start_all_on_launch: false,
            auto_backup_hours: 0,
            auto_check_updates: true,
            last_seen_version: None,
            setup_wizard_completed: false,
        }
    }
}

impl AppConfig {
    pub fn config_path() -> PathBuf {
        neo_data_dir().join("config.json")
    }

    pub fn load() -> Self {
        let primary_path = Self::config_path();
        let legacy_path = legacy_appdata_dir().join("config.json");

        let read_path = if primary_path.is_file() {
            Some(primary_path.clone())
        } else if legacy_path.is_file() {
            Some(legacy_path)
        } else {
            None
        };

        let mut cfg = if let Some(p) = read_path {
            fs::read_to_string(&p)
                .ok()
                .and_then(|raw| serde_json::from_str::<AppConfig>(&raw).ok())
                .unwrap_or_default()
        } else {
            Self::default()
        };

        cfg.theme = normalize_theme(&cfg.theme);

        // Ensure default standalone profile points cleanly to C:\NeoLocalServer when not yet created.
        if cfg.profiles.is_empty() {
            let def = Profile::default_standalone();
            cfg.active_profile_id = def.id.clone();
            cfg.profiles.push(def);
        } else {
            let target_root = default_root_dir().to_string_lossy().into_owned();
            if let Some(def) = cfg.profiles.iter_mut().find(|p| p.id == "default") {
                if def.root_dir.to_ascii_lowercase().contains("appdata\\roaming\\neolocalserver\\env")
                {
                    def.name = "NeoLocalServer".into();
                    def.root_dir = target_root.clone();
                    def.document_root = Path::new(&target_root).join("www").to_string_lossy().into_owned();
                    def.data_dir = Path::new(&target_root).join("data").to_string_lossy().into_owned();
                }
            }
        }
        if !cfg.profiles.iter().any(|p| p.id == cfg.active_profile_id) {
            cfg.active_profile_id = cfg.profiles[0].id.clone();
        }
        let _ = cfg.save();
        cfg
    }

    pub fn save(&self) -> Result<(), String> {
        let json = serde_json::to_vec_pretty(self)
            .map_err(|e| format!("Failed to serialize config: {e}"))?;
        atomic_write(&Self::config_path(), &json)
    }

    pub fn active_profile(&self) -> &Profile {
        self.profiles
            .iter()
            .find(|p| p.id == self.active_profile_id)
            .unwrap_or(&self.profiles[0])
    }

    pub fn active_profile_mut(&mut self) -> &mut Profile {
        let id = self.active_profile_id.clone();
        if let Some(pos) = self.profiles.iter().position(|p| p.id == id) {
            &mut self.profiles[pos]
        } else {
            &mut self.profiles[0]
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LaragonIniInfo {
    pub document_root: Option<String>,
    pub data_dir: Option<String>,
    pub auto_vhosts: Option<bool>,
    pub run_at_startup: Option<bool>,
    pub apache_ssl: Option<bool>,
    pub enabled_services: HashMap<String, bool>,
}

/// Parses Laragon's usr/laragon.ini in read-only mode.
pub fn detect_laragon_ini(root: &Path) -> Option<LaragonIniInfo> {
    let ini_path = root.join("usr").join("laragon.ini");
    let content = fs::read_to_string(&ini_path).ok()?;
    let mut info = LaragonIniInfo::default();
    let mut section = String::new();

    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with(';') {
            continue;
        }
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            section = trimmed[1..trimmed.len() - 1].trim().to_ascii_lowercase();
            continue;
        }
        let Some((k, v)) = trimmed.split_once('=') else {
            continue;
        };
        let key = k.trim().to_ascii_lowercase();
        let val = v.trim();
        let is_on = val == "-1" || val == "1" || val.eq_ignore_ascii_case("true");

        match (section.as_str(), key.as_str()) {
            ("preferences", "datadir") => info.data_dir = Some(val.to_string()),
            ("preferences", "autovirtualhosts") => info.auto_vhosts = Some(is_on),
            ("preferences", "runatstartup") => info.run_at_startup = Some(is_on),
            ("apache", "documentroot") => info.document_root = Some(val.to_string()),
            ("apache", "sslenabled") => info.apache_ssl = Some(is_on),
            (svc, "use") if !svc.is_empty() => {
                info.enabled_services.insert(svc.to_string(), is_on);
            }
            _ => {}
        }
    }
    Some(info)
}

pub fn build_effective_path(profile: &Profile) -> String {
    let root = PathBuf::from(&profile.root_dir);
    let bin = root.join("bin");
    let mut parts: Vec<String> = Vec::new();

    let push_if_exists = |p: PathBuf, list: &mut Vec<String>| {
        if p.exists() {
            list.push(p.to_string_lossy().into_owned());
        }
    };

    if let Some(ref php) = profile.active_versions.php {
        push_if_exists(bin.join("php").join(php), &mut parts);
    }
    if let Some(ref mysql) = profile.active_versions.mysql {
        push_if_exists(bin.join("mysql").join(mysql).join("bin"), &mut parts);
    }
    if let Some(ref node) = profile.active_versions.nodejs {
        push_if_exists(bin.join("nodejs").join(node), &mut parts);
    }
    if let Some(ref py) = profile.active_versions.python {
        let p = bin.join("python").join(py);
        push_if_exists(p.join("Scripts"), &mut parts);
        push_if_exists(p, &mut parts);
    }
    if let Some(ref apache) = profile.active_versions.apache {
        push_if_exists(bin.join("apache").join(apache).join("bin"), &mut parts);
    }
    if let Some(ref nginx) = profile.active_versions.nginx {
        push_if_exists(bin.join("nginx").join(nginx), &mut parts);
    }
    push_if_exists(bin.join("composer"), &mut parts);
    push_if_exists(bin.join("git").join("bin"), &mut parts);
    push_if_exists(bin.join("git").join("cmd"), &mut parts);

    if let Ok(sys_path) = std::env::var("PATH") {
        parts.push(sys_path);
    }
    parts.join(";")
}

pub fn set_run_at_startup(enabled: bool) -> Result<(), String> {
    #[cfg(windows)]
    {
        let key = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
        let name = "NeoLocalServer";
        if enabled {
            let exe = std::env::current_exe()
                .map_err(|e| format!("Failed to locate executable: {e}"))?;
            let value = format!("\"{}\"", exe.display());
            let out = silent_cmd("reg")
                .args(["add", key, "/v", name, "/t", "REG_SZ", "/d", &value, "/f"])
                .output()
                .map_err(|e| format!("Failed to update startup registry: {e}"))?;
            if !out.status.success() {
                return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
            }
        } else {
            let _ = silent_cmd("reg")
                .args(["delete", key, "/v", name, "/f"])
                .output();
        }
    }
    #[cfg(not(windows))]
    {
        let _ = enabled;
    }
    Ok(())
}

pub fn build_laragon_linked_profile(laragon_root: &Path, profile_id: &str, name: &str) -> Profile {
    let mut profile = Profile::default_standalone();
    profile.id = profile_id.to_string();
    profile.name = name.to_string();
    profile.root_dir = laragon_root.to_string_lossy().into_owned();
    profile.document_root = laragon_root.join("www").to_string_lossy().into_owned();
    profile.data_dir = laragon_root.join("data").to_string_lossy().into_owned();
    profile.linked_from = Some("laragon".into());

    if let Some(ini) = detect_laragon_ini(laragon_root) {
        if let Some(doc) = ini.document_root {
            if Path::new(&doc).exists() {
                profile.document_root = doc;
            }
        }
        if let Some(data) = ini.data_dir {
            if Path::new(&data).exists() {
                profile.data_dir = data;
            }
        }
        if let Some(auto) = ini.auto_vhosts {
            profile.auto_vhosts = auto;
        }
        for (svc, enabled) in ini.enabled_services {
            if let Some(cfg) = profile.services.get_mut(&svc) {
                cfg.enabled = enabled;
            }
        }
        if let Some(ssl) = ini.apache_ssl {
            if let Some(ap) = profile.services.get_mut("apache") {
                ap.ssl_enabled = ssl;
            }
        }
    }
    profile
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_laragon_ini_properly() {
        let dir = std::env::temp_dir().join(format!("nls_ini_test_{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(dir.join("usr")).unwrap();
        fs::write(
            dir.join("usr/laragon.ini"),
            "[preferences]\nAutoVirtualHosts=-1\nDataDir=C:\\test\\data\n[apache]\nDocumentRoot=C:\\test\\www\nUse=-1\nSSLEnabled=-1\n[mysql]\nUse=-1\n[nginx]\nUse=0\n",
        )
        .unwrap();

        let info = detect_laragon_ini(&dir).unwrap();
        assert_eq!(info.document_root.as_deref(), Some("C:\\test\\www"));
        assert_eq!(info.data_dir.as_deref(), Some("C:\\test\\data"));
        assert_eq!(info.auto_vhosts, Some(true));
        assert_eq!(info.apache_ssl, Some(true));
        assert_eq!(info.enabled_services.get("apache"), Some(&true));
        assert_eq!(info.enabled_services.get("nginx"), Some(&false));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn normalizes_legacy_themes() {
        assert_eq!(normalize_theme("dark"), "cobalt");
        assert_eq!(normalize_theme("emerald"), "cobalt");
        assert_eq!(normalize_theme("titanium"), "titanium");
        assert_eq!(normalize_theme("paper"), "paper");
        assert_eq!(normalize_theme("unknown"), "cobalt");
    }
}
