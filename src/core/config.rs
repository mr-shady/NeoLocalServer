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

/// Built-in sleek Obsidian Cobalt / Light-mode localhost dashboard template (`www/index.php`).
pub fn default_index_php_template() -> &'static str {
    r##"<?php
if (isset($_GET['info'])) {
    phpinfo();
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
function nls_detect_stack(string $dir): string {
    if (file_exists($dir . '/artisan')) return 'Laravel';
    if (file_exists($dir . '/wp-config.php') || file_exists($dir . '/wp-login.php')) return 'WordPress';
    if (file_exists($dir . '/composer.json')) return 'PHP';
    if (file_exists($dir . '/package.json')) return 'Node';
    return 'Site';
}
?><!doctype html>
<html lang="en" data-theme="dark">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>NeoLocalServer — Local Development Dashboard</title>
<style>
  :root{
    --bg:#090c14;--bg2:#0e1422;--card:#111726;--card-hover:#151d30;
    --border:rgba(148,163,184,.12);--border-hover:rgba(59,130,246,.45);
    --fg:#f1f5f9;--muted:#94a3b8;--accent:#3b82f6;--accent-soft:rgba(59,130,246,.14);
    --shadow:0 8px 30px rgba(0,0,0,.35);
  }
  [data-theme="light"]{
    --bg:#f4f7fb;--bg2:#ffffff;--card:#ffffff;--card-hover:#f8fafc;
    --border:rgba(15,23,42,.09);--border-hover:rgba(37,99,235,.45);
    --fg:#0f172a;--muted:#64748b;--accent:#2563eb;--accent-soft:rgba(37,99,235,.10);
    --shadow:0 8px 24px rgba(15,23,42,.06);
  }
  *{box-sizing:border-box}
  body{
    margin:0;min-height:100vh;font-family:Inter,'Segoe UI',system-ui,-apple-system,sans-serif;
    background:radial-gradient(900px 420px at 80% -10%, rgba(59,130,246,.14), transparent 60%), var(--bg);
    color:var(--fg);padding:32px 24px 56px;transition:background .2s,color .2s;
  }
  .wrap{max-width:1200px;margin:0 auto}
  .topbar{display:flex;flex-wrap:wrap;justify-content:space-between;align-items:center;gap:16px;margin-bottom:24px}
  .brand{display:flex;align-items:center;gap:14px}
  .logo{
    width:44px;height:44px;border-radius:12px;background:linear-gradient(145deg,#131b2e,#0b101d);
    border:1px solid rgba(148,163,184,.22);display:grid;place-items:center;box-shadow:var(--shadow);flex-shrink:0;
  }
  h1{margin:0;font-size:21px;font-weight:700;letter-spacing:-.02em}
  .sub{margin:3px 0 0;font-size:12.5px;color:var(--muted)}
  .sub code{font-family:ui-monospace,Consolas,monospace;color:var(--fg);opacity:.85}
  .controls{display:flex;flex-wrap:wrap;align-items:center;gap:10px}
  .search{
    display:flex;align-items:center;gap:8px;background:var(--card);border:1px solid var(--border);
    border-radius:11px;padding:0 12px;height:38px;min-width:250px;transition:border-color .15s,box-shadow .15s;
  }
  .search:focus-within{border-color:var(--accent);box-shadow:0 0 0 3px var(--accent-soft)}
  .search input{background:none;border:none;outline:none;color:var(--fg);font-size:13px;width:100%}
  .search kbd{font-size:11px;color:var(--muted);border:1px solid var(--border);border-radius:5px;padding:1px 5px;font-family:ui-monospace,monospace}
  .btn{
    display:inline-flex;align-items:center;gap:7px;height:38px;padding:0 14px;border-radius:11px;
    background:var(--card);border:1px solid var(--border);color:var(--fg);font-size:12.5px;font-weight:600;
    text-decoration:none;cursor:pointer;transition:all .15s ease;
  }
  .btn:hover{border-color:var(--border-hover);background:var(--card-hover);transform:translateY(-1px)}
  .btn-primary{background:var(--accent);border-color:var(--accent);color:#fff}
  .btn-primary:hover{filter:brightness(1.08);background:var(--accent)}
  .stats{display:grid;grid-template-columns:repeat(6,minmax(0,1fr));gap:12px;margin-bottom:28px}
  @media(max-width:1024px){.stats{grid-template-columns:repeat(3,minmax(0,1fr))}}
  @media(max-width:600px){.stats{grid-template-columns:repeat(2,minmax(0,1fr))}}
  .stat{
    background:var(--card);border:1px solid var(--border);border-radius:14px;padding:14px 16px;
    display:flex;align-items:center;justify-content:space-between;gap:10px;
  }
  .stat label{display:block;font-size:11px;color:var(--muted);margin-top:2px}
  .stat strong{display:block;font-size:15px;font-weight:700;font-family:ui-monospace,Consolas,monospace;color:var(--fg);white-space:nowrap;overflow:hidden;text-overflow:ellipsis;max-width:130px}
  .stat-ico{width:34px;height:34px;border-radius:10px;display:grid;place-items:center;flex-shrink:0;font-size:14px}
  .sec-head{display:flex;align-items:center;justify-content:space-between;margin-bottom:14px}
  .sec-title{display:flex;align-items:center;gap:9px;font-size:14px;font-weight:700}
  .pill{font-size:11.5px;font-weight:600;padding:2px 9px;border-radius:999px;background:var(--accent-soft);color:var(--accent)}
  .view-toggle{display:inline-flex;background:var(--card);border:1px solid var(--border);border-radius:10px;padding:3px;gap:2px}
  .view-toggle button{
    border:none;background:transparent;color:var(--muted);width:30px;height:28px;border-radius:7px;
    display:grid;place-items:center;cursor:pointer;transition:.15s;
  }
  .view-toggle button.active{background:var(--accent);color:#fff}
  .grid{display:grid;grid-template-columns:repeat(auto-fill,minmax(235px,1fr));gap:12px}
  .grid.list{grid-template-columns:1fr}
  .site{
    display:flex;align-items:center;gap:13px;padding:14px 15px;background:var(--card);
    border:1px solid var(--border);border-radius:14px;color:inherit;text-decoration:none;
    transition:border-color .15s,transform .15s,background .15s,box-shadow .15s;cursor:pointer;
  }
  .site:hover{border-color:var(--border-hover);background:var(--card-hover);transform:translateY(-2px);box-shadow:var(--shadow)}
  .av{
    width:40px;height:40px;border-radius:11px;display:grid;place-items:center;
    font-weight:800;font-size:16px;flex-shrink:0;border:1px solid transparent;
  }
  .meta{min-width:0;flex:1}
  .meta-row{display:flex;align-items:center;gap:7px}
  .meta b{display:block;font-size:14px;font-weight:650;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
  .tag{font-size:10px;font-weight:600;padding:1.5px 6px;border-radius:6px;background:var(--accent-soft);color:var(--accent);flex-shrink:0}
  .meta span{display:block;margin-top:2px;font-family:ui-monospace,Consolas,monospace;font-size:12px;color:var(--muted);white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
  .empty{padding:44px 24px;text-align:center;border:1px dashed var(--border);border-radius:16px;color:var(--muted);font-size:13.5px;background:var(--card)}
  .tools-bar{margin-top:30px;padding-top:20px;border-top:1px solid var(--border);display:flex;flex-wrap:wrap;justify-content:space-between;align-items:center;gap:12px;font-size:12px;color:var(--muted)}
  .tools-links{display:flex;flex-wrap:wrap;gap:8px}
</style>
</head>
<body>
<div class="wrap">
  <header class="topbar">
    <div class="brand">
      <div class="logo" aria-hidden="true">
        <svg width="26" height="26" viewBox="0 0 64 64" fill="none">
          <path d="M21 19 L43 45" stroke="#3b82f6" stroke-width="6.5" stroke-linecap="round"/>
          <rect x="13" y="14" width="11" height="36" rx="4" fill="#e2e8f0"/>
          <rect x="40" y="14" width="11" height="36" rx="4" fill="#cbd5e1"/>
        </svg>
      </div>
      <div>
        <h1>NeoLocalServer</h1>
        <p class="sub">Local Development Dashboard • <code><?= htmlspecialchars(__DIR__) ?></code></p>
      </div>
    </div>
    <div class="controls">
      <label class="search">
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" style="color:var(--muted)"><circle cx="11" cy="11" r="8"/><path d="m21 21-4.3-4.3"/></svg>
        <input id="q" type="search" placeholder="Search projects..." autocomplete="off">
        <kbd>/</kbd>
      </label>
      <?php
        $rootUp = dirname(__DIR__);
        $hasPma = is_file($rootUp . '/bin/phpmyadmin/index.php')
          || is_file($rootUp . '/etc/apps/phpmyadmin/index.php')
          || is_file($rootUp . '/etc/apps/phpmyadmin6/index.php');
      ?>
      <?php if ($hasPma): ?>
        <a class="btn btn-primary" href="/phpmyadmin/">phpMyAdmin</a>
      <?php else: ?>
        <span class="btn" style="opacity:.58;cursor:not-allowed" title="Install phpMyAdmin from NeoLocalServer → Runtimes">phpMyAdmin (Not installed)</span>
      <?php endif; ?>
      <a class="btn" href="?info=1" target="_blank">phpinfo()</a>
      <button class="btn" id="themeBtn" type="button" title="Toggle theme">Theme</button>
    </div>
  </header>

  <section class="stats">
    <div class="stat">
      <div><strong><?= htmlspecialchars(PHP_VERSION) ?></strong><label>PHP Version</label></div>
      <div class="stat-ico" style="background:rgba(99,102,241,.16);color:#818cf8">&lt;/&gt;</div>
    </div>
    <div class="stat">
      <div><strong><?= count($dirs) ?></strong><label>Projects</label></div>
      <div class="stat-ico" style="background:rgba(16,185,129,.16);color:#34d399">■</div>
    </div>
    <div class="stat">
      <div><strong title="<?= htmlspecialchars($serverRaw) ?>"><?= htmlspecialchars($serverShort) ?></strong><label>Web Server</label></div>
      <div class="stat-ico" style="background:rgba(245,158,11,.16);color:#fbbf24">⚡</div>
    </div>
    <div class="stat">
      <div><strong><?= $arch ?></strong><label>Architecture</label></div>
      <div class="stat-ico" style="background:rgba(59,130,246,.16);color:#60a5fa">CPU</div>
    </div>
    <div class="stat">
      <div><strong><?= htmlspecialchars($memLimit) ?></strong><label>PHP Memory</label></div>
      <div class="stat-ico" style="background:rgba(168,85,247,.16);color:#c084fc">MEM</div>
    </div>
    <div class="stat">
      <div><strong><?= htmlspecialchars($maxExecLabel) ?></strong><label>Max Execution</label></div>
      <div class="stat-ico" style="background:rgba(236,72,153,.16);color:#f472b6">⏱</div>
    </div>
  </section>

  <div class="sec-head">
    <div class="sec-title">
      <span>Local Projects</span>
      <span class="pill" id="countPill"><?= count($dirs) ?></span>
    </div>
    <div class="view-toggle" role="group" aria-label="Layout toggle">
      <button id="gridBtn" class="active" type="button" title="Grid View">⊞</button>
      <button id="listBtn" type="button" title="List View">☰</button>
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
        $c = $palette[crc32(strtolower($name)) % count($palette)];
        $stack = nls_detect_stack($d);
      ?>
        <a class="site" data-name="<?= htmlspecialchars(strtolower($name . ' ' . $host . ' ' . $stack)) ?>" href="<?= $scheme ?>://<?= htmlspecialchars($host) ?>">
          <div class="av" style="background:<?= $c['bg'] ?>;color:<?= $c['fg'] ?>;border-color:<?= $c['bd'] ?>"><?= htmlspecialchars($letter) ?></div>
          <div class="meta">
            <div class="meta-row">
              <b><?= htmlspecialchars($name) ?></b>
              <span class="tag"><?= $stack ?></span>
            </div>
            <span><?= htmlspecialchars($host) ?></span>
          </div>
        </a>
      <?php endforeach; ?>
    </div>
  <?php endif; ?>

  <footer class="tools-bar">
    <span>NeoLocalServer • Fast Rust Local Environment</span>
    <div class="tools-links">
      <a class="btn" style="height:30px;padding:0 11px;font-size:12px" href="/phpmyadmin">phpMyAdmin</a>
      <a class="btn" style="height:30px;padding:0 11px;font-size:12px" href="http://localhost:8025" target="_blank">Mailpit :8025</a>
      <a class="btn" style="height:30px;padding:0 11px;font-size:12px" href="?info=1" target="_blank">PHP Info</a>
    </div>
  </footer>
</div>
<script>
(function(){
  const root = document.documentElement;
  const savedTheme = localStorage.getItem('nls-www-theme') || 'dark';
  root.setAttribute('data-theme', savedTheme);
  document.getElementById('themeBtn').onclick = () => {
    const next = root.getAttribute('data-theme') === 'dark' ? 'light' : 'dark';
    root.setAttribute('data-theme', next);
    localStorage.setItem('nls-www-theme', next);
  };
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
        // Auto-upgrade our own legacy v1.0/v1.1 green index.php, while never clobbering user-authored files.
        let existing = fs::read_to_string(&idx).unwrap_or_default();
        let is_legacy_nls = existing.contains("background:#071311")
            && existing.contains("NeoLocalServer — Localhost");
        if !is_legacy_nls {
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
