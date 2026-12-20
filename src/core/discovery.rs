use crate::config::{ActiveVersions, Profile};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuntimeEntry {
    pub category: String,
    pub folder_name: String,
    pub version: String,
    pub path: String,
    pub executable: String,
    /// For PHP: true = Thread Safe (mod_php compatible), false = NTS (FastCGI/Nginx)
    pub thread_safe: Option<bool>,
    /// For MySQL category: "mariadb" or "mysql"
    pub engine: Option<String>,
    pub has_ini: bool,
    pub has_xdebug: bool,
    pub is_active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscoveredTool {
    pub id: String,
    pub name: String,
    pub path: String,
    pub kind: String, // "exe" | "web"
    pub url_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DiscoveryResult {
    pub root_dir: String,
    pub bin_dir: String,
    pub apache: Vec<RuntimeEntry>,
    pub nginx: Vec<RuntimeEntry>,
    pub php: Vec<RuntimeEntry>,
    pub mysql: Vec<RuntimeEntry>,
    pub redis: Vec<RuntimeEntry>,
    pub memcached: Vec<RuntimeEntry>,
    pub mailpit: Vec<RuntimeEntry>,
    pub postgresql: Vec<RuntimeEntry>,
    pub mongodb: Vec<RuntimeEntry>,
    pub nodejs: Vec<RuntimeEntry>,
    pub python: Vec<RuntimeEntry>,
    pub phpmyadmin: Vec<RuntimeEntry>,
    pub tools: Vec<DiscoveredTool>,
}

fn extract_version(folder_name: &str) -> String {
    let re = Regex::new(r"(\d+\.\d+(?:\.\d+)?)").unwrap();
    re.find(folder_name)
        .map(|m| m.as_str().to_string())
        .unwrap_or_else(|| folder_name.to_string())
}

fn list_subdirs(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut out: Vec<PathBuf> = entries
        .flatten()
        .filter_map(|e| {
            let p = e.path();
            if p.is_dir() {
                Some(p)
            } else {
                None
            }
        })
        .collect();
    out.sort_by(|a, b| a.file_name().cmp(&b.file_name()));
    out
}

fn find_exe_recursive_shallow(dir: &Path, target_names: &[&str]) -> Option<PathBuf> {
    for name in target_names {
        let p = dir.join(name);
        if p.is_file() {
            return Some(p);
        }
        let bin_p = dir.join("bin").join(name);
        if bin_p.is_file() {
            return Some(bin_p);
        }
    }
    None
}

fn folder_name(p: &Path) -> String {
    p.file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("")
        .to_string()
}

pub fn discover_all(root: &Path, active: &ActiveVersions) -> DiscoveryResult {
    discover_all_with_pma(root, active, &None)
}

fn detect_phpmyadmin_version(dir: &Path, fallback: &str) -> String {
    if let Ok(raw) = fs::read_to_string(dir.join("package.json")) {
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&raw) {
            if let Some(ver) = v.get("version").and_then(|x| x.as_str()) {
                if !ver.trim().is_empty() {
                    return ver.trim().to_string();
                }
            }
        }
    }
    for rel in ["libraries/classes/Version.php", "src/Version.php"] {
        if let Ok(raw) = fs::read_to_string(dir.join(rel)) {
            let re = Regex::new(r"VERSION\s*=\s*'([^']+)'").unwrap();
            if let Some(cap) = re.captures(&raw) {
                return cap[1].to_string();
            }
        }
    }
    extract_version(fallback)
}

pub fn discover_all_with_pma(
    root: &Path,
    active: &ActiveVersions,
    active_pma: &Option<String>,
) -> DiscoveryResult {
    let bin = root.join("bin");
    let mut res = DiscoveryResult {
        root_dir: root.to_string_lossy().into_owned(),
        bin_dir: bin.to_string_lossy().into_owned(),
        ..Default::default()
    };

    // Apache
    for d in list_subdirs(&bin.join("apache")) {
        if let Some(exe) = find_exe_recursive_shallow(&d, &["httpd.exe"]) {
            let fnm = folder_name(&d);
            res.apache.push(RuntimeEntry {
                category: "apache".into(),
                version: extract_version(&fnm),
                is_active: active.apache.as_deref() == Some(fnm.as_str()),
                folder_name: fnm,
                path: d.to_string_lossy().into_owned(),
                executable: exe.to_string_lossy().into_owned(),
                thread_safe: None,
                engine: Some("apache".into()),
                has_ini: d.join("conf").join("httpd.conf").exists(),
                has_xdebug: false,
            });
        }
    }

    // Nginx
    for d in list_subdirs(&bin.join("nginx")) {
        if let Some(exe) = find_exe_recursive_shallow(&d, &["nginx.exe"]) {
            let fnm = folder_name(&d);
            res.nginx.push(RuntimeEntry {
                category: "nginx".into(),
                version: extract_version(&fnm),
                is_active: active.nginx.as_deref() == Some(fnm.as_str()),
                folder_name: fnm,
                path: d.to_string_lossy().into_owned(),
                executable: exe.to_string_lossy().into_owned(),
                thread_safe: None,
                engine: Some("nginx".into()),
                has_ini: d.join("conf").join("nginx.conf").exists(),
                has_xdebug: false,
            });
        }
    }

    // PHP (TS vs NTS detection via php8apache2_4.dll / php7apache2_4.dll)
    for d in list_subdirs(&bin.join("php")) {
        if let Some(exe) = find_exe_recursive_shallow(&d, &["php.exe"]) {
            let fnm = folder_name(&d);
            let is_ts = d.join("php8apache2_4.dll").is_file()
                || d.join("php7apache2_4.dll").is_file();
            let has_xdebug = d.join("ext").join("php_xdebug.dll").is_file()
                || fs::read_dir(d.join("ext"))
                    .ok()
                    .map(|rd| {
                        rd.flatten().any(|f| {
                            f.file_name()
                                .to_string_lossy()
                                .to_ascii_lowercase()
                                .contains("xdebug")
                        })
                    })
                    .unwrap_or(false);
            res.php.push(RuntimeEntry {
                category: "php".into(),
                version: extract_version(&fnm),
                is_active: active.php.as_deref() == Some(fnm.as_str()),
                folder_name: fnm,
                path: d.to_string_lossy().into_owned(),
                executable: exe.to_string_lossy().into_owned(),
                thread_safe: Some(is_ts),
                engine: Some(if is_ts { "TS" } else { "NTS" }.into()),
                has_ini: d.join("php.ini").is_file(),
                has_xdebug,
            });
        }
    }

    // MySQL / MariaDB
    for d in list_subdirs(&bin.join("mysql")) {
        let lower = folder_name(&d).to_ascii_lowercase();
        let (exe_opt, engine) = if let Some(e) = find_exe_recursive_shallow(&d, &["mariadbd.exe"]) {
            (Some(e), "mariadb")
        } else if let Some(e) = find_exe_recursive_shallow(&d, &["mysqld.exe"]) {
            let eng = if lower.contains("mariadb") {
                "mariadb"
            } else {
                "mysql"
            };
            (Some(e), eng)
        } else {
            (None, "mysql")
        };
        if let Some(exe) = exe_opt {
            let fnm = folder_name(&d);
            res.mysql.push(RuntimeEntry {
                category: "mysql".into(),
                version: extract_version(&fnm),
                is_active: active.mysql.as_deref() == Some(fnm.as_str()),
                folder_name: fnm,
                path: d.to_string_lossy().into_owned(),
                executable: exe.to_string_lossy().into_owned(),
                thread_safe: None,
                engine: Some(engine.into()),
                has_ini: d.join("my.ini").is_file(),
                has_xdebug: false,
            });
        }
    }

    // Redis
    for d in list_subdirs(&bin.join("redis")) {
        if let Some(exe) = find_exe_recursive_shallow(&d, &["redis-server.exe"]) {
            let fnm = folder_name(&d);
            res.redis.push(RuntimeEntry {
                category: "redis".into(),
                version: extract_version(&fnm),
                is_active: active.redis.as_deref() == Some(fnm.as_str()),
                folder_name: fnm,
                path: d.to_string_lossy().into_owned(),
                executable: exe.to_string_lossy().into_owned(),
                thread_safe: None,
                engine: Some("redis".into()),
                has_ini: d.join("redis.windows.conf").is_file() || d.join("redis.conf").is_file(),
                has_xdebug: false,
            });
        }
    }

    // Memcached
    for d in list_subdirs(&bin.join("memcached")) {
        if let Some(exe) = find_exe_recursive_shallow(&d, &["memcached.exe"]) {
            let fnm = folder_name(&d);
            res.memcached.push(RuntimeEntry {
                category: "memcached".into(),
                version: extract_version(&fnm),
                is_active: active.memcached.as_deref() == Some(fnm.as_str()),
                folder_name: fnm,
                path: d.to_string_lossy().into_owned(),
                executable: exe.to_string_lossy().into_owned(),
                thread_safe: None,
                engine: Some("memcached".into()),
                has_ini: false,
                has_xdebug: false,
            });
        }
    }

    // Mailpit
    for d in list_subdirs(&bin.join("mailpit")) {
        if let Some(exe) = find_exe_recursive_shallow(&d, &["mailpit.exe"]) {
            let fnm = folder_name(&d);
            res.mailpit.push(RuntimeEntry {
                category: "mailpit".into(),
                version: extract_version(&fnm),
                is_active: active.mailpit.as_deref() == Some(fnm.as_str()),
                folder_name: fnm,
                path: d.to_string_lossy().into_owned(),
                executable: exe.to_string_lossy().into_owned(),
                thread_safe: None,
                engine: Some("mailpit".into()),
                has_ini: false,
                has_xdebug: false,
            });
        }
    }

    // PostgreSQL
    for d in list_subdirs(&bin.join("postgresql")) {
        if let Some(exe) = find_exe_recursive_shallow(&d, &["pg_ctl.exe", "postgres.exe"]) {
            let fnm = folder_name(&d);
            res.postgresql.push(RuntimeEntry {
                category: "postgresql".into(),
                version: extract_version(&fnm),
                is_active: active.postgresql.as_deref() == Some(fnm.as_str()),
                folder_name: fnm,
                path: d.to_string_lossy().into_owned(),
                executable: exe.to_string_lossy().into_owned(),
                thread_safe: None,
                engine: Some("postgresql".into()),
                has_ini: false,
                has_xdebug: false,
            });
        }
    }

    // MongoDB
    for d in list_subdirs(&bin.join("mongodb")) {
        if let Some(exe) = find_exe_recursive_shallow(&d, &["mongod.exe"]) {
            let fnm = folder_name(&d);
            res.mongodb.push(RuntimeEntry {
                category: "mongodb".into(),
                version: extract_version(&fnm),
                is_active: active.mongodb.as_deref() == Some(fnm.as_str()),
                folder_name: fnm,
                path: d.to_string_lossy().into_owned(),
                executable: exe.to_string_lossy().into_owned(),
                thread_safe: None,
                engine: Some("mongodb".into()),
                has_ini: false,
                has_xdebug: false,
            });
        }
    }

    // Node.js
    for d in list_subdirs(&bin.join("nodejs")) {
        if let Some(exe) = find_exe_recursive_shallow(&d, &["node.exe"]) {
            let fnm = folder_name(&d);
            res.nodejs.push(RuntimeEntry {
                category: "nodejs".into(),
                version: extract_version(&fnm),
                is_active: active.nodejs.as_deref() == Some(fnm.as_str()),
                folder_name: fnm,
                path: d.to_string_lossy().into_owned(),
                executable: exe.to_string_lossy().into_owned(),
                thread_safe: None,
                engine: Some("node".into()),
                has_ini: false,
                has_xdebug: false,
            });
        }
    }

    // Python
    for d in list_subdirs(&bin.join("python")) {
        if let Some(exe) = find_exe_recursive_shallow(&d, &["python.exe"]) {
            let fnm = folder_name(&d);
            res.python.push(RuntimeEntry {
                category: "python".into(),
                version: extract_version(&fnm),
                is_active: active.python.as_deref() == Some(fnm.as_str()),
                folder_name: fnm,
                path: d.to_string_lossy().into_owned(),
                executable: exe.to_string_lossy().into_owned(),
                thread_safe: None,
                engine: Some("python".into()),
                has_ini: false,
                has_xdebug: false,
            });
        }
    }

    // phpMyAdmin (supports bin/phpmyadmin*, etc/apps/phpmyadmin* for Laragon, and subfolders with index.php)
    let mut pma_dirs: Vec<PathBuf> = Vec::new();
    for search_root in [bin.clone(), root.join("etc").join("apps")] {
        if let Ok(rd) = fs::read_dir(&search_root) {
            for e in rd.flatten() {
                let p = e.path();
                if !p.is_dir() {
                    continue;
                }
                let n = folder_name(&p).to_ascii_lowercase();
                if n.starts_with("phpmyadmin") {
                    if p.join("index.php").is_file() {
                        pma_dirs.push(p);
                    } else {
                        for sub in list_subdirs(&p) {
                            if sub.join("index.php").is_file() {
                                pma_dirs.push(sub);
                            }
                        }
                    }
                }
            }
        }
    }
    pma_dirs.sort_by(|a, b| a.cmp(b));
    pma_dirs.dedup();
    for d in pma_dirs {
        let fnm = folder_name(&d);
        let ver = detect_phpmyadmin_version(&d, &fnm);
        res.phpmyadmin.push(RuntimeEntry {
            category: "phpmyadmin".into(),
            version: ver,
            is_active: false,
            folder_name: fnm.clone(),
            path: d.to_string_lossy().into_owned(),
            executable: d.join("index.php").to_string_lossy().into_owned(),
            thread_safe: None,
            engine: Some("phpmyadmin".into()),
            has_ini: d.join("config.inc.php").is_file(),
            has_xdebug: false,
        });
    }
    // Guarantee strictly at most ONE phpMyAdmin entry is marked active (match exact path first,
    // slash- and case-insensitive, then fall back to folder name for legacy configs).
    if !res.phpmyadmin.is_empty() {
        let norm = |s: &str| s.replace('\\', "/").trim_end_matches('/').to_ascii_lowercase();
        let mut selected_idx = active_pma.as_deref().and_then(|sel| {
            let sel_norm = norm(sel);
            res.phpmyadmin
                .iter()
                .position(|p| norm(&p.path) == sel_norm)
                .or_else(|| {
                    res.phpmyadmin
                        .iter()
                        .position(|p| p.folder_name.eq_ignore_ascii_case(sel))
                })
        });
        if selected_idx.is_none() {
            selected_idx = Some(res.phpmyadmin.len() - 1);
        }
        if let Some(i) = selected_idx {
            res.phpmyadmin[i].is_active = true;
        }
    }

    // Tools
    let pma = bin.join("phpmyadmin");
    if pma.is_dir() {
        res.tools.push(DiscoveredTool {
            id: "phpmyadmin".into(),
            name: "phpMyAdmin".into(),
            path: pma.to_string_lossy().into_owned(),
            kind: "web".into(),
            url_path: Some("/phpmyadmin".into()),
        });
    }
    let pma6 = bin.join("phpmyadmin6");
    if pma6.is_dir() {
        res.tools.push(DiscoveredTool {
            id: "phpmyadmin6".into(),
            name: "phpMyAdmin 6".into(),
            path: pma6.to_string_lossy().into_owned(),
            kind: "web".into(),
            url_path: Some("/phpmyadmin6".into()),
        });
    }
    let heidi = bin.join("heidisql").join("heidisql.exe");
    if heidi.is_file() {
        res.tools.push(DiscoveredTool {
            id: "heidisql".into(),
            name: "HeidiSQL".into(),
            path: heidi.to_string_lossy().into_owned(),
            kind: "exe".into(),
            url_path: None,
        });
    }
    let npp = bin.join("notepad++").join("notepad++.exe");
    if npp.is_file() {
        res.tools.push(DiscoveredTool {
            id: "notepad++".into(),
            name: "Notepad++".into(),
            path: npp.to_string_lossy().into_owned(),
            kind: "exe".into(),
            url_path: None,
        });
    }
    let cmder = bin.join("cmder").join("Cmder.exe");
    if cmder.is_file() {
        res.tools.push(DiscoveredTool {
            id: "cmder".into(),
            name: "Cmder Terminal".into(),
            path: cmder.to_string_lossy().into_owned(),
            kind: "exe".into(),
            url_path: None,
        });
    }

    res
}

/// Parses numeric semver tuple for accurate sorting (e.g. 12.0.2 > 8.4.3, 8.4.5 > 8.3.37).
pub fn cmp_versions(a: &str, b: &str) -> std::cmp::Ordering {
    let parse = |s: &str| -> Vec<u32> {
        s.split('.')
            .filter_map(|part| part.parse::<u32>().ok())
            .collect()
    };
    let va = parse(a);
    let vb = parse(b);
    let max = va.len().max(vb.len());
    for i in 0..max {
        let pa = *va.get(i).unwrap_or(&0);
        let pb = *vb.get(i).unwrap_or(&0);
        if pa != pb {
            return pa.cmp(&pb);
        }
    }
    a.cmp(b)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuntimeGuidance {
    pub category: String,
    pub recommended_build: String,
    pub reason: String,
    pub official_url: String,
    pub official_label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SystemRecommendations {
    pub os_arch: String,
    pub vc_runtime: String,
    pub web_server_mode: String,
    pub guidance: Vec<RuntimeGuidance>,
}

fn detect_vc_runtime() -> String {
    #[cfg(windows)]
    {
        if let Ok(out) = crate::util::silent_cmd("reg")
            .args([
                "query",
                r"HKLM\SOFTWARE\Microsoft\VisualStudio\14.0\VC\Runtimes\X64",
                "/v",
                "Minor",
            ])
            .output()
        {
            let txt = String::from_utf8_lossy(&out.stdout);
            for line in txt.lines() {
                if line.contains("Minor") {
                    if let Some(hex) = line.split_whitespace().last() {
                        let minor = u32::from_str_radix(hex.trim_start_matches("0x"), 16)
                            .unwrap_or(0);
                        if minor >= 40 {
                            return format!("VC++ 14.{minor} x64 (VS17/VS18 ready)");
                        }
                        if minor >= 30 {
                            return format!("VC++ 14.{minor} x64 (VS16/VS17 ready)");
                        }
                        if minor > 0 {
                            return format!("VC++ 14.{minor} x64");
                        }
                    }
                }
            }
        }
        "Not detected — install VC++ Redistributable x64".into()
    }
    #[cfg(not(windows))]
    {
        "N/A".into()
    }
}

pub fn get_system_recommendations(profile: &Profile) -> SystemRecommendations {
    let arch = if cfg!(target_arch = "aarch64") {
        "ARM64"
    } else {
        "x64"
    };
    let vc = detect_vc_runtime();
    let nginx_on = profile.services.get("nginx").map(|s| s.enabled).unwrap_or(false);
    let apache_on = profile.services.get("apache").map(|s| s.enabled).unwrap_or(true);
    let disc = discover_all(Path::new(&profile.root_dir), &profile.active_versions);
    let active_php = disc
        .php
        .iter()
        .find(|p| p.is_active)
        .or_else(|| disc.php.last());
    let has_fcgid = Path::new(&profile.root_dir)
        .join("etc/apache2/modules/mod_fcgid.so")
        .is_file();

    let (php_build, php_reason, ws_mode) = if nginx_on && !apache_on {
        (
            format!("PHP 8.4/8.3 NTS ({arch}, VS17 Zip)"),
            "Nginx communicates via FastCGI (php-cgi.exe), so Non-Thread Safe (NTS) is faster and recommended.",
            "Nginx FastCGI",
        )
    } else if has_fcgid || active_php.map(|p| p.thread_safe == Some(false)).unwrap_or(false) {
        (
            format!("PHP 8.4/8.3 NTS ({arch}, VS17 Zip) or TS"),
            "Apache mod_fcgid is available so NTS builds run smoothly with per-site PHP version switching.",
            "Apache mod_fcgid (NTS)",
        )
    } else {
        (
            format!("PHP 8.4/8.3 Thread Safe (TS, {arch}, VS17 Zip)"),
            "Apache mod_php requires Thread Safe (TS) PHP builds containing php8apache2_4.dll.",
            "Apache mod_php (TS)",
        )
    };

    let guidance = vec![
        RuntimeGuidance {
            category: "php".into(),
            recommended_build: php_build,
            reason: php_reason.into(),
            official_url: "https://windows.php.net/download/".into(),
            official_label: "windows.php.net".into(),
        },
        RuntimeGuidance {
            category: "apache".into(),
            recommended_build: format!("Apache 2.4 Win64 VS17/VS18 ({arch})"),
            reason: format!("Matched to {vc}. Extract the Apache24 folder into bin/apache/<name>."),
            official_url: "https://www.apachelounge.com/download/".into(),
            official_label: "apachelounge.com".into(),
        },
        RuntimeGuidance {
            category: "nginx".into(),
            recommended_build: "Nginx Stable Windows (.zip)".into(),
            reason: "Pairs with PHP NTS via FastCGI on 127.0.0.1:9000.".into(),
            official_url: "https://nginx.org/en/download.html".into(),
            official_label: "nginx.org".into(),
        },
        RuntimeGuidance {
            category: "mysql".into(),
            recommended_build: "MariaDB 11.4 LTS / 12.x WinX64 ZIP (Default)".into(),
            reason: "NeoLocalServer defaults to MariaDB for speed and Laragon compatibility. MySQL 8.4 ZIP is also supported.".into(),
            official_url: "https://mariadb.org/download/".into(),
            official_label: "mariadb.org".into(),
        },
        RuntimeGuidance {
            category: "redis".into(),
            recommended_build: "Redis Windows x64 ZIP".into(),
            reason: "Fast in-memory cache and queue backend on port 6379.".into(),
            official_url: "https://github.com/tporadowski/redis/releases".into(),
            official_label: "Redis for Windows".into(),
        },
        RuntimeGuidance {
            category: "memcached".into(),
            recommended_build: "Memcached Win64 MinGW".into(),
            reason: "Lightweight object cache listening on port 11211.".into(),
            official_url: "https://memcached.org/downloads".into(),
            official_label: "memcached.org".into(),
        },
        RuntimeGuidance {
            category: "mailpit".into(),
            recommended_build: "Mailpit windows-amd64.zip".into(),
            reason: "Modern local SMTP catcher with instant web UI at localhost:8025.".into(),
            official_url: "https://github.com/axllent/mailpit/releases".into(),
            official_label: "GitHub Releases".into(),
        },
        RuntimeGuidance {
            category: "postgresql".into(),
            recommended_build: "PostgreSQL 17 WinX64 Binaries (.zip)".into(),
            reason: "Portable EnterpriseDB binaries archive listening on port 5432 with auto initdb on first start.".into(),
            official_url: "https://www.enterprisedb.com/download-postgresql-binaries".into(),
            official_label: "enterprisedb.com".into(),
        },
        RuntimeGuidance {
            category: "mongodb".into(),
            recommended_build: "MongoDB 8.0 Community WinX64 (.zip)".into(),
            reason: "Portable NoSQL document database listening on port 27017 with managed data/mongodb storage.".into(),
            official_url: "https://www.mongodb.com/try/download/community".into(),
            official_label: "mongodb.com".into(),
        },
        RuntimeGuidance {
            category: "nodejs".into(),
            recommended_build: "Node.js 22 LTS Windows (.zip x64)".into(),
            reason: "For Vite, Tailwind, Next.js and frontend build pipelines.".into(),
            official_url: "https://nodejs.org/en/download".into(),
            official_label: "nodejs.org".into(),
        },
        RuntimeGuidance {
            category: "python".into(),
            recommended_build: "Python 3.13 Embeddable / Standard x64".into(),
            reason: "Ready in integrated terminal PATH.".into(),
            official_url: "https://www.python.org/downloads/windows/".into(),
            official_label: "python.org".into(),
        },
    ];

    SystemRecommendations {
        os_arch: arch.into(),
        vc_runtime: vc,
        web_server_mode: ws_mode.into(),
        guidance,
    }
}

/// Fills missing active versions in a profile using discovered binaries.
/// Prefers newest version semantically, and ALWAYS defaults `mysql` to **MariaDB** when available.
pub fn auto_select_defaults(profile: &mut Profile, disc: &DiscoveryResult) {
    let pick_newest = |items: &[RuntimeEntry]| -> Option<String> {
        items
            .iter()
            .max_by(|a, b| cmp_versions(&a.version, &b.version))
            .map(|r| r.folder_name.clone())
    };
    let pick_newest_mariadb_first = |items: &[RuntimeEntry]| -> Option<String> {
        items
            .iter()
            .filter(|r| r.engine.as_deref() == Some("mariadb"))
            .max_by(|a, b| cmp_versions(&a.version, &b.version))
            .or_else(|| {
                items
                    .iter()
                    .max_by(|a, b| cmp_versions(&a.version, &b.version))
            })
            .map(|r| r.folder_name.clone())
    };
    let valid_or_pick = |cur: &mut Option<String>, items: &[RuntimeEntry], is_mysql: bool| {
        let valid = cur
            .as_deref()
            .map(|c| items.iter().any(|r| r.folder_name == c))
            .unwrap_or(false);
        if !valid {
            *cur = if is_mysql {
                pick_newest_mariadb_first(items)
            } else {
                pick_newest(items)
            };
        }
    };

    valid_or_pick(&mut profile.active_versions.apache, &disc.apache, false);
    valid_or_pick(&mut profile.active_versions.nginx, &disc.nginx, false);
    valid_or_pick(&mut profile.active_versions.php, &disc.php, false);
    valid_or_pick(&mut profile.active_versions.mysql, &disc.mysql, true);
    valid_or_pick(&mut profile.active_versions.redis, &disc.redis, false);
    valid_or_pick(&mut profile.active_versions.memcached, &disc.memcached, false);
    valid_or_pick(&mut profile.active_versions.mailpit, &disc.mailpit, false);
    valid_or_pick(&mut profile.active_versions.postgresql, &disc.postgresql, false);
    valid_or_pick(&mut profile.active_versions.mongodb, &disc.mongodb, false);
    valid_or_pick(&mut profile.active_versions.nodejs, &disc.nodejs, false);
    valid_or_pick(&mut profile.active_versions.python, &disc.python, false);
    let pma_valid = profile
        .active_phpmyadmin
        .as_deref()
        .map(|c| {
            let cn = c.replace('\\', "/").trim_end_matches('/').to_ascii_lowercase();
            disc.phpmyadmin.iter().any(|r| {
                r.path.replace('\\', "/").trim_end_matches('/').to_ascii_lowercase() == cn
                    || r.folder_name.eq_ignore_ascii_case(c)
            })
        })
        .unwrap_or(false);
    if !pma_valid {
        profile.active_phpmyadmin = disc
            .phpmyadmin
            .iter()
            .max_by(|a, b| cmp_versions(&a.version, &b.version))
            .map(|r| r.path.clone());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_active_phpmyadmin_when_duplicate_folder_names() {
        let root = std::env::temp_dir().join(format!("nls_pma_dup_{}", uuid::Uuid::new_v4()));
        for rel in [
            "bin/phpmyadmin/index.php",
            "etc/apps/phpmyadmin/index.php",
            "etc/apps/phpmyadmin6/index.php",
        ] {
            let p = root.join(rel);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, b"<?php").unwrap();
        }
        // Legacy folder-name selector must still activate strictly 1 entry
        let disc_legacy = discover_all_with_pma(
            &root,
            &ActiveVersions::default(),
            &Some("phpmyadmin".to_string()),
        );
        assert_eq!(disc_legacy.phpmyadmin.len(), 3);
        assert_eq!(
            disc_legacy.phpmyadmin.iter().filter(|p| p.is_active).count(),
            1
        );

        // Full-path selector (even with mixed slashes, e.g. from MCP) activates the exact copy requested
        let target_slash = root.join("etc/apps/phpmyadmin").to_string_lossy().into_owned();
        let target_win = root.join("etc").join("apps").join("phpmyadmin").to_string_lossy().into_owned();
        let disc_exact =
            discover_all_with_pma(&root, &ActiveVersions::default(), &Some(target_slash));
        assert_eq!(
            disc_exact.phpmyadmin.iter().filter(|p| p.is_active).count(),
            1
        );
        assert_eq!(
            disc_exact
                .phpmyadmin
                .iter()
                .find(|p| p.is_active)
                .map(|p| p.path.as_str()),
            Some(target_win.as_str())
        );

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn discovers_mock_laragon_bin_tree() {
        let root = std::env::temp_dir().join(format!("nls_disc_test_{}", uuid::Uuid::new_v4()));
        let create = |rel: &str| {
            let p = root.join(rel);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, b"stub").unwrap();
        };
        create("bin/apache/httpd-2.4.62-win64/bin/httpd.exe");
        create("bin/nginx/nginx-1.27.3/nginx.exe");
        create("bin/php/php-8.3.16-Win32/php.exe");
        create("bin/php/php-8.3.16-Win32/php8apache2_4.dll");
        create("bin/php/php-8.4.5-nts/php.exe");
        create("bin/php/php-8.4.5-nts/ext/php_xdebug.dll");
        create("bin/mysql/mariadb-12.0.2-winx64/bin/mariadbd.exe");
        create("bin/mysql/mysql-8.4.3-winx64/bin/mysqld.exe");
        create("etc/apps/phpmyadmin/index.php");

        let disc = discover_all(&root, &ActiveVersions::default());
        assert_eq!(disc.apache.len(), 1);
        assert_eq!(disc.apache[0].version, "2.4.62");
        assert_eq!(disc.nginx.len(), 1);
        assert_eq!(disc.php.len(), 2);
        assert_eq!(disc.phpmyadmin.len(), 1);
        assert_eq!(disc.phpmyadmin[0].folder_name, "phpmyadmin");
        let ts = disc.php.iter().find(|p| p.folder_name.contains("8.3.16")).unwrap();
        let nts = disc.php.iter().find(|p| p.folder_name.contains("8.4.5")).unwrap();
        assert_eq!(ts.thread_safe, Some(true));
        assert_eq!(nts.thread_safe, Some(false));
        assert!(nts.has_xdebug);
        assert_eq!(disc.mysql.len(), 2);
        assert!(disc.mysql.iter().any(|m| m.engine.as_deref() == Some("mariadb")));
        assert!(disc.mysql.iter().any(|m| m.engine.as_deref() == Some("mysql")));

        // Verify MariaDB is selected by default over MySQL even when alphabetically earlier
        let mut p = Profile::default_standalone();
        auto_select_defaults(&mut p, &disc);
        assert_eq!(p.active_versions.mysql.as_deref(), Some("mariadb-12.0.2-winx64"));
        assert_eq!(p.active_versions.php.as_deref(), Some("php-8.4.5-nts"));

        let _ = fs::remove_dir_all(&root);
    }
}
