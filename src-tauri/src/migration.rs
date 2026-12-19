use crate::config::{build_laragon_linked_profile, Profile};
use crate::discovery::discover_all;
use crate::util::dir_stats;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use tauri::Emitter;
use walkdir::WalkDir;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MigrationSource {
    pub kind: String, // "laragon" | "wamp" | "xampp" | "unknown"
    pub path: String,
    pub label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MigrationInventory {
    pub kind: String,
    pub source_path: String,
    pub php_versions: Vec<String>,
    pub mysql_versions: Vec<String>,
    pub apache_versions: Vec<String>,
    pub nginx_versions: Vec<String>,
    pub extra_runtimes: Vec<String>,
    pub sites: Vec<String>,
    pub sites_bytes: u64,
    pub db_dirs: Vec<String>,
    pub db_bytes: u64,
    pub databases_found: Vec<String>,
    pub db_engine_running: bool,
    pub vhosts_count: usize,
    pub has_ssl: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MigrationRequest {
    pub source_path: String,
    pub mode: String, // "link" | "copy"
    pub destination_root: Option<String>,
    pub profile_name: String,
    pub include_runtimes: bool,
    pub include_sites: bool,
    pub include_databases: bool,
    pub include_vhosts: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MigrationProgress {
    pub step: String,
    pub percent: u8,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MigrationSummary {
    pub mode: String,
    pub profile: Profile,
    pub items_copied: usize,
    pub bytes_copied: u64,
    pub skipped: usize,
    pub warning: Option<String>,
}

fn is_db_process_running() -> bool {
    let mut sys = sysinfo::System::new();
    sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
    sys.processes().values().any(|p| {
        let n = p.name().to_string_lossy().to_ascii_lowercase();
        n == "mariadbd.exe" || n == "mysqld.exe"
    })
}

fn scan_db_names_under(data_root: &Path) -> Vec<String> {
    let mut found: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    let collect_from = |dir: &Path, set: &mut std::collections::BTreeSet<String>| {
        if let Ok(rd) = fs::read_dir(dir) {
            for e in rd.flatten() {
                let p = e.path();
                if !p.is_dir() {
                    continue;
                }
                let n = p.file_name().and_then(|x| x.to_str()).unwrap_or("");
                let low = n.to_ascii_lowercase();
                if n.starts_with('#')
                    || n.starts_with('.')
                    || matches!(low.as_str(), "mysql" | "performance_schema" | "sys" | "information_schema")
                {
                    continue;
                }
                if !n.is_empty() {
                    set.insert(n.to_string());
                }
            }
        }
    };
    if let Ok(rd) = fs::read_dir(data_root) {
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                let n = p.file_name().and_then(|x| x.to_str()).unwrap_or("").to_ascii_lowercase();
                if n.starts_with("mariadb") || n.starts_with("mysql") {
                    collect_from(&p, &mut found);
                }
            }
        }
    }
    found.into_iter().collect()
}

/// Rewrites hardcoded Laragon/WAMP/XAMPP `datadir=` paths inside copied bin/mysql/*/my.ini files.
fn rewrite_copied_mysql_inis(dest: &Path) {
    let mysql_bin_root = dest.join("bin/mysql");
    let Ok(rd) = fs::read_dir(&mysql_bin_root) else {
        return;
    };
    for e in rd.flatten() {
        let ini_path = e.path().join("my.ini");
        if !ini_path.is_file() {
            continue;
        }
        let Ok(raw) = fs::read_to_string(&ini_path) else {
            continue;
        };
        let folder_name = e.file_name().to_string_lossy().to_ascii_lowercase();
        let eng = if folder_name.contains("mariadb") {
            "mariadb"
        } else {
            "mysql"
        };
        // Find best matching data dir in dest/data
        let mut target_data = dest.join("data");
        if let Ok(dd_rd) = fs::read_dir(dest.join("data")) {
            for de in dd_rd.flatten() {
                let dn = de.file_name().to_string_lossy().to_ascii_lowercase();
                if de.path().is_dir() && dn.starts_with(eng) {
                    target_data = de.path();
                    break;
                }
            }
        }
        let unix_data = crate::util::to_unix_slashes(&target_data);
        let rewritten: Vec<String> = raw
            .lines()
            .map(|line| {
                let t = line.trim_start();
                if t.to_ascii_lowercase().starts_with("datadir") && t.contains('=') {
                    format!("datadir=\"{unix_data}\"")
                } else {
                    line.to_string()
                }
            })
            .collect();
        let _ = fs::write(&ini_path, rewritten.join("\r\n"));
    }
}

pub fn detect_source_kind(path: &Path) -> &'static str {
    if path.join("laragon.exe").is_file() || path.join("usr/laragon.ini").is_file() {
        "laragon"
    } else if path.join("wampmanager.exe").is_file() || path.join("bin/php").is_dir() && path.join("alias").is_dir() {
        "wamp"
    } else if path.join("xampp-control.exe").is_file() || (path.join("htdocs").is_dir() && path.join("apache").is_dir()) {
        "xampp"
    } else {
        "unknown"
    }
}

pub fn detect_migration_sources() -> Vec<MigrationSource> {
    let candidates = [
        (r"C:\laragon", "Laragon (C:\\laragon)"),
        (r"D:\laragon", "Laragon (D:\\laragon)"),
        (r"C:\wamp64", "WAMP64 (C:\\wamp64)"),
        (r"C:\wamp", "WAMP (C:\\wamp)"),
        (r"C:\xampp", "XAMPP (C:\\xampp)"),
        (r"D:\xampp", "XAMPP (D:\\xampp)"),
    ];
    let mut found = Vec::new();
    for (p, label) in candidates {
        let path = Path::new(p);
        if path.is_dir() {
            let kind = detect_source_kind(path);
            if kind != "unknown" {
                found.push(MigrationSource {
                    kind: kind.into(),
                    path: p.into(),
                    label: label.into(),
                });
            }
        }
    }
    found
}

fn list_dir_names(dir: &Path) -> Vec<String> {
    let Ok(rd) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut names: Vec<String> = rd
        .flatten()
        .filter_map(|e| {
            let p = e.path();
            if p.is_dir() {
                let n = p.file_name()?.to_str()?.to_string();
                if !n.starts_with('.') {
                    return Some(n);
                }
            }
            None
        })
        .collect();
    names.sort();
    names
}

pub fn inspect_migration_source(path_str: &str) -> Result<MigrationInventory, String> {
    let root = Path::new(path_str);
    if !root.is_dir() {
        return Err(format!("Directory does not exist: {path_str}"));
    }
    let kind = detect_source_kind(root).to_string();
    let mut inv = MigrationInventory {
        kind: kind.clone(),
        source_path: path_str.to_string(),
        php_versions: Vec::new(),
        mysql_versions: Vec::new(),
        apache_versions: Vec::new(),
        nginx_versions: Vec::new(),
        extra_runtimes: Vec::new(),
        sites: Vec::new(),
        sites_bytes: 0,
        db_dirs: Vec::new(),
        db_bytes: 0,
        databases_found: Vec::new(),
        db_engine_running: is_db_process_running(),
        vhosts_count: 0,
        has_ssl: false,
    };

    match kind.as_str() {
        "laragon" => {
            let disc = discover_all(root, &crate::config::ActiveVersions::default());
            inv.php_versions = disc.php.into_iter().map(|r| r.folder_name).collect();
            inv.mysql_versions = disc.mysql.into_iter().map(|r| r.folder_name).collect();
            inv.apache_versions = disc.apache.into_iter().map(|r| r.folder_name).collect();
            inv.nginx_versions = disc.nginx.into_iter().map(|r| r.folder_name).collect();
            if !disc.redis.is_empty() {
                inv.extra_runtimes.push(format!("Redis ({})", disc.redis.len()));
            }
            if !disc.memcached.is_empty() {
                inv.extra_runtimes.push(format!("Memcached ({})", disc.memcached.len()));
            }
            if !disc.mailpit.is_empty() {
                inv.extra_runtimes.push(format!("Mailpit ({})", disc.mailpit.len()));
            }
            if !disc.nodejs.is_empty() {
                inv.extra_runtimes.push(format!("Node.js ({})", disc.nodejs.len()));
            }
            if !disc.python.is_empty() {
                inv.extra_runtimes.push(format!("Python ({})", disc.python.len()));
            }
            let www = root.join("www");
            inv.sites = list_dir_names(&www);
            inv.sites_bytes = dir_stats(&www, 50_000).1;
            let data = root.join("data");
            inv.db_dirs = list_dir_names(&data);
            inv.db_bytes = dir_stats(&data, 20_000).1;
            inv.databases_found = scan_db_names_under(&data);
            inv.vhosts_count = fs::read_dir(root.join("etc/apache2/sites-enabled"))
                .ok()
                .map(|r| r.flatten().count())
                .unwrap_or(0);
            inv.has_ssl = root.join("etc/ssl").is_dir();
        }
        "wamp" => {
            inv.php_versions = list_dir_names(&root.join("bin/php"));
            inv.mysql_versions = list_dir_names(&root.join("bin/mysql"));
            inv.mysql_versions.extend(list_dir_names(&root.join("bin/mariadb")));
            inv.apache_versions = list_dir_names(&root.join("bin/apache"));
            let www = root.join("www");
            inv.sites = list_dir_names(&www);
            inv.sites_bytes = dir_stats(&www, 50_000).1;
        }
        "xampp" => {
            if root.join("php/php.exe").is_file() {
                inv.php_versions.push("php (xampp)".into());
            }
            if root.join("mysql/bin/mysqld.exe").is_file() {
                inv.mysql_versions.push("mysql (xampp)".into());
            }
            if root.join("apache/bin/httpd.exe").is_file() {
                inv.apache_versions.push("apache (xampp)".into());
            }
            let htdocs = root.join("htdocs");
            inv.sites = list_dir_names(&htdocs);
            inv.sites_bytes = dir_stats(&htdocs, 50_000).1;
            let data = root.join("mysql/data");
            inv.db_dirs = list_dir_names(&data);
            inv.db_bytes = dir_stats(&data, 20_000).1;
        }
        _ => {
            return Err("Unrecognized local server layout. Select a Laragon, WAMP, or XAMPP root folder.".into());
        }
    }

    Ok(inv)
}

fn copy_dir_skipping_locks(
    src: &Path,
    dst: &Path,
) -> (usize, u64, usize) {
    let mut copied = 0usize;
    let mut bytes = 0u64;
    let mut skipped = 0usize;
    if !src.is_dir() {
        return (0, 0, 0);
    }
    for entry in WalkDir::new(src).follow_links(false).into_iter().flatten() {
        let p = entry.path();
        let Ok(rel) = p.strip_prefix(src) else {
            continue;
        };
        let target = dst.join(rel);
        if entry.file_type().is_dir() {
            fs::create_dir_all(&target).ok();
            continue;
        }
        let name_lower = p
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        if name_lower.ends_with(".lock")
            || name_lower.ends_with(".pid")
            || name_lower == "ibtmp1"
        {
            skipped += 1;
            continue;
        }
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).ok();
        }
        match fs::copy(p, &target) {
            Ok(b) => {
                copied += 1;
                bytes += b;
            }
            Err(_) => {
                skipped += 1;
            }
        }
    }
    (copied, bytes, skipped)
}

/// Core copy migration logic (also callable directly from unit tests without AppHandle).
pub fn perform_copy_migration(
    req: &MigrationRequest,
    mut on_progress: impl FnMut(&str, u8, &str),
) -> Result<MigrationSummary, String> {
    let src = Path::new(&req.source_path);
    if !src.is_dir() {
        return Err("Source path does not exist.".into());
    }
    let kind = detect_source_kind(src);
    let dest_str = req
        .destination_root
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .ok_or("Destination root folder is required for copy migration.")?;
    let dest = PathBuf::from(dest_str);
    fs::create_dir_all(&dest)
        .map_err(|e| format!("Failed to create destination root: {e}"))?;

    let mut total_files = 0usize;
    let mut total_bytes = 0u64;
    let mut total_skipped = 0usize;

    if req.include_runtimes {
        on_progress("runtimes", 15, "Copying runtime binaries...");
        let (f, b, s) = match kind {
            "laragon" => copy_dir_skipping_locks(&src.join("bin"), &dest.join("bin")),
            "wamp" => {
                let mut acc = copy_dir_skipping_locks(&src.join("bin/php"), &dest.join("bin/php"));
                let m = copy_dir_skipping_locks(&src.join("bin/mysql"), &dest.join("bin/mysql"));
                let a = copy_dir_skipping_locks(&src.join("bin/apache"), &dest.join("bin/apache"));
                acc.0 += m.0 + a.0;
                acc.1 += m.1 + a.1;
                acc.2 += m.2 + a.2;
                acc
            }
            "xampp" => {
                let mut acc = copy_dir_skipping_locks(&src.join("php"), &dest.join("bin/php/php-xampp"));
                let m = copy_dir_skipping_locks(&src.join("mysql"), &dest.join("bin/mysql/mysql-xampp"));
                let a = copy_dir_skipping_locks(&src.join("apache"), &dest.join("bin/apache/apache-xampp"));
                acc.0 += m.0 + a.0;
                acc.1 += m.1 + a.1;
                acc.2 += m.2 + a.2;
                acc
            }
            _ => (0, 0, 0),
        };
        total_files += f;
        total_bytes += b;
        total_skipped += s;
    }

    if req.include_sites {
        on_progress("sites", 45, "Copying project websites...");
        let sites_src = if kind == "xampp" {
            src.join("htdocs")
        } else {
            src.join("www")
        };
        let (f, b, s) = copy_dir_skipping_locks(&sites_src, &dest.join("www"));
        total_files += f;
        total_bytes += b;
        total_skipped += s;
    }

    if req.include_databases {
        on_progress("databases", 75, "Copying database data directories...");
        let data_src = if kind == "xampp" {
            src.join("mysql/data")
        } else {
            src.join("data")
        };
        let (f, b, s) = copy_dir_skipping_locks(&data_src, &dest.join("data"));
        total_files += f;
        total_bytes += b;
        total_skipped += s;
    }

    if req.include_vhosts && kind == "laragon" {
        on_progress("vhosts", 90, "Copying SSL & Apache/Nginx configs...");
        let (f, b, s) = copy_dir_skipping_locks(&src.join("etc"), &dest.join("etc"));
        total_files += f;
        total_bytes += b;
        total_skipped += s;
    }

    let profile_id = format!(
        "migrated-{}",
        &uuid::Uuid::new_v4().simple().to_string()[..6]
    );
    let mut profile = Profile::default_standalone();
    profile.id = profile_id;
    profile.name = req.profile_name.trim().to_string();
    profile.root_dir = dest.to_string_lossy().into_owned();
    profile.document_root = dest.join("www").to_string_lossy().into_owned();
    profile.data_dir = dest.join("data").to_string_lossy().into_owned();
    profile.linked_from = None;

    let disc = discover_all(&dest, &profile.active_versions);
    crate::discovery::auto_select_defaults(&mut profile, &disc);
    if req.include_runtimes {
        rewrite_copied_mysql_inis(&dest);
    }

    let warning = if req.include_databases && total_skipped > 0 {
        Some(format!(
            "{total_skipped} lock/active file(s) were skipped. If any database looks incomplete, stop the old MariaDB/MySQL server first and copy data/ again."
        ))
    } else {
        None
    };

    on_progress("done", 100, "Migration completed successfully.");
    Ok(MigrationSummary {
        mode: "copy".into(),
        profile,
        items_copied: total_files,
        bytes_copied: total_bytes,
        skipped: total_skipped,
        warning,
    })
}

pub fn execute_migration(
    req: MigrationRequest,
    app: &tauri::AppHandle,
) -> Result<MigrationSummary, String> {
    let src = Path::new(&req.source_path);
    if !src.is_dir() {
        return Err("Source folder does not exist.".into());
    }
    let kind = detect_source_kind(src);
    if req.mode == "link" {
        let _ = app.emit(
            "migration-progress",
            MigrationProgress {
                step: "link".into(),
                percent: 40,
                message: format!("Linking directly to {} (zero-copy)...", req.source_path),
            },
        );
        let id = format!("linked-{}", &uuid::Uuid::new_v4().simple().to_string()[..6]);
        let name = if req.profile_name.trim().is_empty() {
            format!("{} (Linked)", kind.to_ascii_uppercase())
        } else {
            req.profile_name.trim().to_string()
        };
        let mut profile = if kind == "laragon" {
            build_laragon_linked_profile(src, &id, &name)
        } else {
            let mut p = Profile::default_standalone();
            p.id = id;
            p.name = name;
            p.root_dir = req.source_path.clone();
            p.document_root = if kind == "xampp" {
                src.join("htdocs")
            } else {
                src.join("www")
            }
            .to_string_lossy()
            .into_owned();
            p.data_dir = if kind == "xampp" {
                src.join("mysql/data")
            } else {
                src.join("data")
            }
            .to_string_lossy()
            .into_owned();
            p.linked_from = Some(kind.to_string());
            p
        };
        let disc = discover_all(src, &profile.active_versions);
        crate::discovery::auto_select_defaults(&mut profile, &disc);

        let _ = app.emit(
            "migration-progress",
            MigrationProgress {
                step: "done".into(),
                percent: 100,
                message: "Profile linked in-place (zero bytes copied).".into(),
            },
        );
        return Ok(MigrationSummary {
            mode: "link".into(),
            profile,
            items_copied: 0,
            bytes_copied: 0,
            skipped: 0,
            warning: None,
        });
    }

    perform_copy_migration(&req, |step, pct, msg| {
        let _ = app.emit(
            "migration-progress",
            MigrationProgress {
                step: step.into(),
                percent: pct,
                message: msg.into(),
            },
        );
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inspects_and_copies_mock_laragon_without_mutating_source() {
        let base = std::env::temp_dir().join(format!("nls_mig_test_{}", uuid::Uuid::new_v4()));
        let src = base.join("laragon");
        let dst = base.join("neolocal");
        fs::create_dir_all(src.join("usr")).unwrap();
        fs::create_dir_all(src.join("bin/php/php-8.3.16")).unwrap();
        fs::create_dir_all(src.join("www/demo")).unwrap();
        fs::create_dir_all(src.join("data/mariadb-12.0")).unwrap();
        fs::write(src.join("usr/laragon.ini"), "[preferences]\n").unwrap();
        fs::write(src.join("bin/php/php-8.3.16/php.exe"), b"php").unwrap();
        fs::write(src.join("www/demo/index.php"), b"<?php echo 1;").unwrap();
        fs::write(src.join("data/mariadb-12.0/ibdata1"), b"db").unwrap();
        fs::write(src.join("data/mariadb-12.0/mysql.pid"), b"123").unwrap();

        let inv = inspect_migration_source(&src.to_string_lossy()).unwrap();
        assert_eq!(inv.kind, "laragon");
        assert_eq!(inv.php_versions, vec!["php-8.3.16"]);
        assert_eq!(inv.sites, vec!["demo"]);

        let summary = perform_copy_migration(
            &MigrationRequest {
                source_path: src.to_string_lossy().into_owned(),
                mode: "copy".into(),
                destination_root: Some(dst.to_string_lossy().into_owned()),
                profile_name: "Migrated Test".into(),
                include_runtimes: true,
                include_sites: true,
                include_databases: true,
                include_vhosts: false,
            },
            |_, _, _| {},
        )
        .unwrap();

        assert!(dst.join("www/demo/index.php").is_file());
        assert!(dst.join("data/mariadb-12.0/ibdata1").is_file());
        assert!(!dst.join("data/mariadb-12.0/mysql.pid").exists());
        assert!(src.join("www/demo/index.php").is_file()); // source untouched
        assert_eq!(summary.skipped, 1);

        let _ = fs::remove_dir_all(&base);
    }
}
