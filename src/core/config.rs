use crate::util::{atomic_write, default_root_dir, neo_data_dir, silent_cmd};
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
            enabled: false,
            port: 11211,
            ssl_port: None,
            ssl_enabled: false,
            ui_port: None,
        },
    );
    m.insert(
        "mailpit".into(),
        ServicePortConfig {
            enabled: false,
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
            let legacy = neo_data_dir().join("etc").join(&self.id);
            if legacy.is_dir() {
                legacy
            } else {
                neo_data_dir().join("profiles").join(&self.id)
            }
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

/// Built-in Studio Obsidian / Light-mode localhost dashboard template (`www/index.php`).
pub fn default_index_php_template() -> &'static str {
    r##"<?php
// NeoLocalServer Dashboard v2.4
if (isset($_GET['info'])) {
    phpinfo();
    exit;
}

function nls_find_favicon(string $dir): ?string {
    $direct = [
        'favicon.svg', 'favicon.png', 'favicon.ico', 'apple-touch-icon.png',
        'public/favicon.svg', 'public/favicon.png', 'public/favicon.ico', 'public/apple-touch-icon.png',
        'assets/favicon.svg', 'assets/favicon.png', 'assets/favicon.ico',
        'assets/img/favicon.svg', 'assets/img/favicon.png', 'assets/img/favicon.ico',
        'assets/images/favicon.svg', 'assets/images/favicon.png', 'assets/images/favicon.ico',
        'assets/site/apple-touch-icon.png',
        'images/favicon.svg', 'images/favicon.png', 'images/favicon.ico',
        'img/favicon.svg', 'img/favicon.png', 'img/favicon.ico',
        'public/adminpanel/images/apple-touch-icon.png', 'public/adminpanel/images/favicon.ico',
    ];
    foreach ($direct as $rel) {
        $p = $dir . '/' . $rel;
        if (is_file($p) && filesize($p) > 0) return $p;
    }
    $globs = [
        'templates/*/images/favicon.{svg,png,ico}',
        'template/*/images/favicon.{svg,png,ico}',
        'template/*/img/favicon.{svg,png,ico}',
        'template/*/img/apple-touch-icon*.png',
        'wp-content/themes/*/favicon.{svg,png,ico}',
        'wp-content/themes/*/assets/images/favicon.{svg,png,ico}',
        '_brand/src/favicon.{svg,png,ico}',
    ];
    $fallback = null;
    foreach ($globs as $pat) {
        $matches = glob($dir . '/' . $pat, GLOB_BRACE) ?: [];
        foreach ($matches as $m) {
            if (!is_file($m) || filesize($m) <= 0) continue;
            $low = strtolower(str_replace('\\', '/', $m));
            if (str_contains($low, '/default/') || str_contains($low, '/green/')) {
                $fallback = $fallback ?? $m;
                continue;
            }
            return $m;
        }
    }
    return $fallback;
}

if (isset($_GET['favicon'])) {
    $site = basename((string)$_GET['favicon']);
    $base = realpath(__DIR__);
    if ($site !== '' && $site[0] !== '.' && $base !== false) {
        $fav = nls_find_favicon($base . DIRECTORY_SEPARATOR . $site);
        $real = $fav !== null ? realpath($fav) : false;
        $basePrefix = rtrim(strtolower($base), '\\/') . DIRECTORY_SEPARATOR;
        if ($real !== false && str_starts_with(strtolower($real), $basePrefix) && is_file($real)) {
            $ext = strtolower(pathinfo($real, PATHINFO_EXTENSION));
            $mime = match ($ext) {
                'svg' => 'image/svg+xml',
                'png' => 'image/png',
                'webp' => 'image/webp',
                'jpg', 'jpeg' => 'image/jpeg',
                default => 'image/x-icon',
            };
            header('Content-Type: ' . $mime);
            header('Cache-Control: public, max-age=3600');
            readfile($real);
            exit;
        }
    }
    http_response_code(404);
    exit;
}

$dirs = array_values(array_filter(
    glob(__DIR__ . '/*') ?: [],
    fn($p) => is_dir($p) && !str_starts_with(basename($p), '.')
));
usort($dirs, fn($a, $b) => strcasecmp(basename($a), basename($b)));
$scheme = (!empty($_SERVER['HTTPS']) && $_SERVER['HTTPS'] !== 'off') ? 'https' : 'http';
$serverRaw = $_SERVER['SERVER_SOFTWARE'] ?? 'PHP Built-in';
$serverShort = preg_replace('/\s+\(.*$/', '', $serverRaw) ?: $serverRaw;
$arch = PHP_INT_SIZE === 8 ? '64-bit' : '32-bit';
$memLimit = ini_get('memory_limit') ?: 'N/A';
$maxExec = (int)ini_get('max_execution_time');
$maxExecLabel = $maxExec === 0 ? 'Unlimited' : $maxExec . 's';
$palette = [
    ['bg' => 'rgba(59,130,246,.16)', 'fg' => '#60a5fa', 'bd' => 'rgba(59,130,246,.32)'],
    ['bg' => 'rgba(16,185,129,.16)', 'fg' => '#34d399', 'bd' => 'rgba(16,185,129,.32)'],
    ['bg' => 'rgba(168,85,247,.16)', 'fg' => '#c084fc', 'bd' => 'rgba(168,85,247,.32)'],
    ['bg' => 'rgba(245,158,11,.16)', 'fg' => '#fbbf24', 'bd' => 'rgba(245,158,11,.32)'],
    ['bg' => 'rgba(236,72,153,.16)', 'fg' => '#f472b6', 'bd' => 'rgba(236,72,153,.32)'],
    ['bg' => 'rgba(6,182,212,.16)',  'fg' => '#22d3ee', 'bd' => 'rgba(6,182,212,.32)'],
    ['bg' => 'rgba(239,68,68,.16)',  'fg' => '#f87171', 'bd' => 'rgba(239,68,68,.32)'],
];
function nls_detect_stack(string $dir): array {
    if (file_exists($dir . '/artisan')) return ['Laravel', '#f97316', 'rgba(249,115,22,.14)'];
    if (file_exists($dir . '/wp-config.php') || file_exists($dir . '/wp-login.php')) return ['WordPress', '#38bdf8', 'rgba(56,189,248,.14)'];
    if (file_exists($dir . '/engine/engine.php') || is_dir($dir . '/engine/inc')) return ['DLE', '#c084fc', 'rgba(192,132,252,.14)'];
    if (file_exists($dir . '/symfony.lock') || file_exists($dir . '/bin/console')) return ['Symfony', '#a3e635', 'rgba(163,230,53,.14)'];
    if (file_exists($dir . '/core/lib/Drupal.php')) return ['Drupal', '#60a5fa', 'rgba(96,165,250,.14)'];
    if (file_exists($dir . '/composer.json')) return ['PHP', '#818cf8', 'rgba(129,140,248,.14)'];
    if (file_exists($dir . '/package.json')) return ['Node', '#34d399', 'rgba(52,211,153,.14)'];
    return ['Site', '#94a3b8', 'rgba(148,163,184,.14)'];
}
$rootUp = dirname(__DIR__);
$hasPma = false;
foreach (array_merge(
    glob($rootUp . '/bin/phpmyadmin*', GLOB_ONLYDIR) ?: [],
    glob($rootUp . '/etc/apps/phpmyadmin*', GLOB_ONLYDIR) ?: []
) as $pd) {
    if (is_file($pd . '/index.php') || is_file($pd . '/public/index.php')) {
        $hasPma = true;
        break;
    }
}
$reqHost = $_SERVER['HTTP_HOST'] ?? 'localhost';
$reqHostNoPort = preg_replace('/:\d+$/', '', $reqHost) ?: 'localhost';
$isLanIp = filter_var($reqHostNoPort, FILTER_VALIDATE_IP) !== false
    && $reqHostNoPort !== '127.0.0.1'
    && $reqHostNoPort !== '::1';
$brandSvg = '<svg viewBox="0 0 128 128" width="28" height="28" fill="none" xmlns="http://www.w3.org/2000/svg"><defs><linearGradient id="c" x1="0" y1="0" x2="128" y2="128" gradientUnits="userSpaceOnUse"><stop stop-color="#171e30"/><stop offset="1" stop-color="#0a0d16"/></linearGradient><linearGradient id="p" x1="0" y1="28" x2="0" y2="100" gradientUnits="userSpaceOnUse"><stop stop-color="#f1f5f9"/><stop offset="1" stop-color="#94a3b8"/></linearGradient><linearGradient id="b" x1="42" y1="32" x2="86" y2="96" gradientUnits="userSpaceOnUse"><stop stop-color="#60a5fa"/><stop offset="1" stop-color="#2563eb"/></linearGradient></defs><rect x="6" y="6" width="116" height="116" rx="27" fill="url(#c)" stroke="#64748b" stroke-opacity=".45" stroke-width="2.5"/><path d="M43 34 85 94" stroke="url(#b)" stroke-width="15" stroke-linecap="round"/><path d="M43 34 85 94" stroke="#dbeafe" stroke-width="3.5" stroke-linecap="round" stroke-opacity=".85"/><rect x="27" y="29" width="23" height="70" rx="6" fill="url(#p)"/><rect x="32.5" y="41" width="12" height="3.6" rx="1.8" fill="#0f172a"/><rect x="32.5" y="52" width="12" height="3.6" rx="1.8" fill="#0f172a"/><rect x="32.5" y="63" width="12" height="3.6" rx="1.8" fill="#0f172a"/><circle cx="38.5" cy="86" r="3.4" fill="#f59e0b"/><rect x="78" y="29" width="23" height="70" rx="6" fill="url(#p)"/><rect x="83.5" y="41" width="12" height="3.6" rx="1.8" fill="#0f172a"/><rect x="83.5" y="52" width="12" height="3.6" rx="1.8" fill="#0f172a"/><rect x="83.5" y="63" width="12" height="3.6" rx="1.8" fill="#0f172a"/><circle cx="89.5" cy="86" r="3.4" fill="#3b82f6"/></svg>';
?><!doctype html>
<html lang="en" data-theme="dark">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>NeoLocalServer — Local Development Dashboard</title>
<link rel="icon" type="image/svg+xml" href="data:image/svg+xml,<?= rawurlencode($brandSvg) ?>">
<style>
  :root{
    --bg:#080a0f;--bg2:#0d111a;--card:#0e121b;--card-hover:#131826;
    --border:rgba(148,163,184,.12);--border-hover:rgba(59,130,246,.48);
    --bevel:inset 0 1px 0 rgba(255,255,255,.045);
    --fg:#f1f5f9;--muted:#94a3b8;--accent:#3b82f6;--accent-soft:rgba(59,130,246,.14);
    --top-wash:radial-gradient(1100px 340px at 50% -140px,rgba(148,163,184,.11),transparent 70%);
    --shadow:0 12px 30px rgba(0,0,0,.42);
  }
  [data-theme="light"]{
    --bg:#f1f4f8;--bg2:#ffffff;--card:#ffffff;--card-hover:#f8fafc;
    --border:rgba(15,23,42,.09);--border-hover:rgba(37,99,235,.46);
    --bevel:inset 0 1px 0 rgba(255,255,255,.9);
    --fg:#0f172a;--muted:#64748b;--accent:#2563eb;--accent-soft:rgba(37,99,235,.10);
    --top-wash:radial-gradient(1100px 320px at 50% -140px,rgba(15,23,42,.05),transparent 70%);
    --shadow:0 8px 24px rgba(15,23,42,.07);
  }
  *{box-sizing:border-box}
  body{
    margin:0;min-height:100vh;font-family:Inter,'Segoe UI',system-ui,-apple-system,sans-serif;
    background:var(--top-wash),var(--bg);color:var(--fg);padding:32px 24px 56px;
    transition:background .25s,color .25s;overflow-x:hidden;
  }
  #srvBg{position:fixed;inset:0;width:100%;height:100%;z-index:0;pointer-events:none}
  .wrap{position:relative;z-index:1;max-width:1220px;margin:0 auto}
  .topbar{display:flex;flex-wrap:wrap;justify-content:space-between;align-items:center;gap:16px;margin-bottom:26px}
  .brand{display:flex;align-items:center;gap:14px}
  .logo{
    width:46px;height:46px;border-radius:13px;background:linear-gradient(145deg,#131b2e,#0a0e18);
    border:1px solid rgba(148,163,184,.22);display:grid;place-items:center;box-shadow:var(--shadow);flex-shrink:0;
  }
  .logo svg{width:30px;height:30px;display:block}
  .brand-row{display:flex;align-items:center;gap:9px}
  h1{margin:0;font-size:21px;font-weight:750;letter-spacing:-.025em}
  .srv-led{
    display:inline-flex;align-items:center;gap:5.5px;padding:2.5px 8px;border-radius:999px;
    font-size:10px;font-weight:700;letter-spacing:.07em;font-family:ui-monospace,Consolas,monospace;
    color:#10b981;background:rgba(16,185,129,.12);border:1px solid rgba(16,185,129,.28);
  }
  .srv-led i{width:6px;height:6px;border-radius:50%;background:#10b981;box-shadow:0 0 8px rgba(16,185,129,.8);animation:ledBreath 2.2s ease-in-out infinite}
  @keyframes ledBreath{0%,100%{opacity:1}50%{opacity:.45}}
  @media(prefers-reduced-motion:reduce){.srv-led i{animation:none}}
  .sub{margin:3px 0 0;font-size:12.5px;color:var(--muted)}
  .sub code{font-family:ui-monospace,Consolas,monospace;color:var(--fg);opacity:.86}
  .controls{display:flex;flex-wrap:wrap;align-items:center;gap:9px}
  .search{
    display:flex;align-items:center;gap:8px;background:var(--card);box-shadow:var(--bevel);
    border:1px solid var(--border);border-radius:11px;padding:0 12px;height:38px;min-width:240px;
    transition:border-color .18s,box-shadow .18s;
  }
  .search:focus-within{border-color:var(--accent);box-shadow:0 0 0 3px var(--accent-soft)}
  .search input{background:none;border:none;outline:none;color:var(--fg);font-size:13px;width:100%}
  .search kbd{font-size:11px;color:var(--muted);border:1px solid var(--border);border-radius:5px;padding:1px 5px;font-family:ui-monospace,monospace}
  .btn{
    display:inline-flex;align-items:center;gap:7px;height:38px;padding:0 13px;border-radius:11px;
    background:var(--card);box-shadow:var(--bevel);border:1px solid var(--border);color:var(--fg);
    font-size:12.5px;font-weight:600;text-decoration:none;cursor:pointer;transition:all .16s ease;
  }
  .btn:hover{border-color:var(--border-hover);background:var(--card-hover);transform:translateY(-1px)}
  .btn-primary{background:var(--accent);border-color:var(--accent);color:#fff;box-shadow:none}
  .btn-primary:hover{filter:brightness(1.08);background:var(--accent)}
  .stats{display:grid;grid-template-columns:repeat(6,minmax(0,1fr));gap:12px;margin-bottom:28px}
  @media(max-width:1040px){.stats{grid-template-columns:repeat(3,minmax(0,1fr))}}
  @media(max-width:600px){.stats{grid-template-columns:repeat(2,minmax(0,1fr))}}
  .stat{
    background:var(--card);box-shadow:var(--bevel);border:1px solid var(--border);
    border-radius:14px;padding:14px 15px;display:flex;align-items:center;justify-content:space-between;gap:10px;
    transition:border-color .18s,transform .18s;
  }
  .stat:hover{border-color:var(--border-hover);transform:translateY(-1px)}
  .stat label{display:block;font-size:11px;color:var(--muted);margin-top:3px}
  .stat strong{display:block;font-size:14.5px;font-weight:700;font-family:ui-monospace,Consolas,monospace;color:var(--fg);white-space:nowrap;overflow:hidden;text-overflow:ellipsis;max-width:126px}
  .stat-ico{width:36px;height:36px;border-radius:10px;display:grid;place-items:center;flex-shrink:0}
  .stat-ico svg{width:18px;height:18px;display:block}
  .sec-head{display:flex;align-items:center;justify-content:space-between;margin-bottom:14px}
  .sec-title{display:flex;align-items:center;gap:9px;font-size:14px;font-weight:700}
  .pill{font-size:11.5px;font-weight:600;padding:2px 9px;border-radius:999px;background:var(--accent-soft);color:var(--accent)}
  .view-toggle{display:inline-flex;background:var(--card);box-shadow:var(--bevel);border:1px solid var(--border);border-radius:10px;padding:3px;gap:2px}
  .view-toggle button{
    border:none;background:transparent;color:var(--muted);width:32px;height:28px;border-radius:7px;
    display:grid;place-items:center;cursor:pointer;transition:.15s;
  }
  .view-toggle button.active{background:var(--accent);color:#fff}
  .grid{display:grid;grid-template-columns:repeat(auto-fill,minmax(248px,1fr));gap:12px}
  .grid.list{grid-template-columns:1fr}
  .site{
    display:flex;align-items:center;gap:13px;padding:13px 14px;background:var(--card);box-shadow:var(--bevel);
    border:1px solid var(--border);border-radius:14px;color:inherit;text-decoration:none;
    transition:border-color .16s,transform .16s,background .16s,box-shadow .16s;cursor:pointer;
  }
  .site:hover{border-color:var(--border-hover);background:var(--card-hover);transform:translateY(-2px);box-shadow:var(--bevel),var(--shadow)}
  .av{
    width:42px;height:42px;border-radius:11px;display:grid;place-items:center;
    font-weight:800;font-size:16px;flex-shrink:0;border:1px solid transparent;overflow:hidden;position:relative;
  }
  .av-fav{background:rgba(255,255,255,.05);border-color:var(--border);padding:5px}
  [data-theme="light"] .av-fav{background:rgba(15,23,42,.04)}
  .av-fav img{width:100%;height:100%;object-fit:contain;display:block;border-radius:6px}
  .av-fb{position:absolute;inset:0;display:grid;place-items:center;font-weight:800;font-size:16px;border-radius:10px}
  .meta{min-width:0;flex:1}
  .meta-row{display:flex;align-items:center;gap:7px}
  .meta b{display:block;font-size:14px;font-weight:650;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
  .tag{font-size:10px;font-weight:650;padding:1.5px 6.5px;border-radius:6px;flex-shrink:0;letter-spacing:.01em}
  .meta span{display:block;margin-top:2px;font-family:ui-monospace,Consolas,monospace;font-size:12px;color:var(--muted);white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
  .empty{padding:44px 24px;text-align:center;border:1px dashed var(--border);border-radius:16px;color:var(--muted);font-size:13.5px;background:var(--card);box-shadow:var(--bevel)}
  .tools-bar{margin-top:32px;padding-top:20px;border-top:1px solid var(--border);display:flex;flex-wrap:wrap;justify-content:space-between;align-items:center;gap:12px;font-size:12px;color:var(--muted)}
  .tools-links{display:flex;flex-wrap:wrap;gap:8px}
</style>
</head>
<body>
<canvas id="srvBg" aria-hidden="true"></canvas>
<div class="wrap">
  <header class="topbar">
    <div class="brand">
      <div class="logo" aria-hidden="true"><?= $brandSvg ?></div>
      <div>
        <div class="brand-row">
          <h1>NeoLocalServer</h1>
          <span class="srv-led"><i></i>ONLINE</span>
        </div>
        <p class="sub">Local Development Dashboard • <code><?= htmlspecialchars(__DIR__) ?></code></p>
      </div>
    </div>
    <div class="controls">
      <label class="search">
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" style="color:var(--muted)"><circle cx="11" cy="11" r="8"/><path d="m21 21-4.3-4.3"/></svg>
        <input id="q" type="search" placeholder="Search projects..." autocomplete="off">
        <kbd>/</kbd>
      </label>
      <?php if ($hasPma): ?>
        <a class="btn btn-primary" href="/phpmyadmin/">
          <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><ellipse cx="12" cy="5" rx="9" ry="3"/><path d="M3 5v14c0 1.66 4 3 9 3s9-1.34 9-3V5"/><path d="M3 12c0 1.66 4 3 9 3s9-1.34 9-3"/></svg>
          phpMyAdmin
        </a>
      <?php else: ?>
        <span class="btn" style="opacity:.58;cursor:not-allowed" title="Install phpMyAdmin from NeoLocalServer → Runtimes">phpMyAdmin (Not installed)</span>
      <?php endif; ?>
      <a class="btn" href="?info=1" target="_blank">
        <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="9"/><path d="M12 16v-4M12 8h.01"/></svg>
        phpinfo()
      </a>
      <button class="btn" id="themeBtn" type="button" title="Toggle theme">
        <span id="themeIco" style="display:grid;place-items:center"></span>
        <span id="themeLbl">Theme</span>
      </button>
    </div>
  </header>

  <section class="stats">
    <div class="stat">
      <div><strong><?= htmlspecialchars(PHP_VERSION) ?></strong><label>PHP Version</label></div>
      <div class="stat-ico" style="background:rgba(99,102,241,.15);color:#818cf8">
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><polyline points="16 18 22 12 16 6"/><polyline points="8 6 2 12 8 18"/><line x1="14" y1="4" x2="10" y2="20"/></svg>
      </div>
    </div>
    <div class="stat">
      <div><strong><?= count($dirs) ?></strong><label>Projects</label></div>
      <div class="stat-ico" style="background:rgba(16,185,129,.15);color:#34d399">
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/></svg>
      </div>
    </div>
    <div class="stat">
      <div><strong title="<?= htmlspecialchars($serverRaw) ?>"><?= htmlspecialchars($serverShort) ?></strong><label>Web Server</label></div>
      <div class="stat-ico" style="background:rgba(245,158,11,.15);color:#fbbf24">
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><rect x="2" y="3" width="20" height="8" rx="2"/><rect x="2" y="13" width="20" height="8" rx="2"/><line x1="6" y1="7" x2="6.01" y2="7"/><line x1="6" y1="17" x2="6.01" y2="17"/></svg>
      </div>
    </div>
    <div class="stat">
      <div><strong><?= $arch ?></strong><label>Architecture</label></div>
      <div class="stat-ico" style="background:rgba(59,130,246,.15);color:#60a5fa">
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><rect x="5" y="5" width="14" height="14" rx="2"/><rect x="9" y="9" width="6" height="6"/><path d="M9 2v3M15 2v3M9 19v3M15 19v3M2 9h3M2 15h3M19 9h3M19 15h3"/></svg>
      </div>
    </div>
    <div class="stat">
      <div><strong><?= htmlspecialchars($memLimit) ?></strong><label>PHP Memory</label></div>
      <div class="stat-ico" style="background:rgba(168,85,247,.15);color:#c084fc">
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M6 19v-3M10 19v-3M14 19v-3M18 19v-3"/><rect x="2" y="7" width="20" height="9" rx="2"/><path d="M6 11h2M11 11h2M16 11h2"/></svg>
      </div>
    </div>
    <div class="stat">
      <div><strong><?= htmlspecialchars($maxExecLabel) ?></strong><label>Max Execution</label></div>
      <div class="stat-ico" style="background:rgba(236,72,153,.15);color:#f472b6">
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="13" r="8"/><path d="M12 9v4l2.5 1.5M9 2h6M12 2v3"/></svg>
      </div>
    </div>
  </section>

  <div class="sec-head">
    <div class="sec-title">
      <span>Local Projects</span>
      <span class="pill" id="countPill"><?= count($dirs) ?></span>
      <?php if ($isLanIp): ?>
        <span class="pill" style="background:rgba(16,185,129,.16);color:#34d399;border-color:rgba(16,185,129,.35)">LAN Mode</span>
      <?php endif; ?>
    </div>
    <div class="view-toggle" role="group" aria-label="Layout toggle">
      <button id="gridBtn" class="active" type="button" title="Grid View">
        <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linejoin="round"><rect x="3" y="3" width="7" height="7" rx="1.5"/><rect x="14" y="3" width="7" height="7" rx="1.5"/><rect x="3" y="14" width="7" height="7" rx="1.5"/><rect x="14" y="14" width="7" height="7" rx="1.5"/></svg>
      </button>
      <button id="listBtn" type="button" title="List View">
        <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M8 6h13M8 12h13M8 18h13M3 6h.01M3 12h.01M3 18h.01"/></svg>
      </button>
    </div>
  </div>

  <?php if (empty($dirs)): ?>
    <div class="empty">
      Create any project folder inside <code><?= htmlspecialchars(__DIR__) ?></code> — NeoLocalServer automatically registers <code>.test</code> domains, Virtual Hosts, and local HTTPS.
    </div>
  <?php else: ?>
    <div class="grid" id="grid">
      <?php foreach ($dirs as $d):
        $name = basename($d);
        $host = strtolower($name) . '.test';
        $letter = strtoupper(substr($name, 0, 1));
        $c = $palette[abs(crc32(strtolower($name))) % count($palette)];
        [$stack, $sFg, $sBg] = nls_detect_stack($d);
        $hasFav = nls_find_favicon($d) !== null;
        if ($isLanIp) {
            $siteHref = '/' . rawurlencode($name) . (is_file($d . '/public/index.php') ? '/public/' : '/');
            $siteSub = $reqHost . '/' . $name;
        } else {
            $siteHref = $scheme . '://' . $host;
            $siteSub = $host;
        }
      ?>
        <a class="site" data-name="<?= htmlspecialchars(strtolower($name . ' ' . $host . ' ' . $stack)) ?>" href="<?= htmlspecialchars($siteHref) ?>">
          <?php if ($hasFav): ?>
            <div class="av av-fav">
              <img src="?favicon=<?= rawurlencode($name) ?>" alt="" loading="lazy" onerror="this.style.display='none';this.nextElementSibling.style.display='grid'">
              <span class="av-fb" style="display:none;background:<?= $c['bg'] ?>;color:<?= $c['fg'] ?>"><?= htmlspecialchars($letter) ?></span>
            </div>
          <?php else: ?>
            <div class="av" style="background:<?= $c['bg'] ?>;color:<?= $c['fg'] ?>;border-color:<?= $c['bd'] ?>"><?= htmlspecialchars($letter) ?></div>
          <?php endif; ?>
          <div class="meta">
            <div class="meta-row">
              <b><?= htmlspecialchars($name) ?></b>
              <span class="tag" style="background:<?= $sBg ?>;color:<?= $sFg ?>"><?= $stack ?></span>
            </div>
            <span><?= htmlspecialchars($siteSub) ?></span>
          </div>
        </a>
      <?php endforeach; ?>
    </div>
  <?php endif; ?>

  <footer class="tools-bar">
    <span>NeoLocalServer • Pure Rust Local Environment</span>
    <div class="tools-links">
      <a class="btn" style="height:31px;padding:0 11px;font-size:12px" href="/phpmyadmin/">phpMyAdmin</a>
      <a class="btn" style="height:31px;padding:0 11px;font-size:12px" href="http://<?= htmlspecialchars($reqHostNoPort) ?>:8025" target="_blank">Mailpit :8025</a>
      <a class="btn" style="height:31px;padding:0 11px;font-size:12px" href="?info=1" target="_blank">PHP Info</a>
    </div>
  </footer>
</div>
<script>
(function(){
  const root = document.documentElement;
  const sunSvg = '<svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><circle cx="12" cy="12" r="4"/><path d="M12 2v2M12 20v2M4.93 4.93l1.41 1.41M17.66 17.66l1.41 1.41M2 12h2M20 12h2M4.93 19.07l1.41-1.41M17.66 6.34l1.41-1.41"/></svg>';
  const moonSvg = '<svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M21 12.8A9 9 0 1 1 11.2 3a7 7 0 0 0 9.8 9.8z"/></svg>';
  const tIco = document.getElementById('themeIco');
  const tLbl = document.getElementById('themeLbl');
  // Conceptual Computer Network & Local Server Topology Canvas
  const cvs = document.getElementById('srvBg');
  const ctx = cvs && cvs.getContext ? cvs.getContext('2d') : null;
  const reduced = window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches;
  let W = 0, H = 0, nodes = [], links = [], packets = [];

  // Curated 12-node perimeter topology: Clients -> Gateways (TLS/DNS) -> Server Hubs -> Databases
  const SPEC = [
    { nx: 0.055, ny: 0.14, t: 'ep', lbl: 'LOCAL' },
    { nx: 0.045, ny: 0.48, t: 'gw', lbl: 'DNS' },
    { nx: 0.075, ny: 0.80, t: 'ep', lbl: '*.test' },
    { nx: 0.165, ny: 0.28, t: 'srv', lbl: ':443' },
    { nx: 0.20,  ny: 0.67, t: 'db', lbl: ':3306' },
    { nx: 0.40,  ny: 0.085, t: 'gw', lbl: 'TLS' },
    { nx: 0.62,  ny: 0.095, t: 'ep', lbl: 'HTTP/2' },
    { nx: 0.84,  ny: 0.24, t: 'srv', lbl: 'CORE' },
    { nx: 0.945, ny: 0.15, t: 'ep', lbl: 'CLI' },
    { nx: 0.95,  ny: 0.50, t: 'gw', lbl: 'PROXY' },
    { nx: 0.825, ny: 0.72, t: 'db', lbl: 'DB' },
    { nx: 0.935, ny: 0.85, t: 'ep', lbl: 'CACHE' }
  ];
  const EDGES = [
    [0,3],[1,3],[2,4],[1,4],[3,5],[5,6],[6,7],[3,4],
    [7,8],[7,9],[9,10],[7,10],[10,11],[4,10]
  ];

  // Clean 45-degree chamfered polyline routing between two infrastructure nodes
  function routePath(a, b){
    const dx = b.x - a.x, dy = b.y - a.y;
    const adx = Math.abs(dx), ady = Math.abs(dy);
    const pts = [{ x: a.x, y: a.y }];
    if (adx > ady && ady > 18) {
      const m = (adx - ady) * 0.5;
      pts.push({ x: a.x + Math.sign(dx) * m, y: a.y });
      pts.push({ x: b.x - Math.sign(dx) * m, y: b.y });
    } else if (ady >= adx && adx > 18) {
      const m = (ady - adx) * 0.5;
      pts.push({ x: a.x, y: a.y + Math.sign(dy) * m });
      pts.push({ x: b.x, y: b.y - Math.sign(dy) * m });
    }
    pts.push({ x: b.x, y: b.y });
    let total = 0;
    const segs = [];
    for (let i = 0; i < pts.length - 1; i++) {
      const len = Math.hypot(pts[i+1].x - pts[i].x, pts[i+1].y - pts[i].y);
      segs.push({ x1: pts[i].x, y1: pts[i].y, x2: pts[i+1].x, y2: pts[i+1].y, len, start: total });
      total += len;
    }
    return { pts, segs, total };
  }

  function samplePath(path, d){
    const clamped = Math.max(0, Math.min(path.total, d));
    for (const s of path.segs) {
      if (clamped <= s.start + s.len || s === path.segs[path.segs.length - 1]) {
        const t = s.len > 0 ? (clamped - s.start) / s.len : 0;
        return { x: s.x1 + (s.x2 - s.x1) * t, y: s.y1 + (s.y2 - s.y1) * t };
      }
    }
    return { x: path.pts[0].x, y: path.pts[0].y };
  }

  function adjLinks(nodeIdx){
    const out = [];
    for (let i = 0; i < links.length; i++) {
      if (links[i].a === nodeIdx || links[i].b === nodeIdx) out.push(i);
    }
    return out;
  }

  function initTopology(){
    if (!cvs || !ctx) return;
    const dpr = Math.min(window.devicePixelRatio || 1, 2);
    W = window.innerWidth; H = window.innerHeight;
    cvs.width = Math.floor(W * dpr); cvs.height = Math.floor(H * dpr);
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    nodes = SPEC.map(s => ({ x: s.nx * W, y: s.ny * H, t: s.t, lbl: s.lbl, ripple: 0, rCol: 'co' }));
    links = EDGES.map(([a, b]) => ({ a, b, path: routePath(nodes[a], nodes[b]) }));
    packets = [];
    const pCount = 8;
    for (let i = 0; i < pCount; i++) {
      const li = (i * 2) % links.length;
      const forward = i % 2 === 0;
      packets.push({
        li,
        forward,
        d: Math.random() * links[li].path.total,
        speed: 0.55 + (i % 3) * 0.22,
        trail: 34,
        kind: (nodes[links[li].b].t === 'db' || !forward) ? 'em' : 'co'
      });
    }
  }

  function drawNode(n, strokeCol, fillCol, accentCol, emCol, lblCol){
    const { x, y, t } = n;
    ctx.save();
    // Expanding ACK ring ripple when a packet arrives
    if (n.ripple > 0.01) {
      const r = 10 + (1 - n.ripple) * 26;
      const base = n.rCol === 'em' ? '16,185,129' : '59,130,246';
      ctx.strokeStyle = 'rgba(' + base + ',' + (n.ripple * 0.45).toFixed(3) + ')';
      ctx.lineWidth = 1.25;
      ctx.beginPath();
      ctx.arc(x, y, r, 0, Math.PI * 2);
      ctx.stroke();
    }

    ctx.strokeStyle = strokeCol;
    ctx.fillStyle = fillCol;
    ctx.lineWidth = 1.2;

    if (t === 'srv') {
      // Rounded server chassis with 2 rack blades + status LED
      const w = 22, h = 22;
      ctx.beginPath();
      if (ctx.roundRect) ctx.roundRect(x - w/2, y - h/2, w, h, 4.5);
      else ctx.rect(x - w/2, y - h/2, w, h);
      ctx.fill(); ctx.stroke();
      ctx.beginPath();
      ctx.moveTo(x - 6, y - 3.5); ctx.lineTo(x + 6, y - 3.5);
      ctx.moveTo(x - 6, y + 3.5); ctx.lineTo(x + 6, y + 3.5);
      ctx.stroke();
      ctx.fillStyle = emCol;
      ctx.beginPath(); ctx.arc(x + 5.5, y - 3.5, 1.3, 0, Math.PI * 2); ctx.fill();
      ctx.fillStyle = accentCol;
      ctx.beginPath(); ctx.arc(x + 5.5, y + 3.5, 1.3, 0, Math.PI * 2); ctx.fill();
    } else if (t === 'gw') {
      // Diamond gateway / router symbol
      ctx.beginPath();
      ctx.moveTo(x, y - 10); ctx.lineTo(x + 10, y);
      ctx.lineTo(x, y + 10); ctx.lineTo(x - 10, y);
      ctx.closePath();
      ctx.fill(); ctx.stroke();
      ctx.fillStyle = accentCol;
      ctx.beginPath(); ctx.arc(x, y, 2.2, 0, Math.PI * 2); ctx.fill();
    } else if (t === 'db') {
      // Minimalist stacked database cylinder
      ctx.beginPath(); ctx.ellipse(x, y - 6, 9, 3.3, 0, 0, Math.PI * 2);
      ctx.fill(); ctx.stroke();
      ctx.beginPath();
      ctx.moveTo(x - 9, y - 6); ctx.lineTo(x - 9, y + 6);
      ctx.ellipse(x, y + 6, 9, 3.3, 0, Math.PI, 0, true);
      ctx.lineTo(x + 9, y - 6);
      ctx.stroke();
      ctx.beginPath(); ctx.ellipse(x, y, 9, 3.3, 0, 0, Math.PI); ctx.stroke();
    } else {
      // Endpoint / client ring node
      ctx.beginPath(); ctx.arc(x, y, 6.5, 0, Math.PI * 2);
      ctx.fill(); ctx.stroke();
      ctx.fillStyle = accentCol;
      ctx.beginPath(); ctx.arc(x, y, 2.1, 0, Math.PI * 2); ctx.fill();
    }

    if (n.lbl && W >= 720) {
      ctx.font = '600 9.5px ui-monospace, Consolas, monospace';
      ctx.fillStyle = lblCol;
      ctx.textAlign = 'center';
      ctx.fillText(n.lbl, x, y + (t === 'srv' ? 23 : 20));
    }
    ctx.restore();
  }

  function drawTopology(animate){
    if (!ctx) return;
    const dark = root.getAttribute('data-theme') !== 'light';
    ctx.clearRect(0, 0, W, H);

    const linkCol = dark ? 'rgba(148,163,184,0.11)' : 'rgba(15,23,42,0.095)';
    const bendCol = dark ? 'rgba(148,163,184,0.20)' : 'rgba(15,23,42,0.16)';
    const strokeCol = dark ? 'rgba(148,163,184,0.28)' : 'rgba(15,23,42,0.24)';
    const fillCol = dark ? 'rgba(14,18,27,0.92)' : 'rgba(255,255,255,0.94)';
    const accentCol = dark ? 'rgba(96,165,250,0.68)' : 'rgba(37,99,235,0.58)';
    const emCol = dark ? 'rgba(52,211,153,0.68)' : 'rgba(5,150,105,0.58)';
    const lblCol = dark ? 'rgba(148,163,184,0.24)' : 'rgba(15,23,42,0.26)';

    // Draw routed network links + tiny chamfer junction dots
    ctx.lineWidth = 1;
    for (const lk of links) {
      const pts = lk.path.pts;
      ctx.strokeStyle = linkCol;
      ctx.beginPath();
      ctx.moveTo(pts[0].x, pts[0].y);
      for (let i = 1; i < pts.length; i++) ctx.lineTo(pts[i].x, pts[i].y);
      ctx.stroke();
      ctx.fillStyle = bendCol;
      for (let i = 1; i < pts.length - 1; i++) {
        ctx.fillRect(pts[i].x - 1.25, pts[i].y - 1.25, 2.5, 2.5);
      }
    }

    // Animate request/ACK packets gliding strictly along routed links
    for (const pk of packets) {
      const lk = links[pk.li];
      if (!lk || lk.path.total <= 1) continue;
      const headD = pk.forward ? pk.d : (lk.path.total - pk.d);
      const tailD = pk.forward ? (pk.d - pk.trail) : (lk.path.total - (pk.d - pk.trail));
      const head = samplePath(lk.path, headD);
      const tail = samplePath(lk.path, tailD);
      const g = ctx.createLinearGradient(tail.x, tail.y, head.x, head.y);
      if (pk.kind === 'em') {
        g.addColorStop(0, 'rgba(16,185,129,0)');
        g.addColorStop(1, dark ? 'rgba(52,211,153,0.75)' : 'rgba(5,150,105,0.55)');
      } else {
        g.addColorStop(0, 'rgba(59,130,246,0)');
        g.addColorStop(1, dark ? 'rgba(96,165,250,0.82)' : 'rgba(37,99,235,0.58)');
      }
      ctx.strokeStyle = g;
      ctx.lineWidth = 1.8;
      ctx.beginPath();
      ctx.moveTo(tail.x, tail.y);
      ctx.lineTo(head.x, head.y);
      ctx.stroke();

      ctx.fillStyle = pk.kind === 'em' ? emCol : accentCol;
      ctx.beginPath();
      ctx.arc(head.x, head.y, 2.2, 0, Math.PI * 2);
      ctx.fill();

      if (animate) {
        pk.d += pk.speed;
        if (pk.d >= lk.path.total) {
          const arrived = pk.forward ? lk.b : lk.a;
          nodes[arrived].ripple = 1;
          nodes[arrived].rCol = pk.kind;
          const nextOpts = adjLinks(arrived);
          const filtered = nextOpts.length > 1 ? nextOpts.filter(idx => idx !== pk.li) : nextOpts;
          const nextLi = filtered[Math.floor(Math.random() * filtered.length)];
          const nl = links[nextLi];
          pk.li = nextLi;
          pk.forward = nl.a === arrived;
          pk.d = 0;
          pk.kind = (nodes[pk.forward ? nl.b : nl.a].t === 'db' || nodes[arrived].t === 'db') ? 'em' : (Math.random() < 0.3 ? 'em' : 'co');
        }
      }
    }

    // Draw nodes on top of links & packet trails
    for (const n of nodes) {
      drawNode(n, strokeCol, fillCol, accentCol, emCol, lblCol);
      if (animate && n.ripple > 0) {
        n.ripple = Math.max(0, n.ripple - 0.022);
      }
    }
  }

  function tick(){
    if (!document.hidden) drawTopology(true);
    requestAnimationFrame(tick);
  }

  function applyTheme(t){
    root.setAttribute('data-theme', t);
    tIco.innerHTML = t === 'dark' ? sunSvg : moonSvg;
    tLbl.textContent = t === 'dark' ? 'Light' : 'Dark';
    localStorage.setItem('nls-www-theme', t);
    drawTopology(false);
  }
  initTopology();
  applyTheme(localStorage.getItem('nls-www-theme') || 'dark');
  if (reduced) { drawTopology(false); } else if (ctx) { requestAnimationFrame(tick); }
  window.addEventListener('resize', () => { initTopology(); drawTopology(false); });
  document.getElementById('themeBtn').onclick = () => applyTheme(root.getAttribute('data-theme') === 'dark' ? 'light' : 'dark');

  const grid = document.getElementById('grid');
  const gBtn = document.getElementById('gridBtn');
  const lBtn = document.getElementById('listBtn');
  function setView(v){
    if(!grid) return;
    grid.classList.toggle('list', v === 'list');
    gBtn.classList.toggle('active', v !== 'list');
    lBtn.classList.toggle('active', v === 'list');
    localStorage.setItem('nls-www-view', v);
  }
  setView(localStorage.getItem('nls-www-view') || 'grid');
  gBtn.onclick = () => setView('grid');
  lBtn.onclick = () => setView('list');

  const q = document.getElementById('q');
  const pill = document.getElementById('countPill');
  if (q && grid) {
    const cards = Array.from(grid.querySelectorAll('.site'));
    q.addEventListener('input', () => {
      const term = q.value.trim().toLowerCase();
      let shown = 0;
      for (const el of cards) {
        const ok = !term || el.dataset.name.includes(term);
        el.style.display = ok ? '' : 'none';
        if (ok) shown++;
      }
      pill.textContent = shown;
    });
    document.addEventListener('keydown', (e) => {
      if (e.key === '/' && document.activeElement !== q) {
        e.preventDefault();
        q.focus();
      }
    });
  }
})();
</script>
</body>
</html>
"##
}

pub fn write_default_index_php(profile: &Profile, force: bool) -> Result<PathBuf, String> {
    let www = Path::new(&profile.document_root);
    fs::create_dir_all(www).map_err(|e| format!("Failed creating www dir: {e}"))?;
    let idx = www.join("index.php");
    if idx.is_file() && !force {
        // Auto-upgrade our own earlier NeoLocalServer index.php templates without clobbering user files.
        let existing = fs::read_to_string(&idx).unwrap_or_default();
        let is_legacy_v1 = existing.contains("background:#071311")
            && existing.contains("NeoLocalServer — Localhost");
        let is_legacy_v2 = existing.contains("NeoLocalServer — Local Development Dashboard")
            && existing.contains("nls_detect_stack")
            && !existing.contains("NeoLocalServer Dashboard v2.4");
        if !is_legacy_v1 && !is_legacy_v2 {
            return Ok(idx);
        }
    }
    atomic_write(&idx, default_index_php_template().as_bytes())?;
    Ok(idx)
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

    if !www.join("index.html").is_file() {
        let _ = write_default_index_php(profile, false);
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
    #[serde(default = "default_true")]
    pub start_all_on_launch: bool,
    #[serde(default)]
    pub auto_backup_hours: u32,
    #[serde(default = "default_true")]
    pub auto_check_updates: bool,
    #[serde(default)]
    pub last_seen_version: Option<String>,
    #[serde(default)]
    pub setup_wizard_completed: bool,
    #[serde(default)]
    pub dismiss_laragon_banner: bool,
    #[serde(default)]
    pub config_version: u32,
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
            start_all_on_launch: true,
            auto_backup_hours: 0,
            auto_check_updates: true,
            last_seen_version: None,
            setup_wizard_completed: false,
            dismiss_laragon_banner: false,
            config_version: 2,
        }
    }
}

impl AppConfig {
    pub fn config_path() -> PathBuf {
        neo_data_dir().join("config.json")
    }

    pub fn load() -> Self {
        let primary_path = Self::config_path();
        let mut cfg = if primary_path.is_file() {
            fs::read_to_string(&primary_path)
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
        // One-time v1 -> v2 config upgrade: enable auto-start on launch and turn off uninstalled optional services.
        if cfg.config_version < 2 {
            cfg.start_all_on_launch = true;
            for prof in &mut cfg.profiles {
                let bin = Path::new(&prof.root_dir).join("bin");
                for opt in ["memcached", "mailpit"] {
                    let has_bin = bin.join(opt).is_dir()
                        && fs::read_dir(bin.join(opt))
                            .ok()
                            .map(|mut r| r.next().is_some())
                            .unwrap_or(false);
                    if !has_bin {
                        if let Some(svc) = prof.services.get_mut(opt) {
                            svc.enabled = false;
                        }
                    }
                }
            }
            cfg.config_version = 2;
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

/// Built-in styled Directory Listing handler (`etc/autoindex/index.php`) used by Apache & Nginx
/// whenever a local site folder has no `index.php` or `index.html`.
pub fn default_autoindex_php_template() -> &'static str {
    r##"<?php
// NeoLocalServer AutoIndex v1
declare(strict_types=1);

$docRootRaw = $_SERVER['DOCUMENT_ROOT'] ?? '';
$docRoot = $docRootRaw !== '' ? realpath($docRootRaw) : false;
$reqUri = $_SERVER['REQUEST_URI'] ?? '/';
$reqPathRaw = parse_url($reqUri, PHP_URL_PATH);
$reqPath = rawurldecode(is_string($reqPathRaw) && $reqPathRaw !== '' ? $reqPathRaw : '/');
if (str_contains($reqPath, "\0")) {
    http_response_code(400);
    exit('Bad request');
}

if ($docRoot === false || !is_dir($docRoot)) {
    http_response_code(404);
    exit('Document root not found.');
}

$relClean = trim(str_replace('\\', '/', $reqPath), '/');
$candidate = $relClean === '' ? $docRoot : $docRoot . DIRECTORY_SEPARATOR . str_replace('/', DIRECTORY_SEPARATOR, $relClean);
$target = realpath($candidate);

$docRootCmp = rtrim(strtolower($docRoot), '\\/') . DIRECTORY_SEPARATOR;
$targetCmp = $target !== false ? rtrim(strtolower($target), '\\/') . DIRECTORY_SEPARATOR : '';
if ($target === false || !is_dir($target) || ($targetCmp !== $docRootCmp && !str_starts_with($targetCmp, $docRootCmp))) {
    http_response_code(403);
    exit('Access denied.');
}

$host = htmlspecialchars($_SERVER['HTTP_HOST'] ?? 'localhost', ENT_QUOTES, 'UTF-8');
$scheme = (!empty($_SERVER['HTTPS']) && $_SERVER['HTTPS'] !== 'off') ? 'https' : 'http';
$urlPrefix = $relClean === '' ? '/' : '/' . implode('/', array_map('rawurlencode', explode('/', $relClean))) . '/';
$segments = $relClean === '' ? [] : explode('/', $relClean);

$entries = [];
$dh = @opendir($target);
if ($dh !== false) {
    while (($item = readdir($dh)) !== false) {
        if ($item === '.' || $item === '..') {
            continue;
        }
        $full = $target . DIRECTORY_SEPARATOR . $item;
        $isDir = is_dir($full);
        $size = $isDir ? -1 : (@filesize($full) ?: 0);
        $mtime = @filemtime($full) ?: 0;
        $ext = $isDir ? '' : strtolower(pathinfo($item, PATHINFO_EXTENSION));
        $entries[] = [
            'name' => $item,
            'is_dir' => $isDir,
            'size' => $size,
            'mtime' => $mtime,
            'ext' => $ext,
            'href' => $urlPrefix . rawurlencode($item) . ($isDir ? '/' : ''),
        ];
    }
    closedir($dh);
}

usort($entries, static function (array $a, array $b): int {
    if ($a['is_dir'] !== $b['is_dir']) {
        return $a['is_dir'] ? -1 : 1;
    }
    return strcasecmp($a['name'], $b['name']);
});

$dirCount = count(array_filter($entries, static fn(array $e): bool => $e['is_dir']));
$fileCount = count($entries) - $dirCount;
$parentHref = null;
if ($relClean !== '') {
    $parentParts = explode('/', $relClean);
    array_pop($parentParts);
    $parentHref = empty($parentParts)
        ? '/'
        : '/' . implode('/', array_map('rawurlencode', $parentParts)) . '/';
}

function nls_fmt_size(int $bytes): string {
    if ($bytes < 0) return '—';
    if ($bytes < 1024) return $bytes . ' B';
    if ($bytes < 1048576) return number_format($bytes / 1024, 1) . ' KB';
    if ($bytes < 1073741824) return number_format($bytes / 1048576, 1) . ' MB';
    return number_format($bytes / 1073741824, 2) . ' GB';
}

function nls_icon_kind(array $e): string {
    if ($e['is_dir']) return 'folder';
    return match ($e['ext']) {
        'php', 'phtml' => 'php',
        'html', 'htm', 'svg', 'xml' => 'code',
        'css', 'scss', 'sass', 'less' => 'style',
        'js', 'mjs', 'cjs', 'ts', 'tsx', 'jsx' => 'js',
        'json', 'yaml', 'yml', 'toml', 'ini', 'env' => 'config',
        'sql', 'sqlite', 'db' => 'db',
        'zip', 'rar', '7z', 'tar', 'gz' => 'archive',
        'png', 'jpg', 'jpeg', 'gif', 'webp', 'ico', 'avif' => 'image',
        'md', 'txt', 'log', 'pdf' => 'doc',
        default => 'file',
    };
}

function nls_icon_svg(string $kind): string {
    return match ($kind) {
        'folder' => '<svg viewBox="0 0 24 24" fill="currentColor" stroke="none"><path d="M3 6.5A2.5 2.5 0 0 1 5.5 4h4.1c.66 0 1.3.26 1.77.73l1.36 1.36c.19.19.44.3.7.3H18.5A2.5 2.5 0 0 1 21 8.89V17.5a2.5 2.5 0 0 1-2.5 2.5h-13A2.5 2.5 0 0 1 3 17.5v-11Z"/></svg>',
        'archive' => '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9"><rect x="3" y="4" width="18" height="4" rx="1"/><path d="M5 8v10a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V8"/><path d="M10 12h4"/></svg>',
        'image' => '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9"><rect x="3" y="3" width="18" height="18" rx="3"/><circle cx="9" cy="9" r="2"/><path d="m21 15-4.5-4.5L6 21"/></svg>',
        'db' => '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9"><ellipse cx="12" cy="5" rx="8" ry="3"/><path d="M4 5v14c0 1.66 3.58 3 8 3s8-1.34 8-3V5"/><path d="M4 12c0 1.66 3.58 3 8 3s8-1.34 8-3"/></svg>',
        'php', 'code', 'js', 'style', 'config' => '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9"><polyline points="8 7 3 12 8 17"/><polyline points="16 7 21 12 16 17"/><line x1="14" y1="4" x2="10" y2="20"/></svg>',
        'doc' => '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9"><path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z"/><polyline points="14 2 14 8 20 8"/><line x1="8" y1="13" x2="16" y2="13"/><line x1="8" y1="17" x2="13" y2="17"/></svg>',
        default => '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9"><path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z"/><polyline points="14 2 14 8 20 8"/></svg>',
    };
}
?><!doctype html>
<html lang="en" data-theme="dark">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title><?= $host ?> — Index of /<?= htmlspecialchars($relClean, ENT_QUOTES, 'UTF-8') ?></title>
<style>
  :root{
    --bg:#090c14;--card:#111726;--elev:#161e31;--border:rgba(148,163,184,.14);
    --fg:#f1f5f9;--muted:#94a3b8;--accent:#3b82f6;--accent-soft:rgba(59,130,246,.14);
    --folder:#60a5fa;--php:#a78bfa;--archive:#fbbf24;--image:#34d399;--db:#22d3ee;--js:#facc15;
    --row-hover:rgba(59,130,246,.08);--shadow:0 12px 36px rgba(0,0,0,.35);
  }
  [data-theme="light"]{
    --bg:#f4f7fb;--card:#ffffff;--elev:#f8fafc;--border:rgba(15,23,42,.1);
    --fg:#0f172a;--muted:#64748b;--accent:#2563eb;--accent-soft:rgba(37,99,235,.1);
    --folder:#2563eb;--php:#7c3aed;--archive:#d97706;--image:#059669;--db:#0891b2;--js:#ca8a04;
    --row-hover:rgba(37,99,235,.06);--shadow:0 10px 28px rgba(15,23,42,.08);
  }
  *{box-sizing:border-box}
  body{
    margin:0;min-height:100vh;color:var(--fg);
    font-family:Inter,'Segoe UI',system-ui,-apple-system,sans-serif;
    background:radial-gradient(850px 380px at 85% -10%, rgba(59,130,246,.14), transparent 62%), var(--bg);
    padding:28px 20px 56px;transition:background .2s,color .2s;
  }
  .wrap{max-width:1040px;margin:0 auto}
  .top{display:flex;align-items:center;justify-content:space-between;gap:14px;flex-wrap:wrap;margin-bottom:18px}
  .brand{display:flex;align-items:center;gap:12px;min-width:0}
  .logo{width:38px;height:38px;border-radius:10px;background:var(--accent-soft);border:1px solid rgba(59,130,246,.35);display:grid;place-items:center;color:var(--accent);font-weight:800;font-size:16px;flex-shrink:0}
  .crumb{display:flex;align-items:center;flex-wrap:wrap;gap:6px;font-size:18px;font-weight:700;letter-spacing:-.02em}
  .crumb a{color:var(--fg);text-decoration:none;padding:2px 6px;border-radius:6px;transition:background .15s}
  .crumb a:hover{background:var(--accent-soft);color:var(--accent)}
  .crumb .sep{color:var(--muted);font-weight:400}
  .meta{font-size:12px;color:var(--muted);margin-top:2px;padding-left:6px;font-family:'JetBrains Mono',Consolas,monospace}
  .controls{display:flex;align-items:center;gap:8px}
  .search{
    background:var(--card);border:1px solid var(--border);color:var(--fg);border-radius:9px;
    padding:8px 12px;font-size:13px;width:230px;outline:none;transition:border-color .15s,box-shadow .15s;
  }
  .search:focus{border-color:var(--accent);box-shadow:0 0 0 3px var(--accent-soft)}
  .btn{
    background:var(--card);border:1px solid var(--border);color:var(--fg);border-radius:9px;
    padding:8px 12px;font-size:12.5px;font-weight:600;cursor:pointer;transition:all .15s;
  }
  .btn:hover{border-color:var(--accent);background:var(--accent-soft);color:var(--accent)}
  .panel{background:var(--card);border:1px solid var(--border);border-radius:14px;overflow:hidden;box-shadow:var(--shadow)}
  table{width:100%;border-collapse:collapse}
  th{
    text-align:left;padding:11px 16px;font-size:11px;font-weight:700;letter-spacing:.06em;text-transform:uppercase;
    color:var(--muted);background:var(--elev);border-bottom:1px solid var(--border);cursor:pointer;user-select:none;
  }
  th:hover{color:var(--accent)}
  th.num,td.num{text-align:right;white-space:nowrap}
  td{padding:11px 16px;border-bottom:1px solid var(--border);font-size:13.5px}
  tr:last-child td{border-bottom:none}
  tbody tr{transition:background .12s,transform .12s}
  tbody tr:hover{background:var(--row-hover)}
  .name-cell{display:flex;align-items:center;gap:11px;min-width:0}
  .name-cell a{color:var(--fg);text-decoration:none;font-weight:500;word-break:break-word;transition:color .12s}
  tbody tr:hover .name-cell a{color:var(--accent)}
  .ico{width:28px;height:28px;border-radius:7px;display:grid;place-items:center;flex-shrink:0;background:var(--elev);border:1px solid var(--border);color:var(--muted)}
  .ico svg{width:15px;height:15px}
  .ico.folder{color:var(--folder);background:rgba(59,130,246,.12);border-color:rgba(59,130,246,.28)}
  .ico.php{color:var(--php);background:rgba(167,139,250,.12);border-color:rgba(167,139,250,.28)}
  .ico.archive{color:var(--archive);background:rgba(251,191,36,.12);border-color:rgba(251,191,36,.28)}
  .ico.image{color:var(--image);background:rgba(52,211,153,.12);border-color:rgba(52,211,153,.28)}
  .ico.db{color:var(--db);background:rgba(34,211,238,.12);border-color:rgba(34,211,238,.28)}
  .ico.js{color:var(--js);background:rgba(250,204,21,.12);border-color:rgba(250,204,21,.28)}
  .badge{font-size:10.5px;padding:2px 7px;border-radius:6px;background:var(--elev);border:1px solid var(--border);color:var(--muted);font-family:'JetBrains Mono',Consolas,monospace;text-transform:uppercase}
  .mono{font-family:'JetBrains Mono',Consolas,monospace;font-size:12px;color:var(--muted)}
  .empty{padding:42px 20px;text-align:center;color:var(--muted);font-size:13.5px}
  .foot{display:flex;align-items:center;justify-content:space-between;flex-wrap:wrap;gap:8px;margin-top:14px;font-size:11.5px;color:var(--muted);padding:0 4px}
  @media(max-width:640px){.hide-sm{display:none}.search{width:160px}}
</style>
</head>
<body>
<div class="wrap">
  <div class="top">
    <div class="brand">
      <div class="logo">N</div>
      <div>
        <div class="crumb">
          <a href="/"><?= $host ?></a>
          <?php
            $acc = '';
            foreach ($segments as $seg) {
                $acc .= '/' . rawurlencode($seg);
                echo '<span class="sep">/</span><a href="' . htmlspecialchars($acc . '/', ENT_QUOTES, 'UTF-8') . '">' . htmlspecialchars($seg, ENT_QUOTES, 'UTF-8') . '</a>';
            }
          ?>
        </div>
        <div class="meta"><?= $dirCount ?> folder(s) • <?= $fileCount ?> file(s) • <?= htmlspecialchars($scheme, ENT_QUOTES, 'UTF-8') ?></div>
      </div>
    </div>
    <div class="controls">
      <input class="search" id="q" type="search" placeholder="Filter files… ( / )" autocomplete="off">
      <button class="btn" id="themeBtn" type="button">Theme</button>
    </div>
  </div>

  <div class="panel">
    <table id="tbl">
      <thead>
        <tr>
          <th data-col="name">Name</th>
          <th class="hide-sm" data-col="type" style="width:92px">Type</th>
          <th class="num" data-col="size" style="width:110px">Size</th>
          <th class="num hide-sm" data-col="mtime" style="width:168px">Modified</th>
        </tr>
      </thead>
      <tbody id="tbody">
        <?php if ($parentHref !== null): ?>
        <tr data-parent="1">
          <td colspan="4">
            <div class="name-cell">
              <div class="ico folder">↑</div>
              <a href="<?= htmlspecialchars($parentHref, ENT_QUOTES, 'UTF-8') ?>">Parent Directory</a>
            </div>
          </td>
        </tr>
        <?php endif; ?>
        <?php if (empty($entries)): ?>
        <tr><td colspan="4" class="empty">This folder is empty.</td></tr>
        <?php else: foreach ($entries as $e):
          $kind = nls_icon_kind($e);
          $label = $e['is_dir'] ? 'DIR' : ($e['ext'] !== '' ? strtoupper($e['ext']) : 'FILE');
          $mod = $e['mtime'] > 0 ? date('Y-m-d H:i', $e['mtime']) : '—';
        ?>
        <tr data-name="<?= htmlspecialchars(strtolower($e['name']), ENT_QUOTES, 'UTF-8') ?>"
            data-type="<?= $e['is_dir'] ? '0' : '1' ?>"
            data-size="<?= $e['size'] ?>"
            data-mtime="<?= $e['mtime'] ?>">
          <td>
            <div class="name-cell">
              <div class="ico <?= $kind ?>"><?= nls_icon_svg($kind) ?></div>
              <a href="<?= htmlspecialchars($e['href'], ENT_QUOTES, 'UTF-8') ?>"><?= htmlspecialchars($e['name'], ENT_QUOTES, 'UTF-8') ?><?= $e['is_dir'] ? '/' : '' ?></a>
            </div>
          </td>
          <td class="hide-sm"><span class="badge"><?= htmlspecialchars($label, ENT_QUOTES, 'UTF-8') ?></span></td>
          <td class="num mono"><?= nls_fmt_size($e['size']) ?></td>
          <td class="num mono hide-sm"><?= $mod ?></td>
        </tr>
        <?php endforeach; endif; ?>
      </tbody>
    </table>
  </div>

  <div class="foot">
    <span>Served by <strong>NeoLocalServer</strong> • Styled Auto-Index</span>
    <span>PHP <?= htmlspecialchars(PHP_VERSION, ENT_QUOTES, 'UTF-8') ?></span>
  </div>
</div>
<script>
(function(){
  const root = document.documentElement;
  const saved = localStorage.getItem('nls_dir_theme');
  if (saved) root.setAttribute('data-theme', saved);
  document.getElementById('themeBtn').addEventListener('click', () => {
    const next = root.getAttribute('data-theme') === 'light' ? 'dark' : 'light';
    root.setAttribute('data-theme', next);
    localStorage.setItem('nls_dir_theme', next);
  });
  const q = document.getElementById('q');
  const tbody = document.getElementById('tbody');
  document.addEventListener('keydown', (e) => {
    if (e.key === '/' && document.activeElement !== q) { e.preventDefault(); q.focus(); }
  });
  q.addEventListener('input', () => {
    const term = q.value.trim().toLowerCase();
    for (const tr of tbody.querySelectorAll('tr[data-name]')) {
      tr.style.display = !term || tr.dataset.name.includes(term) ? '' : 'none';
    }
  });
  let sortCol = 'name', asc = true;
  document.querySelectorAll('th[data-col]').forEach(th => {
    th.addEventListener('click', () => {
      const col = th.dataset.col;
      if (sortCol === col) asc = !asc; else { sortCol = col; asc = true; }
      const rows = Array.from(tbody.querySelectorAll('tr[data-name]'));
      rows.sort((a, b) => {
        if (col === 'name' || col === 'type') {
          if (a.dataset.type !== b.dataset.type) return a.dataset.type < b.dataset.type ? -1 : 1;
          const cmp = a.dataset.name.localeCompare(b.dataset.name);
          return asc ? cmp : -cmp;
        }
        const av = Number(a.dataset[col] || 0), bv = Number(b.dataset[col] || 0);
        return asc ? av - bv : bv - av;
      });
      rows.forEach(r => tbody.appendChild(r));
    });
  });
})();
</script>
</body>
</html>
"##
}

pub fn ensure_autoindex_script_in(dir: &Path) -> Result<PathBuf, String> {
    fs::create_dir_all(dir)
        .map_err(|e| format!("Failed to create autoindex dir {}: {e}", dir.display()))?;
    let path = dir.join("index.php");
    let tpl = default_autoindex_php_template();
    let needs_write = match fs::read_to_string(&path) {
        Ok(existing) => !existing.contains("NeoLocalServer AutoIndex v1"),
        Err(_) => true,
    };
    if needs_write {
        atomic_write(&path, tpl.as_bytes())?;
    }
    Ok(path)
}

pub fn ensure_autoindex_script() -> Result<PathBuf, String> {
    ensure_autoindex_script_in(&neo_data_dir().join("autoindex"))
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
    fn writes_autoindex_script_with_containment_and_themes() {
        let dir = std::env::temp_dir().join(format!("nls_autoidx_{}", uuid::Uuid::new_v4()));
        let path = ensure_autoindex_script_in(&dir).unwrap();
        let php = fs::read_to_string(&path).unwrap();
        assert!(php.contains("NeoLocalServer AutoIndex v1"));
        assert!(php.contains("realpath"));
        assert!(php.contains("str_starts_with($targetCmp, $docRootCmp)"));
        assert!(php.contains("data-theme=\"light\""));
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

    #[test]
    fn dismiss_laragon_banner_defaults_false_and_persists() {
        let legacy_json = r#"{"active_profile_id":"default","profiles":[]}"#;
        let parsed: AppConfig = serde_json::from_str(legacy_json).unwrap();
        assert!(!parsed.dismiss_laragon_banner);

        let mut cfg = AppConfig::default();
        assert!(!cfg.dismiss_laragon_banner);
        cfg.dismiss_laragon_banner = true;
        let roundtrip: AppConfig =
            serde_json::from_str(&serde_json::to_string(&cfg).unwrap()).unwrap();
        assert!(roundtrip.dismiss_laragon_banner);
    }

    #[test]
    fn default_config_starts_with_single_clean_profile() {
        let cfg = AppConfig::default();
        assert_eq!(cfg.profiles.len(), 1);
        assert_eq!(cfg.profiles[0].id, "default");
        assert_eq!(cfg.profiles[0].name, "NeoLocalServer");
    }

    #[test]
    fn index_php_v23_includes_network_topology_favicon_proxy_and_safe_upgrade() {
        let tpl = default_index_php_template();
        assert!(tpl.contains("NeoLocalServer Dashboard v2.4"));
        assert!(tpl.contains("srvBg"));
        assert!(tpl.contains("initTopology"));
        assert!(tpl.contains("nls_find_favicon"));
        assert!(tpl.contains("$_GET['favicon']"));
        assert!(tpl.contains("realpath"));
        assert!(!tpl.contains("orb-a"));
        assert!(!tpl.contains("bg-grid"));

        let dir = std::env::temp_dir().join(format!("nls_idx_upg_{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        let mut prof = Profile::default_standalone();
        prof.document_root = dir.to_string_lossy().into_owned();

        // Upgrades our own v2.2 template automatically
        fs::write(
            dir.join("index.php"),
            "// NeoLocalServer Dashboard v2.2\n<title>NeoLocalServer — Local Development Dashboard</title><?php function nls_detect_stack($d){}",
        )
        .unwrap();
        write_default_index_php(&prof, false).unwrap();
        let upgraded = fs::read_to_string(dir.join("index.php")).unwrap();
        assert!(upgraded.contains("NeoLocalServer Dashboard v2.4"));
        assert!(upgraded.contains("glob($rootUp . '/bin/phpmyadmin*'"));
        assert!(upgraded.contains("$isLanIp"));

        // Never overwrites user-authored index.php
        fs::write(dir.join("index.php"), "<?php echo 'custom user page';").unwrap();
        write_default_index_php(&prof, false).unwrap();
        assert_eq!(
            fs::read_to_string(dir.join("index.php")).unwrap(),
            "<?php echo 'custom user page';"
        );

        let _ = fs::remove_dir_all(&dir);
    }
}
