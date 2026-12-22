use crate::config::Profile;
use crate::discovery::discover_all;
use crate::hosts::{default_hosts_path, read_hosts_file};
use crate::monitor::get_listening_port_map;
use crate::services::{
    find_active_runtime, generate_apache_config, generate_nginx_config, resolve_mysql_data_dir,
    test_apache_config, test_nginx_config,
};
use crate::ssl::get_ssl_status;
use crate::util::{atomic_write, silent_cmd};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogSource {
    pub id: String,
    pub label: String,
    pub path: String,
    pub exists: bool,
    pub size_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogEntry {
    pub id: String,
    pub timestamp: Option<String>,
    pub level: String, // "fatal" | "error" | "warning" | "notice" | "info"
    pub source: String,
    pub message: String,
    pub file: Option<String>,
    pub line: Option<u32>,
    pub stack_trace: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PhpExtension {
    pub name: String,
    pub dll: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct XdebugConfig {
    pub installed: bool,
    pub enabled: bool,
    pub mode: String,
    pub client_port: u16,
    pub start_with_request: String,
    pub output_dir: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PhpIniState {
    pub php_dir: String,
    pub ini_path: String,
    pub ini_exists: bool,
    pub settings: HashMap<String, String>,
    pub extensions: Vec<PhpExtension>,
    pub xdebug: XdebugConfig,
    #[serde(default)]
    pub ioncube_installed: bool,
    #[serde(default)]
    pub ioncube_enabled: bool,
    #[serde(default)]
    pub ioncube_dll: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiagnosticCheck {
    pub id: String,
    pub label: String,
    pub status: String, // "ok" | "warning" | "error"
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompatIssue {
    pub file: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompatReport {
    pub site_name: String,
    pub php_version: String,
    pub files_scanned: usize,
    pub issues: Vec<CompatIssue>,
}

pub fn list_log_sources(profile: &Profile) -> Vec<LogSource> {
    let disc = discover_all(Path::new(&profile.root_dir), &profile.active_versions);
    let etc_dir = profile.resolved_etc_dir();
    let mut sources = Vec::new();

    let push_source = |id: &str, label: &str, p: PathBuf, list: &mut Vec<LogSource>| {
        let meta = fs::metadata(&p).ok();
        list.push(LogSource {
            id: id.into(),
            label: label.into(),
            path: p.to_string_lossy().into_owned(),
            exists: meta.is_some(),
            size_bytes: meta.map(|m| m.len()).unwrap_or(0),
        });
    };

    // Apache logs (prefer NeoLocalServer managed, fallback to root/bin/apache/logs)
    let ap_managed = etc_dir.join("apache2/logs/error.log");
    let ap_alt = disc
        .apache
        .first()
        .map(|a| PathBuf::from(&a.path).join("logs/error.log"));
    let ap_log = if ap_managed.is_file() {
        ap_managed
    } else if let Some(ref alt) = ap_alt {
        if alt.is_file() {
            alt.clone()
        } else {
            ap_managed
        }
    } else {
        ap_managed
    };
    push_source("apache_error", "Apache Error Log", ap_log, &mut sources);

    // Nginx error log
    let ng_managed = etc_dir.join("nginx/logs/error.log");
    push_source("nginx_error", "Nginx Error Log", ng_managed, &mut sources);

    // PHP error log (check php.ini error_log or default tmp/php_errors.log)
    let mut php_log = PathBuf::from(&profile.root_dir).join("tmp/php_errors.log");
    if let Some(php_rt) = find_active_runtime(&disc.php, &profile.active_versions.php) {
        let ini = PathBuf::from(&php_rt.path).join("php.ini");
        if let Ok(raw) = fs::read_to_string(&ini) {
            for line in raw.lines() {
                let t = line.trim();
                if t.starts_with(';') {
                    continue;
                }
                if let Some((k, v)) = t.split_once('=') {
                    if k.trim().eq_ignore_ascii_case("error_log") {
                        let cleaned = v.trim().trim_matches('"').trim_matches('\'');
                        if !cleaned.is_empty() && !cleaned.eq_ignore_ascii_case("syslog") {
                            let cand = PathBuf::from(cleaned);
                            php_log = if cand.is_absolute() {
                                cand
                            } else {
                                PathBuf::from(&php_rt.path).join(cand)
                            };
                        }
                    }
                }
            }
        }
    }
    push_source("php_error", "PHP Error Log", php_log, &mut sources);

    // MySQL / MariaDB error log
    if let Some(my_rt) = find_active_runtime(&disc.mysql, &profile.active_versions.mysql) {
        let dd = resolve_mysql_data_dir(profile, my_rt);
        let mut err_file = dd.join("mysql-error.err");
        if !err_file.is_file() {
            if let Ok(rd) = fs::read_dir(&dd) {
                for e in rd.flatten() {
                    if e.path().extension().and_then(|x| x.to_str()) == Some("err") {
                        err_file = e.path();
                        break;
                    }
                }
            }
        }
        push_source("mysql_error", "MySQL / MariaDB Log", err_file, &mut sources);
    }

    sources
}

/// Efficiently reads the last `max_bytes` of a file to avoid loading huge logs into memory.
fn read_tail(path: &Path, max_bytes: u64, tail_lines: usize) -> String {
    let Ok(mut f) = fs::File::open(path) else {
        return String::new();
    };
    let len = f.metadata().map(|m| m.len()).unwrap_or(0);
    if len > max_bytes {
        let _ = f.seek(SeekFrom::Start(len - max_bytes));
    }
    let mut buf = Vec::new();
    let _ = f.read_to_end(&mut buf);
    let text = String::from_utf8_lossy(&buf);
    let lines: Vec<&str> = text.lines().collect();
    let start = lines.len().saturating_sub(tail_lines);
    lines[start..].join("\n")
}

/// Parses PHP, Apache, Nginx, and MySQL log text into structured entries with grouped stack traces.
pub fn parse_log_text(source_id: &str, text: &str) -> Vec<LogEntry> {
    let re_php = Regex::new(
        r"^\[([^\]]+)\]\s+PHP\s+(Fatal error|Parse error|Warning|Notice|Deprecated|Strict Standards|Recoverable fatal error):\s*(.+?)(?:\s+in\s+(.+?)\s+on\s+line\s+(\d+))?$",
    )
    .unwrap();
    let re_apache = Regex::new(r"^\[([^\]]+)\]\s+\[[^\]]*?(emerg|alert|crit|error|warn|notice|info|debug)[^\]]*\]\s*(?:\[pid[^\]]*\]\s*)?(.*)$").unwrap();
    let re_mysql = Regex::new(r"^(\d{4}-\d{2}-\d{2}[T\s]\d{2}:\d{2}:\d{2}[^\s]*)\s+\d*\s*\[(ERROR|Warning|Note|System)\]\s*(.*)$").unwrap();
    let re_stack = Regex::new(r"^(#\d+\s+|Stack trace:|thrown in\s+)").unwrap();

    let mut entries: Vec<LogEntry> = Vec::new();

    for (idx, line) in text.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if re_stack.is_match(trimmed) {
            if let Some(last) = entries.last_mut() {
                last.stack_trace.push(trimmed.to_string());
                continue;
            }
        }
        if let Some(cap) = re_php.captures(trimmed) {
            let kind = cap[2].to_ascii_lowercase();
            let level = if kind.contains("fatal") || kind.contains("parse") {
                "fatal"
            } else if kind.contains("warning") {
                "warning"
            } else {
                "notice"
            };
            entries.push(LogEntry {
                id: format!("{source_id}-{idx}"),
                timestamp: Some(cap[1].to_string()),
                level: level.into(),
                source: source_id.into(),
                message: format!("PHP {}: {}", &cap[2], &cap[3]),
                file: cap.get(4).map(|m| m.as_str().to_string()),
                line: cap.get(5).and_then(|m| m.as_str().parse().ok()),
                stack_trace: Vec::new(),
            });
            continue;
        }
        if let Some(cap) = re_apache.captures(trimmed) {
            let lv = cap[2].to_ascii_lowercase();
            let level = match lv.as_str() {
                "emerg" | "alert" | "crit" => "fatal",
                "error" => "error",
                "warn" => "warning",
                "notice" => "notice",
                _ => "info",
            };
            entries.push(LogEntry {
                id: format!("{source_id}-{idx}"),
                timestamp: Some(cap[1].to_string()),
                level: level.into(),
                source: source_id.into(),
                message: cap[3].to_string(),
                file: None,
                line: None,
                stack_trace: Vec::new(),
            });
            continue;
        }
        if let Some(cap) = re_mysql.captures(trimmed) {
            let lv = cap[2].to_ascii_lowercase();
            let level = match lv.as_str() {
                "error" => "error",
                "warning" => "warning",
                _ => "info",
            };
            entries.push(LogEntry {
                id: format!("{source_id}-{idx}"),
                timestamp: Some(cap[1].to_string()),
                level: level.into(),
                source: source_id.into(),
                message: cap[3].to_string(),
                file: None,
                line: None,
                stack_trace: Vec::new(),
            });
            continue;
        }

        let lower = trimmed.to_ascii_lowercase();
        let level = if lower.contains("fatal") {
            "fatal"
        } else if lower.contains("error") {
            "error"
        } else if lower.contains("warn") {
            "warning"
        } else {
            "info"
        };
        entries.push(LogEntry {
            id: format!("{source_id}-{idx}"),
            timestamp: None,
            level: level.into(),
            source: source_id.into(),
            message: trimmed.to_string(),
            file: None,
            line: None,
            stack_trace: Vec::new(),
        });
    }

    entries.reverse();
    entries
}

pub fn resolve_log_source_id(id: &str) -> &str {
    match id.trim().to_ascii_lowercase().as_str() {
        "apache" => "apache_error",
        "nginx" => "nginx_error",
        "php" => "php_error",
        "mysql" | "mariadb" => "mysql_error",
        _ => id,
    }
}

pub fn read_parsed_logs(profile: &Profile, source_id: &str, tail_lines: usize) -> Result<Vec<LogEntry>, String> {
    let resolved = resolve_log_source_id(source_id);
    let sources = list_log_sources(profile);
    let src = sources
        .into_iter()
        .find(|s| s.id == resolved)
        .ok_or_else(|| format!("Unknown log source: {source_id}"))?;
    if !src.exists {
        return Ok(Vec::new());
    }
    let text = read_tail(Path::new(&src.path), 512 * 1024, tail_lines.clamp(50, 2000));
    Ok(parse_log_text(resolved, &text))
}

pub fn clear_log_file(profile: &Profile, source_id: &str) -> Result<String, String> {
    let resolved = resolve_log_source_id(source_id);
    let sources = list_log_sources(profile);
    let src = sources
        .into_iter()
        .find(|s| s.id == resolved)
        .ok_or_else(|| format!("Unknown log source: {source_id}"))?;
    if Path::new(&src.path).is_file() {
        fs::write(&src.path, b"").map_err(|e| format!("Failed to clear log file: {e}"))?;
    }
    Ok(format!("Cleared {}.", src.label))
}

pub fn read_php_ini_state(php_dir: &Path) -> Result<PhpIniState, String> {
    let ini_path = php_dir.join("php.ini");
    let ini_content = fs::read_to_string(&ini_path).unwrap_or_default();
    let mut settings: HashMap<String, String> = HashMap::new();
    let tracked = [
        "memory_limit",
        "upload_max_filesize",
        "post_max_size",
        "max_execution_time",
        "display_errors",
        "error_reporting",
        "error_log",
        "date.timezone",
    ];
    let mut enabled_exts: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut xdebug_enabled = false;
    let mut ioncube_enabled = false;
    let mut xd_mode = "debug".to_string();
    let mut xd_port: u16 = 9003;
    let mut xd_start = "trigger".to_string();
    let mut xd_out = String::new();

    for line in ini_content.lines() {
        let t = line.trim();
        if t.is_empty() || t.starts_with(';') || t.starts_with('#') || t.starts_with('[') {
            continue;
        }
        let Some((k, v)) = t.split_once('=') else {
            continue;
        };
        let key = k.trim().to_ascii_lowercase();
        let val = v.trim().trim_matches('"').to_string();
        if key == "extension" {
            let norm = val
                .to_ascii_lowercase()
                .trim_start_matches("php_")
                .trim_end_matches(".dll")
                .to_string();
            enabled_exts.insert(norm);
        } else if key == "zend_extension" && val.to_ascii_lowercase().contains("xdebug") {
            xdebug_enabled = true;
        } else if key == "zend_extension" && val.to_ascii_lowercase().contains("ioncube") {
            ioncube_enabled = true;
        } else if key == "xdebug.mode" {
            xd_mode = val;
        } else if key == "xdebug.client_port" {
            xd_port = val.parse().unwrap_or(9003);
        } else if key == "xdebug.start_with_request" {
            xd_start = val;
        } else if key == "xdebug.output_dir" {
            xd_out = val;
        } else if tracked.contains(&key.as_str()) {
            settings.insert(key, val);
        }
    }

    let mut extensions = Vec::new();
    let mut xdebug_installed = false;
    let mut ioncube_installed = false;
    let mut ioncube_dll: Option<String> = None;
    if let Ok(rd) = fs::read_dir(php_dir.join("ext")) {
        for e in rd.flatten() {
            let dll = e.file_name().to_string_lossy().to_string();
            if !dll.to_ascii_lowercase().ends_with(".dll") {
                continue;
            }
            if dll.to_ascii_lowercase().contains("xdebug") {
                xdebug_installed = true;
                continue;
            }
            if dll.to_ascii_lowercase().contains("ioncube") {
                ioncube_installed = true;
                ioncube_dll = Some(dll);
                continue;
            }
            let name = dll
                .trim_start_matches("php_")
                .trim_start_matches("PHP_")
                .trim_end_matches(".dll")
                .trim_end_matches(".DLL")
                .to_string();
            let enabled = enabled_exts.contains(&name.to_ascii_lowercase());
            extensions.push(PhpExtension { name, dll, enabled });
        }
    }
    extensions.sort_by(|a, b| a.name.to_ascii_lowercase().cmp(&b.name.to_ascii_lowercase()));

    Ok(PhpIniState {
        php_dir: php_dir.to_string_lossy().into_owned(),
        ini_path: ini_path.to_string_lossy().into_owned(),
        ini_exists: ini_path.is_file(),
        settings,
        extensions,
        xdebug: XdebugConfig {
            installed: xdebug_installed,
            enabled: xdebug_enabled,
            mode: xd_mode,
            client_port: xd_port,
            start_with_request: xd_start,
            output_dir: xd_out,
        },
        ioncube_installed,
        ioncube_enabled,
        ioncube_dll,
    })
}

fn backup_ini(ini_path: &Path) {
    let bak = ini_path.with_extension("ini.nls.bak");
    if !bak.exists() && ini_path.is_file() {
        let _ = fs::copy(ini_path, bak);
    }
}

pub fn toggle_php_extension(php_dir: &Path, ext_name: &str, enabled: bool) -> Result<(), String> {
    let ini_path = php_dir.join("php.ini");
    let content = fs::read_to_string(&ini_path)
        .map_err(|e| format!("Failed to read php.ini: {e}"))?;
    backup_ini(&ini_path);
    let target = ext_name.trim().to_ascii_lowercase();
    let mut found = false;
    let mut out: Vec<String> = Vec::new();

    for line in content.lines() {
        let t = line.trim();
        let uncommented = t.trim_start_matches(';').trim();
        if let Some((k, v)) = uncommented.split_once('=') {
            if k.trim().eq_ignore_ascii_case("extension") {
                let norm = v
                    .trim()
                    .trim_matches('"')
                    .to_ascii_lowercase()
                    .trim_start_matches("php_")
                    .trim_end_matches(".dll")
                    .to_string();
                if norm == target {
                    if enabled && !found {
                        out.push(format!("extension={}", v.trim()));
                    } else {
                        out.push(format!(";extension={}", v.trim()));
                    }
                    found = true;
                    continue;
                }
            }
        }
        out.push(line.to_string());
    }
    if !found && enabled {
        out.push(format!("extension={ext_name}"));
    }
    atomic_write(&ini_path, out.join("\r\n").as_bytes())
}

pub fn update_php_settings(php_dir: &Path, updates: &HashMap<String, String>) -> Result<(), String> {
    let ini_path = php_dir.join("php.ini");
    let content = fs::read_to_string(&ini_path)
        .map_err(|e| format!("Failed to read php.ini: {e}"))?;
    backup_ini(&ini_path);
    let mut remaining = updates.clone();
    let mut out: Vec<String> = Vec::new();

    for line in content.lines() {
        let t = line.trim();
        if !t.starts_with(';') && !t.starts_with('#') && !t.starts_with('[') {
            if let Some((k, _)) = t.split_once('=') {
                let key = k.trim().to_ascii_lowercase();
                if let Some(new_val) = remaining.remove(&key) {
                    out.push(format!("{key} = {new_val}"));
                    continue;
                }
            }
        }
        out.push(line.to_string());
    }
    for (k, v) in remaining {
        out.push(format!("{k} = {v}"));
    }
    atomic_write(&ini_path, out.join("\r\n").as_bytes())
}

pub fn update_xdebug_config(php_dir: &Path, cfg: &XdebugConfig) -> Result<(), String> {
    let ini_path = php_dir.join("php.ini");
    if !ini_path.is_file() {
        let dev = php_dir.join("php.ini-development");
        let prod = php_dir.join("php.ini-production");
        if dev.is_file() {
            fs::copy(&dev, &ini_path).map_err(|e| format!("Failed creating php.ini: {e}"))?;
        } else if prod.is_file() {
            fs::copy(&prod, &ini_path).map_err(|e| format!("Failed creating php.ini: {e}"))?;
        } else {
            fs::write(&ini_path, b"[PHP]\r\n")
                .map_err(|e| format!("Failed creating php.ini: {e}"))?;
        }
    }
    let content = fs::read_to_string(&ini_path)
        .map_err(|e| format!("Failed to read php.ini: {e}"))?;
    backup_ini(&ini_path);

    let mut out: Vec<String> = Vec::new();
    let mut in_xd_block = false;
    for line in content.lines() {
        let t = line.trim();
        if t.eq_ignore_ascii_case("[xdebug]") {
            in_xd_block = true;
            continue;
        }
        if t.starts_with('[') && in_xd_block {
            in_xd_block = false;
        }
        if in_xd_block {
            continue;
        }
        let lower = t.to_ascii_lowercase();
        if lower.starts_with("zend_extension") && lower.contains("xdebug") {
            continue;
        }
        if lower.starts_with(";zend_extension") && lower.contains("xdebug") {
            continue;
        }
        if lower.starts_with("xdebug.") || lower.starts_with(";xdebug.") {
            continue;
        }
        out.push(line.to_string());
    }

    let ext_dir = php_dir.join("ext");
    let dll_target = if ext_dir.join("php_xdebug.dll").is_file() {
        Some(ext_dir.join("php_xdebug.dll"))
    } else {
        fs::read_dir(&ext_dir).ok().and_then(|rd| {
            rd.flatten().map(|e| e.path()).find(|p| {
                p.file_name()
                    .and_then(|n| n.to_str())
                    .map(|n| {
                        let low = n.to_ascii_lowercase();
                        low.contains("xdebug") && low.ends_with(".dll")
                    })
                    .unwrap_or(false)
            })
        })
    };
    let zend_val = dll_target
        .map(|p| format!("\"{}\"", crate::util::to_unix_slashes(&p)))
        .unwrap_or_else(|| "xdebug".into());

    let zend_line = if cfg.enabled {
        format!("zend_extension={zend_val}")
    } else {
        format!(";zend_extension={zend_val}")
    };
    out.push(String::new());
    out.push("[xdebug]".into());
    out.push(zend_line);
    out.push(format!("xdebug.mode={}", cfg.mode));
    out.push(format!("xdebug.client_port={}", cfg.client_port));
    out.push(format!("xdebug.start_with_request={}", cfg.start_with_request));
    if !cfg.output_dir.trim().is_empty() {
        out.push(format!("xdebug.output_dir=\"{}\"", cfg.output_dir.trim()));
    }
    atomic_write(&ini_path, out.join("\r\n").as_bytes())
}

/// Enables or disables ionCube Loader in `php.ini`. When enabling, inserts
/// `zend_extension = "<php_dir>\ext\<dll>"` right after `[PHP]` so ionCube loads
/// BEFORE opcache / Xdebug as required by the ionCube runtime.
pub fn set_ioncube_enabled(php_dir: &Path, dll_name: &str, enable: bool) -> Result<(), String> {
    let ini_path = php_dir.join("php.ini");
    if !ini_path.is_file() {
        let dev = php_dir.join("php.ini-development");
        let prod = php_dir.join("php.ini-production");
        if dev.is_file() {
            let _ = fs::copy(&dev, &ini_path);
        } else if prod.is_file() {
            let _ = fs::copy(&prod, &ini_path);
        } else {
            fs::write(&ini_path, "[PHP]\r\n")
                .map_err(|e| format!("Failed creating php.ini: {e}"))?;
        }
    }
    let content =
        fs::read_to_string(&ini_path).map_err(|e| format!("Failed to read php.ini: {e}"))?;
    backup_ini(&ini_path);

    let mut out: Vec<String> = content
        .lines()
        .filter(|line| {
            let low = line.trim().to_ascii_lowercase();
            !(low.contains("ioncube")
                && (low.starts_with("zend_extension") || low.starts_with(";zend_extension")))
        })
        .map(|s| s.to_string())
        .collect();

    if enable {
        let full_dll = php_dir.join("ext").join(dll_name);
        let directive = format!("zend_extension = \"{}\"", full_dll.display());
        if let Some(pos) = out.iter().position(|l| l.trim().eq_ignore_ascii_case("[PHP]")) {
            out.insert(pos + 1, directive);
        } else {
            out.insert(0, directive);
        }
    }
    atomic_write(&ini_path, out.join("\r\n").as_bytes())
}

pub fn run_health_diagnostics(profile: &Profile) -> Vec<DiagnosticCheck> {
    let mut checks = Vec::new();
    let disc = discover_all(Path::new(&profile.root_dir), &profile.active_versions);
    let port_map = get_listening_port_map();

    // 1. Active PHP binary
    if let Some(php_rt) = find_active_runtime(&disc.php, &profile.active_versions.php) {
        match silent_cmd(&php_rt.executable).arg("-v").output() {
            Ok(o) if o.status.success() => {
                let first = String::from_utf8_lossy(&o.stdout)
                    .lines()
                    .next()
                    .unwrap_or("")
                    .to_string();
                checks.push(DiagnosticCheck {
                    id: "php_bin".into(),
                    label: "Active PHP Binary".into(),
                    status: "ok".into(),
                    detail: first,
                });
            }
            Ok(o) => checks.push(DiagnosticCheck {
                id: "php_bin".into(),
                label: "Active PHP Binary".into(),
                status: "error".into(),
                detail: String::from_utf8_lossy(&o.stderr).trim().to_string(),
            }),
            Err(e) => checks.push(DiagnosticCheck {
                id: "php_bin".into(),
                label: "Active PHP Binary".into(),
                status: "error".into(),
                detail: e.to_string(),
            }),
        }
    } else {
        checks.push(DiagnosticCheck {
            id: "php_bin".into(),
            label: "Active PHP Binary".into(),
            status: "warning".into(),
            detail: "No PHP installation found in bin/php.".into(),
        });
    }

    // 2. Apache config syntax
    if let Some(ap) = find_active_runtime(&disc.apache, &profile.active_versions.apache) {
        let php = find_active_runtime(&disc.php, &profile.active_versions.php);
        match generate_apache_config(profile, ap, php)
            .and_then(|conf| test_apache_config(&ap.executable, &conf))
        {
            Ok(msg) => checks.push(DiagnosticCheck {
                id: "apache_syntax".into(),
                label: "Apache Config Syntax".into(),
                status: "ok".into(),
                detail: msg,
            }),
            Err(err) => checks.push(DiagnosticCheck {
                id: "apache_syntax".into(),
                label: "Apache Config Syntax".into(),
                status: "error".into(),
                detail: err,
            }),
        }
    }

    // 3. Nginx config syntax
    if let Some(ng) = find_active_runtime(&disc.nginx, &profile.active_versions.nginx) {
        match generate_nginx_config(profile, ng)
            .and_then(|conf| test_nginx_config(ng, &conf))
        {
            Ok(msg) => checks.push(DiagnosticCheck {
                id: "nginx_syntax".into(),
                label: "Nginx Config Syntax".into(),
                status: "ok".into(),
                detail: msg,
            }),
            Err(err) => checks.push(DiagnosticCheck {
                id: "nginx_syntax".into(),
                label: "Nginx Config Syntax".into(),
                status: "warning".into(),
                detail: err,
            }),
        }
    }

    // 4. SSL Root CA trust
    let ssl = get_ssl_status(&profile.resolved_ssl_dir());
    checks.push(DiagnosticCheck {
        id: "ssl_ca".into(),
        label: "Local HTTPS Root CA".into(),
        status: if ssl.ca_trusted {
            "ok".into()
        } else {
            "warning".into()
        },
        detail: if ssl.ca_trusted {
            "NeoLocalServer Local Root CA is trusted by Windows.".into()
        } else if ssl.ca_exists {
            "CA generated but not yet trusted. Click 'Trust Root CA' in Settings.".into()
        } else {
            "Root CA not generated yet.".into()
        },
    });

    // 5. Hosts file sync
    let sites = crate::sites::scan_sites(profile);
    if let Ok(hi) = read_hosts_file(&default_hosts_path()) {
        let missing = sites
            .iter()
            .filter(|s| !hi.managed_domains.contains(&s.domain))
            .count();
        checks.push(DiagnosticCheck {
            id: "hosts_sync".into(),
            label: "Windows Hosts Sync".into(),
            status: if missing == 0 {
                "ok".into()
            } else {
                "warning".into()
            },
            detail: if missing == 0 {
                format!("All {} site domain(s) synced.", sites.len())
            } else {
                format!("{missing} site domain(s) missing from NeoLocalServer hosts block.")
            },
        });
    }

    // 6. Configured ports overview
    let occupied: Vec<String> = profile
        .services
        .iter()
        .filter(|(_, c)| c.enabled)
        .filter_map(|(name, c)| {
            port_map
                .get(&c.port)
                .map(|(pid, _)| format!("{name}:{} (PID {pid})", c.port))
        })
        .collect();
    checks.push(DiagnosticCheck {
        id: "ports".into(),
        label: "Enabled Service Ports".into(),
        status: if occupied.is_empty() {
            "ok".into()
        } else {
            "warning".into()
        },
        detail: if occupied.is_empty() {
            "All enabled service ports are currently free.".into()
        } else {
            format!("In use: {}", occupied.join(", "))
        },
    });

    checks
}

/// Scans a site's PHP files using `php -l` with the chosen PHP version (OLS-style pre-upgrade check).
pub fn scan_php_compatibility(
    profile: &Profile,
    site_name: &str,
    php_folder: &str,
) -> Result<CompatReport, String> {
    let disc = discover_all(Path::new(&profile.root_dir), &profile.active_versions);
    let php_rt = disc
        .php
        .iter()
        .find(|p| p.folder_name == php_folder)
        .ok_or_else(|| format!("PHP version '{php_folder}' not found."))?;
    let site_dir = PathBuf::from(&profile.document_root).join(site_name);
    if !site_dir.is_dir() {
        return Err(format!("Site '{site_name}' not found."));
    }

    let mut files_scanned = 0usize;
    let mut issues = Vec::new();
    for entry in WalkDir::new(&site_dir)
        .max_depth(6)
        .into_iter()
        .filter_entry(|e| {
            let n = e.file_name().to_string_lossy();
            n != "vendor" && n != "node_modules" && n != ".git" && n != "cache"
        })
        .flatten()
    {
        if !entry.file_type().is_file() {
            continue;
        }
        if entry.path().extension().and_then(|x| x.to_str()) != Some("php") {
            continue;
        }
        files_scanned += 1;
        if let Ok(out) = silent_cmd(&php_rt.executable)
            .args(["-l", &entry.path().to_string_lossy()])
            .output()
        {
            if !out.status.success() {
                let msg = format!(
                    "{} {}",
                    String::from_utf8_lossy(&out.stdout),
                    String::from_utf8_lossy(&out.stderr)
                )
                .trim()
                .to_string();
                let rel = entry
                    .path()
                    .strip_prefix(&site_dir)
                    .unwrap_or(entry.path())
                    .to_string_lossy()
                    .into_owned();
                issues.push(CompatIssue { file: rel, message: msg });
            }
        }
        if files_scanned >= 150 {
            break;
        }
    }

    Ok(CompatReport {
        site_name: site_name.to_string(),
        php_version: php_rt.version.clone(),
        files_scanned,
        issues,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_php_and_apache_logs_with_stack_trace() {
        let php_log = "\
[19-Dec-2026 11:20:00 UTC] PHP Fatal error:  Uncaught Error: Call to undefined function foo() in C:\\www\\app\\index.php on line 14
Stack trace:
#0 C:\\www\\app\\boot.php(9): require()
#1 {main}
[19-Dec-2026 11:20:05 UTC] PHP Warning:  Undefined variable $x in C:\\www\\app\\view.php on line 3
";
        let entries = parse_log_text("php_error", php_log);
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].level, "warning");
        assert_eq!(entries[0].line, Some(3));
        assert_eq!(entries[1].level, "fatal");
        assert_eq!(entries[1].line, Some(14));
        assert_eq!(entries[1].stack_trace.len(), 3);
    }

    #[test]
    fn toggles_php_extension_and_xdebug_in_ini() {
        let dir = std::env::temp_dir().join(format!("nls_ini_edit_{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(dir.join("ext")).unwrap();
        fs::write(dir.join("ext/php_curl.dll"), b"").unwrap();
        fs::write(dir.join("ext/php_xdebug.dll"), b"").unwrap();
        fs::write(
            dir.join("php.ini"),
            "[PHP]\nmemory_limit = 128M\n;extension=curl\n",
        )
        .unwrap();

        toggle_php_extension(&dir, "curl", true).unwrap();
        let mut updates = HashMap::new();
        updates.insert("memory_limit".into(), "512M".into());
        update_php_settings(&dir, &updates).unwrap();
        update_xdebug_config(
            &dir,
            &XdebugConfig {
                installed: true,
                enabled: true,
                mode: "debug,develop".into(),
                client_port: 9003,
                start_with_request: "yes".into(),
                output_dir: "".into(),
            },
        )
        .unwrap();

        let state = read_php_ini_state(&dir).unwrap();
        assert_eq!(state.settings.get("memory_limit").map(String::as_str), Some("512M"));
        assert!(state.extensions.iter().any(|e| e.name == "curl" && e.enabled));
        assert!(state.xdebug.installed && state.xdebug.enabled);
        assert_eq!(state.xdebug.mode, "debug,develop");

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn toggles_ioncube_before_other_zend_extensions() {
        let dir = std::env::temp_dir().join(format!("nls_ic_ini_{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(dir.join("ext")).unwrap();
        let dll = "ioncube_loader_win_8.4.dll";
        fs::write(dir.join("ext").join(dll), b"").unwrap();
        fs::write(
            dir.join("php.ini"),
            "[PHP]\r\nmemory_limit = 512M\r\n[xdebug]\r\nzend_extension=xdebug\r\n",
        )
        .unwrap();

        set_ioncube_enabled(&dir, dll, true).unwrap();
        let txt = fs::read_to_string(dir.join("php.ini")).unwrap();
        let ic_pos = txt.find("ioncube_loader_win_8.4.dll").unwrap();
        let xd_pos = txt.find("zend_extension=xdebug").unwrap();
        assert!(ic_pos < xd_pos, "ionCube must load before xdebug");

        let st = read_php_ini_state(&dir).unwrap();
        assert!(st.ioncube_installed && st.ioncube_enabled);
        assert_eq!(st.ioncube_dll.as_deref(), Some(dll));
        assert!(!st.extensions.iter().any(|e| e.name.to_ascii_lowercase().contains("ioncube")));

        set_ioncube_enabled(&dir, dll, false).unwrap();
        let st2 = read_php_ini_state(&dir).unwrap();
        assert!(st2.ioncube_installed && !st2.ioncube_enabled);

        let _ = fs::remove_dir_all(&dir);
    }
}
