use crate::config::{build_laragon_linked_profile, Profile};
use crate::discovery::{discover_all, discover_all_with_pma};
use crate::util::dir_stats;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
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
    #[serde(default)]
    pub files_copied: usize,
    #[serde(default)]
    pub bytes_copied: u64,
    #[serde(default)]
    pub current_item: String,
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

fn copy_dir_skipping_locks<F>(
    src: &Path,
    dst: &Path,
    mut on_tick: F,
) -> (usize, u64, usize)
where
    F: FnMut(usize, u64, &str),
{
    let mut copied = 0usize;
    let mut bytes = 0u64;
    let mut skipped = 0usize;
    if !src.is_dir() {
        return (0, 0, 0);
    }
    let mut last_emit = Instant::now();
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
        if last_emit.elapsed() >= Duration::from_millis(140) || copied % 50 == 0 {
            let label = rel
                .components()
                .next()
                .map(|c| c.as_os_str().to_string_lossy().into_owned())
                .unwrap_or_default();
            on_tick(copied, bytes, &label);
            last_emit = Instant::now();
        }
    }
    (copied, bytes, skipped)
}

/// Core copy migration logic (also callable directly from unit tests without AppHandle).
pub fn perform_copy_migration(
    req: &MigrationRequest,
    mut on_progress: impl FnMut(&str, u8, &str),
) -> Result<MigrationSummary, String> {
    perform_copy_migration_detailed(req, |prog| {
        on_progress(&prog.step, prog.percent, &prog.message);
    })
}

/// Copy migration with real-time per-file progress and clean destination vhost/SSL regeneration
/// (never copies stale hardcoded Laragon `sites-enabled` or SSL certs into the new workspace).
pub fn perform_copy_migration_detailed(
    req: &MigrationRequest,
    mut on_progress: impl FnMut(MigrationProgress),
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

    let mut emit = |step: &str, pct: u8, msg: String, files: usize, bytes: u64, item: &str| {
        on_progress(MigrationProgress {
            step: step.into(),
            percent: pct,
            message: msg,
            files_copied: files,
            bytes_copied: bytes,
            current_item: item.into(),
        });
    };

    if req.include_runtimes {
        emit("runtimes", 10, "Copying runtime binaries…".into(), total_files, total_bytes, "bin/");
        let base_f = total_files;
        let base_b = total_bytes;
        let (f, b, s) = match kind {
            "laragon" => copy_dir_skipping_locks(&src.join("bin"), &dest.join("bin"), |cf, cb, item| {
                let pct = (10 + (cf / 120).min(24)) as u8;
                emit(
                    "runtimes",
                    pct,
                    format!("Copying runtimes… ({item})"),
                    base_f + cf,
                    base_b + cb,
                    item,
                );
            }),
            "wamp" => {
                let mut acc = copy_dir_skipping_locks(&src.join("bin/php"), &dest.join("bin/php"), |cf, cb, item| {
                    emit("runtimes", 16, format!("Copying PHP… ({item})"), base_f + cf, base_b + cb, item);
                });
                let m = copy_dir_skipping_locks(&src.join("bin/mysql"), &dest.join("bin/mysql"), |cf, cb, item| {
                    emit("runtimes", 24, format!("Copying MySQL… ({item})"), base_f + acc.0 + cf, base_b + acc.1 + cb, item);
                });
                let a = copy_dir_skipping_locks(&src.join("bin/apache"), &dest.join("bin/apache"), |cf, cb, item| {
                    emit("runtimes", 30, format!("Copying Apache… ({item})"), base_f + acc.0 + m.0 + cf, base_b + acc.1 + m.1 + cb, item);
                });
                acc.0 += m.0 + a.0;
                acc.1 += m.1 + a.1;
                acc.2 += m.2 + a.2;
                acc
            }
            "xampp" => {
                let mut acc = copy_dir_skipping_locks(&src.join("php"), &dest.join("bin/php/php-xampp"), |cf, cb, item| {
                    emit("runtimes", 16, format!("Copying PHP… ({item})"), base_f + cf, base_b + cb, item);
                });
                let m = copy_dir_skipping_locks(&src.join("mysql"), &dest.join("bin/mysql/mysql-xampp"), |cf, cb, item| {
                    emit("runtimes", 24, format!("Copying MySQL… ({item})"), base_f + acc.0 + cf, base_b + acc.1 + cb, item);
                });
                let a = copy_dir_skipping_locks(&src.join("apache"), &dest.join("bin/apache/apache-xampp"), |cf, cb, item| {
                    emit("runtimes", 30, format!("Copying Apache… ({item})"), base_f + acc.0 + m.0 + cf, base_b + acc.1 + m.1 + cb, item);
                });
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
        emit("sites", 36, "Copying project websites…".into(), total_files, total_bytes, "www/");
        let base_f = total_files;
        let base_b = total_bytes;
        let sites_src = if kind == "xampp" {
            src.join("htdocs")
        } else {
            src.join("www")
        };
        let (f, b, s) = copy_dir_skipping_locks(&sites_src, &dest.join("www"), |cf, cb, item| {
            let pct = (36 + (cf / 150).min(30)) as u8;
            emit(
                "sites",
                pct,
                format!("Copying project '{item}'…"),
                base_f + cf,
                base_b + cb,
                item,
            );
        });
        total_files += f;
        total_bytes += b;
        total_skipped += s;
    }

    if req.include_databases {
        emit("databases", 68, "Copying database data directories…".into(), total_files, total_bytes, "data/");
        let base_f = total_files;
        let base_b = total_bytes;
        let data_src = if kind == "xampp" {
            src.join("mysql/data")
        } else {
            src.join("data")
        };
        let (f, b, s) = copy_dir_skipping_locks(&data_src, &dest.join("data"), |cf, cb, item| {
            let pct = (68 + (cf / 40).min(16)) as u8;
            emit(
                "databases",
                pct,
                format!("Copying database '{item}'…"),
                base_f + cf,
                base_b + cb,
                item,
            );
        });
        total_files += f;
        total_bytes += b;
        total_skipped += s;
    }

    // Only copy safe reusable modules/apps from Laragon etc/ — NEVER copy stale hardcoded sites-enabled/ or ssl/!
    if req.include_vhosts && kind == "laragon" {
        emit("vhosts", 86, "Importing reusable modules & preparing clean configs…".into(), total_files, total_bytes, "etc/");
        let fcgid_src = src.join("etc/apache2/modules/mod_fcgid.so");
        if fcgid_src.is_file() {
            let fcgid_dst = dest.join("etc/apache2/modules/mod_fcgid.so");
            if let Some(p) = fcgid_dst.parent() {
                fs::create_dir_all(p).ok();
            }
            if let Ok(b) = fs::copy(&fcgid_src, &fcgid_dst) {
                total_files += 1;
                total_bytes += b;
            }
        }
        let src_apps = src.join("etc/apps");
        if src_apps.is_dir() && !dest.join("bin/phpmyadmin/index.php").is_file() {
            if let Ok(rd) = fs::read_dir(&src_apps) {
                for e in rd.flatten() {
                    let p = e.path();
                    let name = p.file_name().and_then(|s| s.to_str()).unwrap_or("").to_ascii_lowercase();
                    if p.is_dir() && name.starts_with("phpmyadmin") {
                        let dst_app = dest.join("etc/apps").join(e.file_name());
                        let (f, b, s) = copy_dir_skipping_locks(&p, &dst_app, |cf, cb, item| {
                            emit("vhosts", 89, format!("Copying phpMyAdmin ({item})…"), total_files + cf, total_bytes + cb, item);
                        });
                        total_files += f;
                        total_bytes += b;
                        total_skipped += s;
                    }
                }
            }
        }
    }

    emit("configuring", 93, "Configuring runtimes, SSL certs & clean Virtual Hosts…".into(), total_files, total_bytes, "vhosts");

    let profile_id = format!(
        "migrated-{}",
        &uuid::Uuid::new_v4().simple().to_string()[..6]
    );
    let mut profile = Profile::default_standalone();
    profile.id = profile_id;
    profile.name = if req.profile_name.trim().is_empty() {
        "Migrated Stack".into()
    } else {
        req.profile_name.trim().to_string()
    };
    profile.root_dir = dest.to_string_lossy().into_owned();
    profile.document_root = dest.join("www").to_string_lossy().into_owned();
    profile.data_dir = dest.join("data").to_string_lossy().into_owned();
    profile.linked_from = None;

    let disc = discover_all_with_pma(&dest, &profile.active_versions, &profile.active_phpmyadmin);
    crate::discovery::auto_select_defaults(&mut profile, &disc);
    if req.include_runtimes {
        rewrite_copied_mysql_inis(&dest);
    }

    // Generate clean destination-scoped SAN SSL certificate & Virtual Hosts
    if req.include_vhosts || req.include_sites {
        let site_list = crate::sites::scan_sites(&profile);
        if !site_list.is_empty() {
            let domains: Vec<String> = site_list.iter().map(|s| s.domain.clone()).collect();
            let _ = crate::ssl::generate_site_bundle_cert(&profile.resolved_ssl_dir(), &domains);
            let _ = crate::sites::regenerate_vhosts(&profile, &site_list);
        }
    }

    let warning = if req.include_databases && total_skipped > 0 {
        Some(format!(
            "{total_skipped} lock/active file(s) were skipped. If any database looks incomplete, stop the old MariaDB/MySQL server first and copy data/ again."
        ))
    } else {
        None
    };

    emit("done", 100, "Migration completed successfully.".into(), total_files, total_bytes, "");
    Ok(MigrationSummary {
        mode: "copy".into(),
        profile,
        items_copied: total_files,
        bytes_copied: total_bytes,
        skipped: total_skipped,
        warning,
    })
}

pub fn execute_migration<F>(
    req: MigrationRequest,
    on_progress: F,
) -> Result<MigrationSummary, String>
where
    F: Fn(MigrationProgress),
{
    let src = Path::new(&req.source_path);
    if !src.is_dir() {
        return Err("Source folder does not exist.".into());
    }
    let kind = detect_source_kind(src);
    if req.mode == "link" {
        on_progress(MigrationProgress {
            step: "link".into(),
            percent: 40,
            message: format!("Linking directly to {} (zero-copy)…", req.source_path),
            files_copied: 0,
            bytes_copied: 0,
            current_item: req.source_path.clone(),
        });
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

        on_progress(MigrationProgress {
            step: "done".into(),
            percent: 100,
            message: "Profile linked in-place (zero bytes copied).".into(),
            files_copied: 0,
            bytes_copied: 0,
            current_item: String::new(),
        });
        return Ok(MigrationSummary {
            mode: "link".into(),
            profile,
            items_copied: 0,
            bytes_copied: 0,
            skipped: 0,
            warning: None,
        });
    }

    perform_copy_migration_detailed(&req, on_progress)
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

        // Verify clean vhost was generated pointing to dest/www (never stale src/www)
        let vh = fs::read_to_string(dst.join("etc/apache2/sites-enabled/auto.demo.test.conf")).unwrap();
        assert!(vh.contains(&dst.join("www/demo").to_string_lossy().replace('\\', "/")));
        assert!(!vh.contains(&src.join("www/demo").to_string_lossy().replace('\\', "/")));

        let _ = fs::remove_dir_all(&base);
    }
}
