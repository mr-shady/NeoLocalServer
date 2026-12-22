use crate::config::Profile;
use crate::discovery::{auto_select_defaults, discover_all_with_pma};
use crate::services::{
    find_active_runtime, generate_apache_config, generate_nginx_config, resolve_mysql_data_dir,
};
use crate::util::{atomic_write, silent_cmd, to_unix_slashes, validate_safe_name};
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::Write;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use walkdir::WalkDir;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CatalogItem {
    pub id: String,
    pub category: String,
    pub label: String,
    pub version: String,
    pub folder_name: String,
    pub url: String,
    pub note: String,
    pub recommended: bool,
    pub size_hint: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstallProgress {
    pub item_id: String,
    pub task: String,
    pub stage: String, // "downloading" | "extracting" | "configuring" | "done" | "error"
    pub percent: u8,
    pub message: String,
}

pub fn get_runtime_catalog() -> Vec<CatalogItem> {
    vec![
        CatalogItem {
            id: "apache-2.4".into(),
            category: "apache".into(),
            label: "Apache 2.4.72 (Win64 VS18)".into(),
            version: "2.4.72".into(),
            folder_name: "httpd-2.4.72-261209-Win64-VS18".into(),
            url: "https://www.apachelounge.com/download/VS18/binaries/httpd-2.4.72-261209-Win64-VS18.zip".into(),
            note: "Default web server — HTTPS, .htaccess, auto Virtual Hosts & mod_php".into(),
            recommended: true,
            size_hint: "~12 MB".into(),
        },
        CatalogItem {
            id: "php-8.6-ts".into(),
            category: "php".into(),
            label: "PHP 8.6.1 (Thread Safe x64 VS18)".into(),
            version: "8.6.1".into(),
            folder_name: "php-8.6.1-Win32-vs18-x64".into(),
            url: "https://downloads.php.net/~windows/releases/php-8.6.1-Win32-vs18-x64.zip".into(),
            note: "Newest PHP 8.6 — pairs natively with Apache mod_php".into(),
            recommended: true,
            size_hint: "~34 MB".into(),
        },
        CatalogItem {
            id: "php-8.6-nts".into(),
            category: "php".into(),
            label: "PHP 8.6.1 (NTS x64 VS18)".into(),
            version: "8.6.1".into(),
            folder_name: "php-8.6.1-nts-Win32-vs18-x64".into(),
            url: "https://downloads.php.net/~windows/releases/php-8.6.1-nts-Win32-vs18-x64.zip".into(),
            note: "Newest PHP 8.6 NTS — for Nginx FastCGI & Apache mod_fcgid".into(),
            recommended: false,
            size_hint: "~34 MB".into(),
        },
        CatalogItem {
            id: "php-8.5-ts".into(),
            category: "php".into(),
            label: "PHP 8.5.14 (Thread Safe x64 VS17)".into(),
            version: "8.5.14".into(),
            folder_name: "php-8.5.14-Win32-vs17-x64".into(),
            url: "https://downloads.php.net/~windows/releases/php-8.5.14-Win32-vs17-x64.zip".into(),
            note: "Stable PHP 8.5 TS — pairs natively with Apache mod_php".into(),
            recommended: false,
            size_hint: "~33 MB".into(),
        },
        CatalogItem {
            id: "php-8.4-ts".into(),
            category: "php".into(),
            label: "PHP 8.4.29 (Thread Safe x64 VS17)".into(),
            version: "8.4.29".into(),
            folder_name: "php-8.4.29-Win32-vs17-x64".into(),
            url: "https://downloads.php.net/~windows/releases/php-8.4.29-Win32-vs17-x64.zip".into(),
            note: "Widely supported PHP 8.4 TS — WordPress & Laravel ready".into(),
            recommended: true,
            size_hint: "~33 MB".into(),
        },
        CatalogItem {
            id: "php-8.4-nts".into(),
            category: "php".into(),
            label: "PHP 8.4.29 (NTS x64 VS17)".into(),
            version: "8.4.29".into(),
            folder_name: "php-8.4.29-nts-Win32-vs17-x64".into(),
            url: "https://downloads.php.net/~windows/releases/php-8.4.29-nts-Win32-vs17-x64.zip".into(),
            note: "PHP 8.4 NTS — for Nginx FastCGI & Apache mod_fcgid".into(),
            recommended: false,
            size_hint: "~33 MB".into(),
        },
        CatalogItem {
            id: "php-8.3-ts".into(),
            category: "php".into(),
            label: "PHP 8.3.38 (Thread Safe x64 VS16)".into(),
            version: "8.3.38".into(),
            folder_name: "php-8.3.38-Win32-vs16-x64".into(),
            url: "https://downloads.php.net/~windows/releases/php-8.3.38-Win32-vs16-x64.zip".into(),
            note: "LTS favorite for legacy WordPress & Laravel projects".into(),
            recommended: false,
            size_hint: "~33 MB".into(),
        },
        CatalogItem {
            id: "mariadb-13.1".into(),
            category: "mysql".into(),
            label: "MariaDB 13.1.1 Rolling (WinX64)".into(),
            version: "13.1.1".into(),
            folder_name: "mariadb-13.1.1-winx64".into(),
            url: "https://downloads.mariadb.org/rest-api/mariadb/13.1.1/mariadb-13.1.1-winx64.zip".into(),
            note: "Latest rolling stable release — Laragon-compatible SQL engine".into(),
            recommended: false,
            size_hint: "~88 MB".into(),
        },
        CatalogItem {
            id: "mariadb-12.3".into(),
            category: "mysql".into(),
            label: "MariaDB 12.3.4 LTS (WinX64)".into(),
            version: "12.3.4".into(),
            folder_name: "mariadb-12.3.4-winx64".into(),
            url: "https://downloads.mariadb.org/rest-api/mariadb/12.3.4/mariadb-12.3.4-winx64.zip".into(),
            note: "Default LTS database engine (fast, Laragon-compatible)".into(),
            recommended: true,
            size_hint: "~88 MB".into(),
        },
        CatalogItem {
            id: "phpmyadmin-5.2.3".into(),
            category: "phpmyadmin".into(),
            label: "phpMyAdmin 5.2.3 (All Languages)".into(),
            version: "5.2.3".into(),
            folder_name: "phpmyadmin-5.2.3".into(),
            url: "https://files.phpmyadmin.net/phpMyAdmin/5.2.3/phpMyAdmin-5.2.3-all-languages.zip".into(),
            note: "Latest stable web database manager auto-mounted at /phpmyadmin".into(),
            recommended: true,
            size_hint: "~14 MB".into(),
        },
        CatalogItem {
            id: "phpmyadmin-6.0-dev".into(),
            category: "phpmyadmin".into(),
            label: "phpMyAdmin 6.0-dev (Latest Snapshot)".into(),
            version: "6.0.0-dev".into(),
            folder_name: "phpmyadmin-6.0-dev".into(),
            url: "https://files.phpmyadmin.net/snapshots/phpMyAdmin-6.0+snapshot-all-languages.zip".into(),
            note: "Official 6.0 development snapshot — installs side-by-side in bin/phpmyadmin-6.0-dev".into(),
            recommended: false,
            size_hint: "~22 MB".into(),
        },
        CatalogItem {
            id: "nginx-1.31".into(),
            category: "nginx".into(),
            label: "Nginx 1.31.9 (Windows)".into(),
            version: "1.31.9".into(),
            folder_name: "nginx-1.31.9".into(),
            url: "https://nginx.org/download/nginx-1.31.9.zip".into(),
            note: "Lightweight web server (pairs with PHP NTS FastCGI)".into(),
            recommended: false,
            size_hint: "~3 MB".into(),
        },
        CatalogItem {
            id: "mailpit-1.35".into(),
            category: "mailpit".into(),
            label: "Mailpit 1.35.1 (Windows amd64)".into(),
            version: "1.35.1".into(),
            folder_name: "1.35.1".into(),
            url: "https://github.com/axllent/mailpit/releases/download/v1.35.1/mailpit-windows-amd64.zip".into(),
            note: "Local SMTP catcher with Web UI on :8025".into(),
            recommended: false,
            size_hint: "~12 MB".into(),
        },
        CatalogItem {
            id: "redis-5.0".into(),
            category: "redis".into(),
            label: "Redis 5.0.14.1 (Windows x64)".into(),
            version: "5.0.14.1".into(),
            folder_name: "redis-x64-5.0.14.1".into(),
            url: "https://github.com/tporadowski/redis/releases/download/v5.0.14.1/Redis-x64-5.0.14.1.zip".into(),
            note: "Fast in-memory cache and queue server on :6379".into(),
            recommended: false,
            size_hint: "~5 MB".into(),
        },
        CatalogItem {
            id: "postgresql-17".into(),
            category: "postgresql".into(),
            label: "PostgreSQL 17.4 (WinX64 Portable)".into(),
            version: "17.4".into(),
            folder_name: "postgresql-17.4-winx64".into(),
            url: "https://get.enterprisedb.com/postgresql/postgresql-17.4-1-windows-x64-binaries.zip".into(),
            note: "Portable relational database server on :5432".into(),
            recommended: false,
            size_hint: "~245 MB".into(),
        },
        CatalogItem {
            id: "mongodb-8.0".into(),
            category: "mongodb".into(),
            label: "MongoDB 8.0.8 Community (WinX64)".into(),
            version: "8.0.8".into(),
            folder_name: "mongodb-8.0.8-winx64".into(),
            url: "https://fastdl.mongodb.org/windows/mongodb-windows-x86_64-8.0.8.zip".into(),
            note: "Document NoSQL database server on :27017".into(),
            recommended: false,
            size_hint: "~320 MB".into(),
        },
        CatalogItem {
            id: "python-3.13.3".into(),
            category: "python".into(),
            label: "Python 3.13.3 (Embeddable Win64)".into(),
            version: "3.13.3".into(),
            folder_name: "python-3.13.3-embed-amd64".into(),
            url: "https://www.python.org/ftp/python/3.13.3/python-3.13.3-embed-amd64.zip".into(),
            note: "Portable Python runtime from python.org".into(),
            recommended: false,
            size_hint: "~11 MB".into(),
        },
    ]
}

/// Extracts up to `max_branches` Stable MariaDB major release IDs with their short support tag.
pub fn extract_mariadb_stable_branches(
    root_json: &serde_json::Value,
    max_branches: usize,
) -> Vec<(String, String)> {
    let Some(majors) = root_json.get("major_releases").and_then(|m| m.as_array()) else {
        return Vec::new();
    };
    majors
        .iter()
        .filter(|m| m.get("release_status").and_then(|s| s.as_str()) == Some("Stable"))
        .filter_map(|m| {
            let id = m.get("release_id")?.as_str()?.to_string();
            let raw_sup = m
                .get("release_support_type")
                .and_then(|s| s.as_str())
                .unwrap_or("Stable");
            let tag = if raw_sup.to_ascii_lowercase().contains("long term") {
                "LTS"
            } else if raw_sup.eq_ignore_ascii_case("rolling") {
                "Rolling"
            } else {
                "Stable"
            };
            Some((id, tag.to_string()))
        })
        .take(max_branches)
        .collect()
}

/// Parses `https://www.python.org/ftp/python/` and returns the newest patch for the top 2 minor branches (>= 3.12).
pub fn parse_python_ftp_listing(html: &str) -> Vec<String> {
    let re = regex::Regex::new(r#"href="(3\.(1[2-9]|[2-9]\d)\.(\d+))/""#).unwrap();
    let mut best_by_minor: HashMap<u32, (u32, String)> = HashMap::new();
    for cap in re.captures_iter(html) {
        let full = cap[1].to_string();
        let Ok(minor) = cap[2].parse::<u32>() else {
            continue;
        };
        let Ok(patch) = cap[3].parse::<u32>() else {
            continue;
        };
        let replace = best_by_minor
            .get(&minor)
            .map(|(p, _)| patch > *p)
            .unwrap_or(true);
        if replace {
            best_by_minor.insert(minor, (patch, full));
        }
    }
    let mut minors: Vec<u32> = best_by_minor.keys().copied().collect();
    minors.sort_by(|a, b| b.cmp(a));
    minors
        .into_iter()
        .take(2)
        .filter_map(|m| best_by_minor.remove(&m).map(|(_, v)| v))
        .collect()
}

/// Version/folder-aware match checking whether a catalog item is already installed.
pub fn catalog_item_matches_list(
    list: &[crate::discovery::RuntimeEntry],
    item: &CatalogItem,
) -> bool {
    if item.category == "phpmyadmin" {
        return list.iter().any(|r| {
            r.folder_name.eq_ignore_ascii_case(&item.folder_name)
                || r.version == item.version
                || (item.version.starts_with("6.0") && r.version.starts_with("6.0"))
        });
    }
    if item.category == "php" {
        let item_is_nts = item.folder_name.to_ascii_lowercase().contains("-nts-");
        return list.iter().any(|r| {
            r.folder_name.eq_ignore_ascii_case(&item.folder_name)
                || (r.version == item.version && r.thread_safe == Some(!item_is_nts))
        });
    }
    list.iter()
        .any(|r| r.folder_name.eq_ignore_ascii_case(&item.folder_name) || r.version == item.version)
}

/// Parses the official `https://downloads.php.net/~windows/releases/` HTML index into sorted x64 TS/NTS PHP builds.
pub fn parse_php_windows_listing(html: &str) -> Vec<CatalogItem> {
    let re = regex::Regex::new(r#"href="(php-(8\.\d+\.\d+)(-nts)?-Win32-(vs\d+)-x64\.zip)""#).unwrap();
    let mut seen = std::collections::HashSet::new();
    let mut found: Vec<(String, String, bool, String)> = Vec::new();
    for cap in re.captures_iter(html) {
        let zip_name = cap[1].to_string();
        if !seen.insert(zip_name.clone()) {
            continue;
        }
        let ver = cap[2].to_string();
        let is_nts = cap.get(3).is_some();
        let vs = cap[4].to_ascii_uppercase();
        found.push((zip_name, ver, is_nts, vs));
    }
    // Sort newest PHP version first; within the same version put TS before NTS.
    found.sort_by(|a, b| {
        crate::discovery::cmp_versions(&b.1, &a.1).then_with(|| a.2.cmp(&b.2))
    });

    let newest_ver = found.first().map(|x| x.1.clone()).unwrap_or_default();
    found
        .into_iter()
        .map(|(zip_name, ver, is_nts, vs)| {
            let folder_name = zip_name.trim_end_matches(".zip").to_string();
            let mode = if is_nts { "NTS" } else { "Thread Safe" };
            let id = format!(
                "php-{}-{}",
                ver,
                if is_nts { "nts" } else { "ts" }
            );
            CatalogItem {
                id,
                category: "php".into(),
                label: format!("PHP {ver} ({mode} x64 {vs})"),
                version: ver.clone(),
                folder_name,
                url: format!("https://downloads.php.net/~windows/releases/{zip_name}"),
                note: if is_nts {
                    "Live from downloads.php.net — Nginx FastCGI & Apache mod_fcgid".into()
                } else {
                    "Live from downloads.php.net — native Apache mod_php".into()
                },
                recommended: !is_nts && ver == newest_ver,
                size_hint: "~33 MB".into(),
            }
        })
        .collect()
}

/// Parses `https://nginx.org/download/` HTML index and returns the top 2 newest Windows ZIP builds.
pub fn parse_nginx_download_listing(html: &str) -> Vec<CatalogItem> {
    let re = regex::Regex::new(r#"href="(nginx-(1\.\d+\.\d+)\.zip)""#).unwrap();
    let mut seen = std::collections::HashSet::new();
    let mut vers: Vec<(String, String)> = Vec::new();
    for cap in re.captures_iter(html) {
        let zip_name = cap[1].to_string();
        let ver = cap[2].to_string();
        if seen.insert(ver.clone()) {
            vers.push((zip_name, ver));
        }
    }
    vers.sort_by(|a, b| crate::discovery::cmp_versions(&b.1, &a.1));
    // Keep latest mainline + latest different minor (stable)
    let mut picked: Vec<(String, String)> = Vec::new();
    let mut minors = std::collections::HashSet::new();
    for item in vers {
        let minor: String = item.1.split('.').take(2).collect::<Vec<_>>().join(".");
        if minors.insert(minor) {
            picked.push(item);
            if picked.len() >= 2 {
                break;
            }
        }
    }
    picked
        .into_iter()
        .enumerate()
        .map(|(idx, (zip_name, ver))| CatalogItem {
            id: format!("nginx-{ver}"),
            category: "nginx".into(),
            label: format!(
                "Nginx {ver} ({})",
                if idx == 0 { "Latest" } else { "Stable" }
            ),
            version: ver.clone(),
            folder_name: format!("nginx-{ver}"),
            url: format!("https://nginx.org/download/{zip_name}"),
            note: "Live from nginx.org — lightweight HTTP/HTTPS server for PHP NTS".into(),
            recommended: false,
            size_hint: "~3 MB".into(),
        })
        .collect()
}

/// Fetches the freshest available Windows builds concurrently from official upstream servers.
/// Gracefully falls back to built-in entries for any upstream that is unreachable.
pub async fn fetch_live_online_catalog() -> Result<(Vec<CatalogItem>, usize), String> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(9))
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) NeoLocalServer/2.0")
        .build()
        .map_err(|e| format!("HTTP client error: {e}"))?;

    let c_php = client.clone();
    let f_php = async move {
        let html = c_php
            .get("https://downloads.php.net/~windows/releases/")
            .send()
            .await
            .ok()?
            .text()
            .await
            .ok()?;
        let items = parse_php_windows_listing(&html);
        if items.is_empty() { None } else { Some(items) }
    };

    let c_ap = client.clone();
    let f_apache = async move {
        let html = c_ap
            .get("https://www.apachelounge.com/download/")
            .send()
            .await
            .ok()?
            .text()
            .await
            .ok()?;
        let re = regex::Regex::new(
            r#"/download/(VS\d+)/binaries/(httpd-(2\.4\.\d+)-\d+-[Ww]in64-(VS\d+)\.zip)"#,
        )
        .ok()?;
        let cap = re.captures(&html)?;
        let vs_dir = cap[1].to_string();
        let zip_name = cap[2].to_string();
        let ver = cap[3].to_string();
        let vs_tag = cap[4].to_string();
        let folder = zip_name.trim_end_matches(".zip").to_string();
        Some(CatalogItem {
            id: format!("apache-{ver}"),
            category: "apache".into(),
            label: format!("Apache {ver} (Win64 {vs_tag})"),
            version: ver,
            folder_name: folder,
            url: format!("https://www.apachelounge.com/download/{vs_dir}/binaries/{zip_name}"),
            note: "Live from Apache Lounge — HTTPS, .htaccess, auto Virtual Hosts & mod_php".into(),
            recommended: true,
            size_hint: "~12 MB".into(),
        })
    };

    let c_ng = client.clone();
    let f_nginx = async move {
        let html = c_ng
            .get("https://nginx.org/download/")
            .send()
            .await
            .ok()?
            .text()
            .await
            .ok()?;
        let items = parse_nginx_download_listing(&html);
        if items.is_empty() { None } else { Some(items) }
    };

    let c_pma = client.clone();
    let f_pma = async move {
        let mut out = Vec::new();
        if let Ok(resp) = c_pma
            .get("https://www.phpmyadmin.net/home_page/version.json")
            .send()
            .await
        {
            if let Ok(v) = resp.json::<serde_json::Value>().await {
                if let Some(ver) = v.get("version").and_then(|x| x.as_str()).map(str::trim) {
                    if !ver.is_empty() {
                        out.push(CatalogItem {
                            id: format!("phpmyadmin-{ver}"),
                            category: "phpmyadmin".into(),
                            label: format!("phpMyAdmin {ver} (All Languages)"),
                            version: ver.to_string(),
                            folder_name: format!("phpmyadmin-{ver}"),
                            url: format!(
                                "https://files.phpmyadmin.net/phpMyAdmin/{ver}/phpMyAdmin-{ver}-all-languages.zip"
                            ),
                            note: "Live stable from phpmyadmin.net — auto-mounted at /phpmyadmin".into(),
                            recommended: true,
                            size_hint: "~14 MB".into(),
                        });
                    }
                }
            }
        }
        let snap_url = "https://files.phpmyadmin.net/snapshots/phpMyAdmin-6.0+snapshot-all-languages.zip";
        if let Ok(head) = c_pma.head(snap_url).send().await {
            if head.status().is_success() {
                let mb = head
                    .content_length()
                    .filter(|&b| b >= 2 * 1_048_576)
                    .map(|b| format!("~{} MB", b / 1_048_576))
                    .unwrap_or_else(|| "~22 MB".into());
                out.push(CatalogItem {
                    id: "phpmyadmin-6.0-dev".into(),
                    category: "phpmyadmin".into(),
                    label: "phpMyAdmin 6.0-dev (Latest Snapshot)".into(),
                    version: "6.0.0-dev".into(),
                    folder_name: "phpmyadmin-6.0-dev".into(),
                    url: snap_url.into(),
                    note: "Live 6.0 development snapshot — installs side-by-side without overwriting 5.2".into(),
                    recommended: false,
                    size_hint: mb,
                });
            }
        }
        if out.is_empty() { None } else { Some(out) }
    };

    let c_mdb = client.clone();
    let f_mariadb = async move {
        let root_json: serde_json::Value = c_mdb
            .get("https://downloads.mariadb.org/rest-api/mariadb/")
            .send()
            .await
            .ok()?
            .json()
            .await
            .ok()?;
        let branches = extract_mariadb_stable_branches(&root_json, 3);
        if branches.is_empty() {
            return None;
        }
        let futs = branches.into_iter().map(|(major_id, tag)| {
            let c = c_mdb.clone();
            async move {
                let detail: serde_json::Value = c
                    .get(format!("https://downloads.mariadb.org/rest-api/mariadb/{major_id}/"))
                    .send()
                    .await
                    .ok()?
                    .json()
                    .await
                    .ok()?;
                let releases = detail.get("releases")?.as_object()?;
                let (ver, rel_obj) = releases.iter().next()?;
                let files = rel_obj.get("files")?.as_array()?;
                let win_zip = files.iter().find(|f| {
                    f.get("file_name")
                        .and_then(|n| n.as_str())
                        .map(|n| n.ends_with("winx64.zip"))
                        .unwrap_or(false)
                })?;
                let fname = win_zip.get("file_name")?.as_str()?;
                let raw_url = win_zip.get("file_download_url")?.as_str()?;
                let https_url = raw_url.replacen("http://", "https://", 1);
                Some((
                    tag.clone(),
                    CatalogItem {
                        id: format!("mariadb-{ver}"),
                        category: "mysql".into(),
                        label: format!("MariaDB {ver} {tag} (WinX64)"),
                        version: ver.clone(),
                        folder_name: fname.trim_end_matches(".zip").to_string(),
                        url: https_url,
                        note: if tag == "LTS" {
                            "Live LTS from mariadb.org — recommended Laragon-compatible SQL engine".into()
                        } else {
                            "Live Rolling release from mariadb.org — latest features".into()
                        },
                        recommended: false,
                        size_hint: "~88 MB".into(),
                    },
                ))
            }
        });
        let mut results: Vec<(String, CatalogItem)> =
            futures_util::future::join_all(futs).await.into_iter().flatten().collect();
        if results.is_empty() {
            return None;
        }
        // Mark the newest LTS release as recommended (or first branch if none is LTS).
        if let Some((_, item)) = results.iter_mut().find(|(t, _)| t == "LTS") {
            item.recommended = true;
        } else {
            results[0].1.recommended = true;
        }
        Some(results.into_iter().map(|(_, item)| item).collect::<Vec<_>>())
    };

    let c_mp = client.clone();
    let f_mailpit = async move {
        let rel: serde_json::Value = c_mp
            .get("https://api.github.com/repos/axllent/mailpit/releases/latest")
            .header("Accept", "application/vnd.github+json")
            .send()
            .await
            .ok()?
            .json()
            .await
            .ok()?;
        let tag = rel.get("tag_name")?.as_str()?;
        let ver = tag.trim_start_matches('v').to_string();
        let asset_url = rel
            .get("assets")?
            .as_array()?
            .iter()
            .find_map(|a| {
                let n = a.get("name")?.as_str()?;
                if n.eq_ignore_ascii_case("mailpit-windows-amd64.zip") {
                    a.get("browser_download_url")?.as_str().map(String::from)
                } else {
                    None
                }
            })?;
        Some(CatalogItem {
            id: format!("mailpit-{ver}"),
            category: "mailpit".into(),
            label: format!("Mailpit {ver} (Windows amd64)"),
            version: ver.clone(),
            folder_name: ver,
            url: asset_url,
            note: "Live from GitHub — local SMTP catcher with Web UI on :8025".into(),
            recommended: false,
            size_hint: "~12 MB".into(),
        })
    };

    let c_node = client.clone();
    let f_node = async move {
        let list: Vec<serde_json::Value> = c_node
            .get("https://nodejs.org/dist/index.json")
            .send()
            .await
            .ok()?
            .json()
            .await
            .ok()?;
        let mut out = Vec::new();
        // Latest stable non-prerelease Current + latest LTS
        let current = list.iter().find(|n| {
            n.get("version")
                .and_then(|v| v.as_str())
                .map(|v| !v.contains('-'))
                .unwrap_or(false)
        });
        let lts = list.iter().find(|n| {
            n.get("lts").map(|l| l.is_string()).unwrap_or(false)
                && n.get("version")
                    .and_then(|v| v.as_str())
                    .map(|v| !v.contains('-'))
                    .unwrap_or(false)
        });
        for (entry_opt, tag) in [(lts, "LTS"), (current, "Current")] {
            if let Some(entry) = entry_opt {
                if let Some(vtag) = entry.get("version").and_then(|v| v.as_str()) {
                    let ver = vtag.trim_start_matches('v').to_string();
                    if out.iter().any(|x: &CatalogItem| x.version == ver) {
                        continue;
                    }
                    let folder = format!("node-{vtag}-win-x64");
                    out.push(CatalogItem {
                        id: format!("nodejs-{ver}"),
                        category: "nodejs".into(),
                        label: format!("Node.js {ver} ({tag} Win64)"),
                        version: ver,
                        folder_name: folder.clone(),
                        url: format!("https://nodejs.org/dist/{vtag}/{folder}.zip"),
                        note: "Live from nodejs.org — portable Node.js + npm runtime".into(),
                        recommended: false,
                        size_hint: "~32 MB".into(),
                    });
                }
            }
        }
        if out.is_empty() { None } else { Some(out) }
    };

    let c_py = client.clone();
    let f_python = async move {
        let html = c_py
            .get("https://www.python.org/ftp/python/")
            .send()
            .await
            .ok()?
            .text()
            .await
            .ok()?;
        let versions = parse_python_ftp_listing(&html);
        if versions.is_empty() {
            return None;
        }
        let futs = versions.into_iter().map(|ver| {
            let c = c_py.clone();
            async move {
                let folder = format!("python-{ver}-embed-amd64");
                let url = format!("https://www.python.org/ftp/python/{ver}/{folder}.zip");
                let head = c.head(&url).send().await.ok()?;
                if !head.status().is_success() {
                    return None;
                }
                let mb = head
                    .content_length()
                    .filter(|&b| b >= 2 * 1_048_576)
                    .map(|b| format!("~{} MB", b / 1_048_576))
                    .unwrap_or_else(|| "~11 MB".into());
                Some(CatalogItem {
                    id: format!("python-{ver}"),
                    category: "python".into(),
                    label: format!("Python {ver} (Embeddable Win64)"),
                    version: ver,
                    folder_name: folder,
                    url,
                    note: "Live from python.org — portable Windows x64 runtime".into(),
                    recommended: false,
                    size_hint: mb,
                })
            }
        });
        let out: Vec<CatalogItem> = futures_util::future::join_all(futs)
            .await
            .into_iter()
            .flatten()
            .collect();
        if out.is_empty() { None } else { Some(out) }
    };

    let (php_res, apache_res, nginx_res, pma_res, mdb_res, mailpit_res, node_res, py_res) =
        tokio::join!(f_php, f_apache, f_nginx, f_pma, f_mariadb, f_mailpit, f_node, f_python);

    let mut live_sources = 0usize;
    let mut merged: Vec<CatalogItem> = Vec::new();
    let fallback = get_runtime_catalog();

    if let Some(ap) = apache_res {
        live_sources += 1;
        merged.push(ap);
    } else {
        merged.extend(fallback.iter().filter(|c| c.category == "apache").cloned());
    }

    if let Some(phps) = php_res {
        live_sources += 1;
        merged.extend(phps);
    } else {
        merged.extend(fallback.iter().filter(|c| c.category == "php").cloned());
    }

    if let Some(mdbs) = mdb_res {
        live_sources += 1;
        merged.extend(mdbs);
    } else {
        merged.extend(fallback.iter().filter(|c| c.category == "mysql").cloned());
    }

    if let Some(pmas) = pma_res {
        live_sources += 1;
        merged.extend(pmas);
    } else {
        merged.extend(fallback.iter().filter(|c| c.category == "phpmyadmin").cloned());
    }

    if let Some(ngs) = nginx_res {
        live_sources += 1;
        merged.extend(ngs);
    } else {
        merged.extend(fallback.iter().filter(|c| c.category == "nginx").cloned());
    }

    if let Some(mp) = mailpit_res {
        live_sources += 1;
        merged.push(mp);
    } else {
        merged.extend(fallback.iter().filter(|c| c.category == "mailpit").cloned());
    }

    if let Some(nodes) = node_res {
        live_sources += 1;
        merged.extend(nodes);
    }

    if let Some(pys) = py_res {
        live_sources += 1;
        merged.extend(pys);
    } else {
        merged.extend(fallback.iter().filter(|c| c.category == "python").cloned());
    }

    // Always retain Redis, PostgreSQL, MongoDB from curated catalog
    for extra_cat in ["redis", "postgresql", "mongodb"] {
        merged.extend(fallback.iter().filter(|c| c.category == extra_cat).cloned());
    }

    if live_sources == 0 {
        return Err("Could not reach upstream servers. Showing built-in catalog.".into());
    }
    Ok((merged, live_sources))
}

/// Configures a newly installed PHP directory to be ready to use out of the box.
pub fn configure_php_ready(php_dir: &Path, root_dir: &Path) -> Result<(), String> {
    let ini_path = php_dir.join("php.ini");
    if !ini_path.is_file() {
        let dev = php_dir.join("php.ini-development");
        let prod = php_dir.join("php.ini-production");
        if dev.is_file() {
            fs::copy(&dev, &ini_path).map_err(|e| format!("Failed creating php.ini: {e}"))?;
        } else if prod.is_file() {
            fs::copy(&prod, &ini_path).map_err(|e| format!("Failed creating php.ini: {e}"))?;
        } else {
            return Ok(());
        }
    }

    let tmp_dir = root_dir.join("tmp");
    fs::create_dir_all(&tmp_dir).ok();
    let err_log = to_unix_slashes(&tmp_dir.join("php_errors.log"));

    let mut updates: HashMap<String, String> = HashMap::new();
    let abs_ext = to_unix_slashes(&php_dir.join("ext"));
    updates.insert("extension_dir".into(), format!("\"{abs_ext}\""));
    updates.insert("memory_limit".into(), "512M".into());
    updates.insert("upload_max_filesize".into(), "128M".into());
    updates.insert("post_max_size".into(), "128M".into());
    updates.insert("max_execution_time".into(), "300".into());
    updates.insert(
        "error_reporting".into(),
        "E_ALL & ~E_DEPRECATED & ~E_USER_DEPRECATED".into(),
    );
    updates.insert("error_log".into(), format!("\"{err_log}\""));
    let _ = crate::debug::update_php_settings(php_dir, &updates);

    let ext_dir = php_dir.join("ext");
    for ext in [
        "curl",
        "fileinfo",
        "gd",
        "intl",
        "mbstring",
        "mysqli",
        "openssl",
        "pdo_mysql",
        "pdo_sqlite",
        "zip",
        "bcmath",
    ] {
        let dll = ext_dir.join(format!("php_{ext}.dll"));
        if dll.is_file() {
            let _ = crate::debug::toggle_php_extension(php_dir, ext, true);
        }
    }
    Ok(())
}

/// Generates a clean ready-to-use config.inc.php + PHP 8.4 deprecation guard (.user.ini) for phpMyAdmin.
fn patch_pma_index_guard(idx_php: &Path) {
    if !idx_php.is_file() {
        return;
    }
    if let Ok(src) = fs::read_to_string(idx_php) {
        let marker = "NeoLocalServer PHP 8.4+ guard";
        if !src.contains(marker) {
            let guard = "@error_reporting(E_ALL & ~E_DEPRECATED & ~E_USER_DEPRECATED); @ini_set('display_errors', '0'); // NeoLocalServer PHP 8.4+ guard\n";
            let patched = if let Some(pos) = src.find("if (! defined('ROOT_PATH'))") {
                format!("{}{guard}{}", &src[..pos], &src[pos..])
            } else if let Some(pos) = src.find("declare(strict_types=1);") {
                let after = pos + "declare(strict_types=1);".len();
                format!("{}\n{guard}{}", &src[..after], &src[after..])
            } else {
                src.clone()
            };
            if patched != src {
                let _ = atomic_write(idx_php, patched.as_bytes());
            }
        }
    }
}

fn upgrade_short_blowfish_secret(cfg_path: &Path) {
    let Ok(src) = fs::read_to_string(cfg_path) else {
        return;
    };
    let Ok(re) = regex::Regex::new(r#"(\$cfg\['blowfish_secret'\]\s*=\s*)(['"])([^'"]*)(['"])\s*;"#) else {
        return;
    };
    if let Some(cap) = re.captures(&src) {
        let current = &cap[3];
        if current.len() < 32 {
            let fresh = uuid::Uuid::new_v4().simple().to_string();
            let updated = re.replace(&src, format!("${{1}}'{fresh}';"));
            let _ = atomic_write(cfg_path, updated.as_bytes());
        }
    }
}

pub fn configure_phpmyadmin_ready(pma_dir: &Path, port: u16, force: bool) -> Result<(), String> {
    let tmp_dir = pma_dir.join("tmp");
    fs::create_dir_all(&tmp_dir).ok();

    // Always ensure .user.ini + index.php runtime guard silence PHP 8.4+ E_DEPRECATED spam in phpMyAdmin 5.2.x & 6.x.
    // 6143 == E_ALL & ~E_DEPRECATED & ~E_USER_DEPRECATED & ~E_STRICT on PHP 8.x.
    let user_ini_bytes = b"; Managed by NeoLocalServer - keeps phpMyAdmin 5.2 clean on PHP 8.4+\ndisplay_errors = Off\ndisplay_startup_errors = Off\nerror_reporting = 6143\n";
    let _ = atomic_write(&pma_dir.join(".user.ini"), user_ini_bytes);
    patch_pma_index_guard(&pma_dir.join("index.php"));

    // phpMyAdmin 6 serves from public/index.php — mirror guard and .user.ini there too.
    let public_dir = pma_dir.join("public");
    if public_dir.is_dir() {
        let _ = atomic_write(&public_dir.join(".user.ini"), user_ini_bytes);
        patch_pma_index_guard(&public_dir.join("index.php"));
    }

    let cfg_path = pma_dir.join("config.inc.php");
    if cfg_path.is_file() && !force {
        upgrade_short_blowfish_secret(&cfg_path);
        return Ok(());
    }
    let secret = uuid::Uuid::new_v4().simple().to_string();
    let content = format!(
        "<?php\n\
        declare(strict_types=1);\n\
        @error_reporting(E_ALL & ~E_DEPRECATED & ~E_USER_DEPRECATED);\n\
        @ini_set('display_errors', '0');\n\
        // Auto-generated by NeoLocalServer\n\
        $cfg['blowfish_secret'] = '{secret}';\n\
        $i = 1;\n\
        $cfg['Servers'][$i]['auth_type'] = 'cookie';\n\
        $cfg['Servers'][$i]['host'] = '127.0.0.1';\n\
        $cfg['Servers'][$i]['port'] = '{port}';\n\
        $cfg['Servers'][$i]['compress'] = false;\n\
        $cfg['Servers'][$i]['AllowNoPassword'] = true;\n\
        $cfg['TempDir'] = './tmp/';\n\
        $cfg['UploadDir'] = '';\n\
        $cfg['SaveDir'] = '';\n"
    );
    atomic_write(&cfg_path, content.as_bytes())
}

/// Runs automatically after installing any runtime/module so everything is immediately ready to use.
pub fn auto_configure_after_install(
    profile: &mut Profile,
    category: &str,
    folder_name: &str,
) -> Result<String, String> {
    let root = PathBuf::from(&profile.root_dir);
    let bin = root.join("bin");

    match category {
        "php" => {
            let php_dir = bin.join("php").join(folder_name);
            let _ = configure_php_ready(&php_dir, &root);
            if profile.active_versions.php.is_none() {
                profile.active_versions.php = Some(folder_name.to_string());
            }
        }
        "mysql" => {
            if let Some(svc) = profile.services.get_mut("mysql") {
                svc.enabled = true;
            }
            if profile.active_versions.mysql.is_none() {
                profile.active_versions.mysql = Some(folder_name.to_string());
            }
        }
        "apache" => {
            if let Some(svc) = profile.services.get_mut("apache") {
                svc.enabled = true;
                svc.port = 80;
                svc.ssl_port = Some(443);
                svc.ssl_enabled = true;
            }
            if let Some(ng) = profile.services.get_mut("nginx") {
                if ng.port == 80 {
                    ng.port = 8080;
                    ng.ssl_port = Some(8443);
                }
            }
            profile.active_versions.apache = Some(folder_name.to_string());
        }
        "nginx" => {
            if let Some(svc) = profile.services.get_mut("nginx") {
                svc.enabled = true;
            }
            // Avoid port 80 conflict if Apache is also installed & enabled
            let ap_enabled = profile
                .services
                .get("apache")
                .map(|c| c.enabled)
                .unwrap_or(false);
            let has_apache = bin.join("apache").is_dir()
                && fs::read_dir(bin.join("apache"))
                    .ok()
                    .map(|mut r| r.next().is_some())
                    .unwrap_or(false);
            if !has_apache || !ap_enabled {
                if let Some(ng) = profile.services.get_mut("nginx") {
                    ng.port = 80;
                    ng.ssl_port = Some(443);
                    ng.ssl_enabled = true;
                }
            }
            profile.active_versions.nginx = Some(folder_name.to_string());
        }
        "redis" | "memcached" | "mailpit" | "postgresql" | "mongodb" => {
            if let Some(svc) = profile.services.get_mut(category) {
                svc.enabled = true;
            }
        }
        "phpmyadmin" => {
            let pma_dir = if folder_name.to_ascii_lowercase().starts_with("phpmyadmin")
                && bin.join(folder_name).is_dir()
            {
                bin.join(folder_name)
            } else {
                bin.join("phpmyadmin")
            };
            let port = profile.services.get("mysql").map(|c| c.port).unwrap_or(3306);
            let _ = configure_phpmyadmin_ready(&pma_dir, port, false);
            profile.phpmyadmin_enabled = true;
            profile.active_phpmyadmin = Some(pma_dir.to_string_lossy().into_owned());
        }
        _ => {}
    }

    let disc = discover_all_with_pma(&root, &profile.active_versions, &profile.active_phpmyadmin);
    auto_select_defaults(profile, &disc);

    // Initialize MariaDB/MySQL data dir if missing so first start is instant
    if category == "mysql" {
        if let Some(my_rt) = find_active_runtime(&disc.mysql, &profile.active_versions.mysql) {
            let dd = resolve_mysql_data_dir(profile, my_rt);
            if !dd.join("mysql").exists() {
                fs::create_dir_all(&dd).ok();
                if my_rt.engine.as_deref() == Some("mariadb") {
                    let install_db = Path::new(&my_rt.path).join("bin/mariadb-install-db.exe");
                    if install_db.is_file() {
                        let _ = silent_cmd(&install_db)
                            .arg(format!("--datadir={}", dd.display()))
                            .output();
                    }
                }
            }
            let _ = crate::services::generate_mysql_config(profile, my_rt, &dd);
        }
    }

    // Regenerate SSL bundle + Apache/Nginx configs + site vhosts
    let sites = crate::sites::scan_sites(profile);
    let domains: Vec<String> = sites.iter().map(|s| s.domain.clone()).collect();
    let _ = crate::ssl::generate_site_bundle_cert(&profile.resolved_ssl_dir(), &domains);
    if let Some(ap) = find_active_runtime(&disc.apache, &profile.active_versions.apache) {
        let php = find_active_runtime(&disc.php, &profile.active_versions.php);
        let _ = generate_apache_config(profile, ap, php);
    }
    if let Some(ng) = find_active_runtime(&disc.nginx, &profile.active_versions.nginx) {
        let _ = generate_nginx_config(profile, ng);
    }
    let _ = crate::sites::regenerate_vhosts(profile, &sites);

    Ok(format!("Configured {category}/{folder_name} ready to use."))
}

/// Extracts a ZIP archive into `dest_dir` with strict zip-slip protection.
pub fn extract_zip_safe(zip_path: &Path, dest_dir: &Path) -> Result<usize, String> {
    let file = File::open(zip_path).map_err(|e| format!("Failed to open archive: {e}"))?;
    let mut archive =
        zip::ZipArchive::new(file).map_err(|e| format!("Invalid ZIP archive: {e}"))?;
    fs::create_dir_all(dest_dir)
        .map_err(|e| format!("Failed to create destination folder: {e}"))?;

    let mut top_dirs: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut has_root_file = false;
    for i in 0..archive.len() {
        if let Ok(entry) = archive.by_index(i) {
            let name = entry.name().replace('\\', "/");
            let mut parts = name.split('/').filter(|s| !s.is_empty());
            if let Some(first) = parts.next() {
                if parts.next().is_some() {
                    top_dirs.insert(first.to_string());
                } else if entry.is_file() {
                    has_root_file = true;
                }
            }
        }
    }
    let strip_prefix = if !has_root_file && top_dirs.len() == 1 {
        top_dirs.into_iter().next()
    } else {
        None
    };

    let mut extracted = 0usize;
    for i in 0..archive.len() {
        let mut entry = archive
            .by_index(i)
            .map_err(|e| format!("Failed reading ZIP entry: {e}"))?;
        let raw_name = entry.name().replace('\\', "/");
        let rel_str = if let Some(ref prefix) = strip_prefix {
            let p_slash = format!("{prefix}/");
            if let Some(rest) = raw_name.strip_prefix(&p_slash) {
                rest
            } else {
                continue;
            }
        } else {
            raw_name.as_str()
        };
        if rel_str.is_empty() {
            continue;
        }
        let rel_path = Path::new(rel_str);
        if rel_path
            .components()
            .any(|c| matches!(c, Component::ParentDir | Component::RootDir | Component::Prefix(_)))
        {
            return Err(format!("Blocked unsafe path in ZIP archive: {rel_str}"));
        }
        let out_path = dest_dir.join(rel_path);
        if entry.is_dir() {
            fs::create_dir_all(&out_path).ok();
        } else {
            if let Some(parent) = out_path.parent() {
                fs::create_dir_all(parent).ok();
            }
            let mut out_file = File::create(&out_path)
                .map_err(|e| format!("Failed to extract {}: {e}", out_path.display()))?;
            std::io::copy(&mut entry, &mut out_file)
                .map_err(|e| format!("Failed writing {}: {e}", out_path.display()))?;
            extracted += 1;
        }
    }

    // Unwrap nested vendor wrappers when ZIP also contains root ReadMe.txt (e.g. Apache Lounge `Apache24/`, EDB `pgsql/`).
    for wrapper in ["Apache24", "pgsql"] {
        let nested = dest_dir.join(wrapper);
        if nested.join("bin").is_dir() && !dest_dir.join("bin").is_dir() {
            if let Ok(entries) = fs::read_dir(&nested) {
                for entry in entries.flatten() {
                    let from = entry.path();
                    let to = dest_dir.join(entry.file_name());
                    if fs::rename(&from, &to).is_err() {
                        if from.is_dir() {
                            let _ = copy_dir_recursive(&from, &to);
                            let _ = fs::remove_dir_all(&from);
                        } else {
                            let _ = fs::copy(&from, &to);
                            let _ = fs::remove_file(&from);
                        }
                    }
                }
            }
            let _ = fs::remove_dir_all(&nested);
            break;
        }
    }

    Ok(extracted)
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<usize, String> {
    if !src.is_dir() {
        return Err(format!("Source folder does not exist: {}", src.display()));
    }
    let mut copied = 0usize;
    for entry in WalkDir::new(src).follow_links(false).into_iter().flatten() {
        let p = entry.path();
        let Ok(rel) = p.strip_prefix(src) else {
            continue;
        };
        let target = dst.join(rel);
        if entry.file_type().is_dir() {
            fs::create_dir_all(&target).ok();
        } else {
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent).ok();
            }
            if fs::copy(p, &target).is_ok() {
                copied += 1;
            }
        }
    }
    Ok(copied)
}

pub fn install_runtime_folder(
    profile: &Profile,
    category: &str,
    source_folder: &str,
    folder_name: &str,
) -> Result<String, String> {
    validate_safe_name(category)?;
    validate_safe_name(folder_name)?;
    let dest = if category == "phpmyadmin" {
        let pma_folder = if folder_name.to_ascii_lowercase().starts_with("phpmyadmin") {
            folder_name
        } else {
            "phpmyadmin"
        };
        PathBuf::from(&profile.root_dir).join("bin").join(pma_folder)
    } else {
        PathBuf::from(&profile.root_dir)
            .join("bin")
            .join(category)
            .join(folder_name)
    };
    let copied = copy_dir_recursive(Path::new(source_folder), &dest)?;
    Ok(format!("Imported {category}/{folder_name} ({copied} files)."))
}

/// Detects runtime `(category, sanitized_folder_name)` from a dropped/picked `.zip` archive
/// using its filename first and peeking into ZIP entry headers (zero decompression) if ambiguous.
pub fn detect_runtime_from_zip(zip_path: &Path) -> Result<(String, String), String> {
    if !zip_path.is_file() {
        return Err(format!("Archive not found: {}", zip_path.display()));
    }
    let stem_raw = zip_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("runtime")
        .trim();
    let folder_name: String = stem_raw
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.') {
                c
            } else {
                '-'
            }
        })
        .collect::<String>()
        .trim_matches('.')
        .to_string();
    let folder_name = if folder_name.is_empty() {
        "runtime".to_string()
    } else {
        folder_name.chars().take(90).collect()
    };
    let lower = stem_raw.to_ascii_lowercase();

    let by_name = if lower.contains("phpmyadmin") {
        Some("phpmyadmin")
    } else if lower.starts_with("php-") || lower.starts_with("php_") || lower == "php" {
        Some("php")
    } else if lower.contains("httpd") || lower.contains("apache") {
        Some("apache")
    } else if lower.contains("nginx") {
        Some("nginx")
    } else if lower.contains("mariadb") || lower.contains("mysql") {
        Some("mysql")
    } else if lower.contains("redis") {
        Some("redis")
    } else if lower.contains("memcached") {
        Some("memcached")
    } else if lower.contains("mailpit") {
        Some("mailpit")
    } else if lower.contains("postgres") || lower.contains("pgsql") {
        Some("postgresql")
    } else if lower.contains("mongo") {
        Some("mongodb")
    } else if lower.starts_with("node-") || lower.contains("nodejs") {
        Some("nodejs")
    } else if lower.starts_with("python-") || lower.contains("python") {
        Some("python")
    } else {
        None
    };

    if let Some(cat) = by_name {
        return Ok((cat.to_string(), folder_name));
    }

    // Fallback: inspect ZIP table of contents (headers only, instant)
    let file = File::open(zip_path).map_err(|e| format!("Failed to open archive: {e}"))?;
    let archive = zip::ZipArchive::new(file).map_err(|e| format!("Invalid ZIP archive: {e}"))?;
    let mut has_pma_cfg = false;
    let mut has_index_php = false;
    for i in 0..archive.len().min(600) {
        let Ok(entry) = archive.name_for_index(i).ok_or(()) else {
            continue;
        };
        let en = entry.replace('\\', "/").to_ascii_lowercase();
        let base = en.rsplit('/').next().unwrap_or(&en);
        match base {
            "php.exe" | "php-cgi.exe" => return Ok(("php".into(), folder_name)),
            "httpd.exe" => return Ok(("apache".into(), folder_name)),
            "nginx.exe" => return Ok(("nginx".into(), folder_name)),
            "mariadbd.exe" | "mysqld.exe" => return Ok(("mysql".into(), folder_name)),
            "redis-server.exe" => return Ok(("redis".into(), folder_name)),
            "memcached.exe" => return Ok(("memcached".into(), folder_name)),
            "mailpit.exe" => return Ok(("mailpit".into(), folder_name)),
            "postgres.exe" => return Ok(("postgresql".into(), folder_name)),
            "mongod.exe" => return Ok(("mongodb".into(), folder_name)),
            "node.exe" => return Ok(("nodejs".into(), folder_name)),
            "python.exe" => return Ok(("python".into(), folder_name)),
            "config.sample.inc.php" => has_pma_cfg = true,
            "index.php" => has_index_php = true,
            _ => {}
        }
    }
    if has_pma_cfg && has_index_php {
        return Ok(("phpmyadmin".into(), folder_name));
    }
    Err(format!(
        "Could not auto-detect runtime type for '{stem_raw}.zip'. Select the engine manually in Add Runtime → Local Archive."
    ))
}

pub fn install_runtime_from_zip<F>(
    profile: &Profile,
    category: &str,
    zip_path: &str,
    folder_name: &str,
    on_progress: F,
) -> Result<String, String>
where
    F: Fn(InstallProgress),
{
    validate_safe_name(category)?;
    validate_safe_name(folder_name)?;
    let dest = if category == "phpmyadmin" {
        let target_name = if folder_name.to_ascii_lowercase().starts_with("phpmyadmin") {
            folder_name
        } else {
            "phpmyadmin"
        };
        PathBuf::from(&profile.root_dir).join("bin").join(target_name)
    } else {
        PathBuf::from(&profile.root_dir)
            .join("bin")
            .join(category)
            .join(folder_name)
    };
    on_progress(InstallProgress {
        item_id: folder_name.into(),
        task: folder_name.into(),
        stage: "extracting".into(),
        percent: 30,
        message: format!("Extracting {folder_name}…"),
    });
    let count = extract_zip_safe(Path::new(zip_path), &dest)?;
    on_progress(InstallProgress {
        item_id: folder_name.into(),
        task: folder_name.into(),
        stage: "configuring".into(),
        percent: 90,
        message: format!("Configuring {folder_name}…"),
    });
    Ok(format!("Installed {category}/{folder_name} ({count} files)."))
}

/// Splits `0..total` into up to `parts` contiguous inclusive `(start, end)` byte ranges.
pub fn compute_download_ranges(total: u64, parts: usize) -> Vec<(u64, u64)> {
    if total == 0 || parts == 0 {
        return Vec::new();
    }
    let count = parts.min(total as usize).max(1) as u64;
    let chunk = total / count;
    let mut out = Vec::with_capacity(count as usize);
    let mut start = 0u64;
    for i in 0..count {
        let end = if i + 1 == count {
            total - 1
        } else {
            start + chunk - 1
        };
        out.push((start, end));
        start = end + 1;
    }
    out
}

async fn download_parallel_ranges<F>(
    client: &reqwest::Client,
    url: &str,
    tmp_zip: &Path,
    total: u64,
    parts: usize,
    item_id: &str,
    folder_name: &str,
    cancel: &Arc<AtomicBool>,
    on_progress: &F,
) -> Result<bool, String>
where
    F: Fn(InstallProgress),
{
    let ranges = compute_download_ranges(total, parts);
    if ranges.len() < 2 {
        return Ok(false);
    }
    let started = std::time::Instant::now();
    let downloaded = Arc::new(std::sync::atomic::AtomicU64::new(0));
    let part_paths: Vec<PathBuf> = (0..ranges.len())
        .map(|i| tmp_zip.with_extension(format!("zip.part{i}")))
        .collect();

    let mut handles = Vec::with_capacity(ranges.len());
    for (i, (start, end)) in ranges.into_iter().enumerate() {
        let c = client.clone();
        let u = url.to_string();
        let path = part_paths[i].clone();
        let ctr = Arc::clone(&downloaded);
        let cancel_flag = Arc::clone(cancel);
        handles.push(tokio::spawn(async move {
            let resp = c
                .get(&u)
                .header(reqwest::header::RANGE, format!("bytes={start}-{end}"))
                .send()
                .await
                .map_err(|e| format!("Range request error: {e}"))?;
            if resp.status() != reqwest::StatusCode::PARTIAL_CONTENT {
                return Ok::<bool, String>(false);
            }
            let mut f = File::create(&path)
                .map_err(|e| format!("Failed creating temp part file: {e}"))?;
            let mut stream = resp.bytes_stream();
            while let Some(chunk_res) = stream.next().await {
                if cancel_flag.load(Ordering::SeqCst) {
                    return Err("Installation cancelled.".into());
                }
                let chunk = chunk_res.map_err(|e| format!("Download stream error: {e}"))?;
                f.write_all(&chunk)
                    .map_err(|e| format!("Failed writing temp part: {e}"))?;
                ctr.fetch_add(chunk.len() as u64, Ordering::Relaxed);
            }
            Ok(true)
        }));
    }

    let mut last_pct: u8 = 0;
    loop {
        if cancel.load(Ordering::SeqCst) {
            for h in &handles {
                h.abort();
            }
            for p in &part_paths {
                let _ = fs::remove_file(p);
            }
            return Err("Installation cancelled.".into());
        }
        let done = downloaded.load(Ordering::Relaxed);
        let pct = ((done * 78) / total).min(78) as u8;
        if pct >= last_pct + 2 || pct == 78 {
            last_pct = pct;
            let secs = started.elapsed().as_secs_f64().max(0.2);
            let mb_s = (done as f64 / 1_048_576.0) / secs;
            on_progress(InstallProgress {
                item_id: item_id.into(),
                task: folder_name.into(),
                stage: "downloading".into(),
                percent: pct.max(3),
                message: format!(
                    "Downloading ({}x) {:.1} / {:.1} MB • {:.1} MB/s",
                    part_paths.len(),
                    done as f64 / 1_048_576.0,
                    total as f64 / 1_048_576.0,
                    mb_s
                ),
            });
        }
        if handles.iter().all(|h| h.is_finished()) {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(120)).await;
    }

    let mut all_partial = true;
    let mut first_err: Option<String> = None;
    for h in handles {
        match h.await {
            Ok(Ok(true)) => {}
            Ok(Ok(false)) => all_partial = false,
            Ok(Err(e)) => {
                if first_err.is_none() {
                    first_err = Some(e);
                }
            }
            Err(e) => {
                if first_err.is_none() {
                    first_err = Some(format!("Parallel task error: {e}"));
                }
            }
        }
    }
    if let Some(err) = first_err {
        for p in &part_paths {
            let _ = fs::remove_file(p);
        }
        return Err(err);
    }
    if !all_partial {
        for p in &part_paths {
            let _ = fs::remove_file(p);
        }
        return Ok(false);
    }

    let mut out = File::create(tmp_zip).map_err(|e| format!("Failed assembling archive: {e}"))?;
    for p in &part_paths {
        let mut part = File::open(p).map_err(|e| format!("Failed reading part file: {e}"))?;
        std::io::copy(&mut part, &mut out)
            .map_err(|e| format!("Failed merging part file: {e}"))?;
        drop(part);
        let _ = fs::remove_file(p);
    }
    Ok(true)
}

pub async fn download_and_install_runtime<F>(
    profile: &Profile,
    item_id: &str,
    category: &str,
    url: &str,
    folder_name: &str,
    cancel: &Arc<AtomicBool>,
    on_progress: F,
) -> Result<String, String>
where
    F: Fn(InstallProgress),
{
    validate_safe_name(category)?;
    validate_safe_name(folder_name)?;
    if !url.starts_with("https://") {
        return Err("Only HTTPS download URLs are permitted.".into());
    }
    if cancel.load(Ordering::SeqCst) {
        return Err("Installation cancelled.".into());
    }

    on_progress(InstallProgress {
        item_id: item_id.into(),
        task: folder_name.into(),
        stage: "downloading".into(),
        percent: 2,
        message: format!("Connecting to download {folder_name}…"),
    });

    let tmp_zip = std::env::temp_dir()
        .join(format!("nls_dl_{}.zip", uuid::Uuid::new_v4().simple()));
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36 NeoLocalServer/2.1")
        .tcp_nodelay(true)
        .pool_max_idle_per_host(8)
        .connect_timeout(std::time::Duration::from_secs(30))
        .read_timeout(std::time::Duration::from_secs(90))
        .build()
        .map_err(|e| format!("HTTP client error: {e}"))?;

    let mut used_parallel = false;
    if let Ok(head) = client.head(url).send().await {
        let accepts_ranges = head
            .headers()
            .get(reqwest::header::ACCEPT_RANGES)
            .and_then(|v| v.to_str().ok())
            .map(|s| s.eq_ignore_ascii_case("bytes"))
            .unwrap_or(false);
        let head_len = head.content_length().unwrap_or(0);
        if accepts_ranges && head_len >= 4 * 1_048_576 {
            match download_parallel_ranges(
                &client,
                url,
                &tmp_zip,
                head_len,
                6,
                item_id,
                folder_name,
                cancel,
                &on_progress,
            )
            .await
            {
                Ok(true) => used_parallel = true,
                Ok(false) => used_parallel = false,
                Err(e) if e.contains("cancelled") => {
                    on_progress(InstallProgress {
                        item_id: item_id.into(),
                        task: folder_name.into(),
                        stage: "cancelled".into(),
                        percent: 0,
                        message: "Installation cancelled by user.".into(),
                    });
                    return Err(e);
                }
                Err(_) => used_parallel = false,
            }
        }
    }

    if !used_parallel {
        let resp = client.get(url).send().await.map_err(|e| {
            let msg = format!("Download failed: {e}");
            on_progress(InstallProgress {
                item_id: item_id.into(),
                task: folder_name.into(),
                stage: "error".into(),
                percent: 0,
                message: msg.clone(),
            });
            msg
        })?;
        if !resp.status().is_success() {
            let msg = format!("Server returned HTTP {}", resp.status());
            on_progress(InstallProgress {
                item_id: item_id.into(),
                task: folder_name.into(),
                stage: "error".into(),
                percent: 0,
                message: msg.clone(),
            });
            return Err(msg);
        }
        let total = resp.content_length().unwrap_or(0);
        let mut downloaded: u64 = 0;
        let started = std::time::Instant::now();
        let mut file = File::create(&tmp_zip)
            .map_err(|e| format!("Failed creating temp file: {e}"))?;
        let mut stream = resp.bytes_stream();
        let mut last_pct: u8 = 0;

        while let Some(chunk_res) = stream.next().await {
            if cancel.load(Ordering::SeqCst) {
                drop(file);
                let _ = fs::remove_file(&tmp_zip);
                on_progress(InstallProgress {
                    item_id: item_id.into(),
                    task: folder_name.into(),
                    stage: "cancelled".into(),
                    percent: 0,
                    message: "Installation cancelled by user.".into(),
                });
                return Err("Installation cancelled.".into());
            }
            let chunk = chunk_res.map_err(|e| format!("Download stream error: {e}"))?;
            file.write_all(&chunk)
                .map_err(|e| format!("Failed writing downloaded data: {e}"))?;
            downloaded += chunk.len() as u64;
            let secs = started.elapsed().as_secs_f64().max(0.2);
            let mb_s = (downloaded as f64 / 1_048_576.0) / secs;
            if total > 0 {
                let pct = ((downloaded * 78) / total).min(78) as u8;
                if pct >= last_pct + 2 || pct == 78 {
                    last_pct = pct;
                    on_progress(InstallProgress {
                        item_id: item_id.into(),
                        task: folder_name.into(),
                        stage: "downloading".into(),
                        percent: pct.max(3),
                        message: format!(
                            "Downloading {:.1} / {:.1} MB • {:.1} MB/s",
                            downloaded as f64 / 1_048_576.0,
                            total as f64 / 1_048_576.0,
                            mb_s
                        ),
                    });
                }
            } else if downloaded % (512 * 1024) < chunk.len() as u64 {
                on_progress(InstallProgress {
                    item_id: item_id.into(),
                    task: folder_name.into(),
                    stage: "downloading".into(),
                    percent: 40,
                    message: format!(
                        "Downloading {:.1} MB • {:.1} MB/s…",
                        downloaded as f64 / 1_048_576.0,
                        mb_s
                    ),
                });
            }
        }
        drop(file);
    }

    if cancel.load(Ordering::SeqCst) {
        let _ = fs::remove_file(&tmp_zip);
        return Err("Installation cancelled.".into());
    }

    let dest = if category == "phpmyadmin" {
        let pma_folder = if folder_name.to_ascii_lowercase().starts_with("phpmyadmin") {
            folder_name
        } else {
            "phpmyadmin"
        };
        PathBuf::from(&profile.root_dir).join("bin").join(pma_folder)
    } else {
        PathBuf::from(&profile.root_dir)
            .join("bin")
            .join(category)
            .join(folder_name)
    };
    on_progress(InstallProgress {
        item_id: item_id.into(),
        task: folder_name.into(),
        stage: "extracting".into(),
        percent: 82,
        message: format!("Extracting {folder_name}…"),
    });
    let res = extract_zip_safe(&tmp_zip, &dest);
    let _ = fs::remove_file(&tmp_zip);
    let count = res?;
    on_progress(InstallProgress {
        item_id: item_id.into(),
        task: folder_name.into(),
        stage: "configuring".into(),
        percent: 94,
        message: format!("Configuring {folder_name} ready to use…"),
    });
    Ok(format!(
        "Installed {category}/{folder_name} ({count} files)."
    ))
}

/// Resolves the official ionCube Loader Windows x64 ZIP URL for a PHP version & TS/NTS mode.
pub fn ioncube_windows_zip_url(
    php_version: &str,
    thread_safe: bool,
    folder_name: &str,
) -> (String, String) {
    let mut parts = php_version.split('.');
    let major: u32 = parts.next().and_then(|s| s.parse().ok()).unwrap_or(8);
    let minor: u32 = parts.next().and_then(|s| s.parse().ok()).unwrap_or(3);
    let vc = if major > 8
        || (major == 8 && minor >= 4)
        || folder_name.to_ascii_lowercase().contains("vs17")
    {
        "vc17"
    } else {
        "vc16"
    };
    let ts_seg = if thread_safe { "" } else { "nonts_" };
    (
        format!("https://downloads.ioncube.com/loader_downloads/ioncube_loaders_win_{ts_seg}{vc}_x86-64.zip"),
        format!("{major}.{minor}"),
    )
}

/// Downloads the official ionCube Loader Windows x64 package, extracts the matching DLL into
/// `<php_dir>\ext\`, enables it at the top of `php.ini` (before OPcache/Xdebug), and verifies via `php -v`.
pub async fn install_ioncube_for_php(
    php_dir: &Path,
    php_version: &str,
    thread_safe: bool,
) -> Result<String, String> {
    let folder = php_dir
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or(php_version);
    let (url, minor_ver) = ioncube_windows_zip_url(php_version, thread_safe, folder);
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(90))
        .user_agent("NeoLocalServer/2.1")
        .build()
        .map_err(|e| format!("HTTP client error: {e}"))?;
    let resp = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("Failed downloading ionCube ({url}): {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("ionCube download failed with HTTP {}.", resp.status()));
    }
    let bytes = resp
        .bytes()
        .await
        .map_err(|e| format!("Failed reading ionCube ZIP: {e}"))?;

    let target_prefix = format!("ioncube_loader_win_{minor_ver}").to_ascii_lowercase();
    let cursor = std::io::Cursor::new(bytes);
    let mut zip =
        zip::ZipArchive::new(cursor).map_err(|e| format!("Invalid ionCube ZIP archive: {e}"))?;

    let mut available = Vec::new();
    let mut matched_idx = None;
    let mut matched_name = String::new();
    for i in 0..zip.len() {
        let Ok(entry) = zip.by_index(i) else {
            continue;
        };
        let fname = Path::new(entry.name())
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_string();
        let low = fname.to_ascii_lowercase();
        if low.ends_with(".dll") {
            available.push(fname.clone());
            if low.starts_with(&target_prefix) && matched_idx.is_none() {
                matched_idx = Some(i);
                matched_name = fname;
            }
        }
    }
    let Some(idx) = matched_idx else {
        return Err(format!(
            "No ionCube DLL found for PHP {minor_ver} in package (available: {}).",
            available.join(", ")
        ));
    };

    let ext_dir = php_dir.join("ext");
    fs::create_dir_all(&ext_dir).map_err(|e| format!("Failed creating ext/ dir: {e}"))?;
    let mut entry = zip
        .by_index(idx)
        .map_err(|e| format!("Failed reading DLL from ZIP: {e}"))?;
    let dst_dll = ext_dir.join(&matched_name);
    let mut out_file =
        File::create(&dst_dll).map_err(|e| format!("Failed writing {}: {e}", dst_dll.display()))?;
    std::io::copy(&mut entry, &mut out_file)
        .map_err(|e| format!("Failed extracting ionCube DLL: {e}"))?;
    drop(out_file);

    crate::debug::set_ioncube_enabled(php_dir, &matched_name, true)?;

    let php_exe = php_dir.join("php.exe");
    let verified = if php_exe.is_file() {
        crate::util::silent_cmd(&php_exe)
            .arg("-v")
            .stdin(std::process::Stdio::null())
            .output()
            .ok()
            .map(|o| {
                format!(
                    "{}{}",
                    String::from_utf8_lossy(&o.stdout),
                    String::from_utf8_lossy(&o.stderr)
                )
                .to_ascii_lowercase()
                .contains("ioncube")
            })
            .unwrap_or(false)
    } else {
        false
    };

    if verified {
        Ok(format!(
            "Installed & verified ionCube Loader ({matched_name}) for PHP {php_version}."
        ))
    } else {
        Ok(format!(
            "Installed {matched_name} and enabled in php.ini for PHP {php_version}."
        ))
    }
}

/// Parses xdebug.org download page HTML and selects the best matching Windows x64 Xdebug DLL.
pub fn pick_xdebug_dll_from_html(
    html: &str,
    php_version: &str,
    thread_safe: bool,
    folder_name: &str,
) -> Option<(String, String)> {
    let mut parts = php_version.split('.');
    let major: u32 = parts.next().and_then(|s| s.parse().ok()).unwrap_or(8);
    let minor: u32 = parts.next().and_then(|s| s.parse().ok()).unwrap_or(4);
    let target_mm = format!("{major}.{minor}");
    let target_mode = if thread_safe { "ts" } else { "nts" };
    let prefer_vs = if major > 8
        || (major == 8 && minor >= 4)
        || folder_name.to_ascii_lowercase().contains("vs17")
    {
        "vs17"
    } else {
        "vs16"
    };

    let re = regex::Regex::new(
        r"php_xdebug-([0-9]+\.[0-9]+\.[0-9]+(?:[a-z0-9]+)?)-(\d+\.\d+)-(nts|ts)-(vs\d+)-x86_64\.dll",
    )
    .ok()?;
    let mut matches: Vec<(bool, String, bool, String)> = Vec::new();
    for cap in re.captures_iter(html) {
        let full_dll = cap[0].to_string();
        let xd_ver = cap[1].to_string();
        let mm = &cap[2];
        let mode = &cap[3];
        let vs = &cap[4];
        if mm != target_mm || !mode.eq_ignore_ascii_case(target_mode) {
            continue;
        }
        let is_stable = xd_ver.chars().all(|c| c.is_ascii_digit() || c == '.');
        let vs_match = vs.eq_ignore_ascii_case(prefer_vs);
        matches.push((is_stable, xd_ver, vs_match, full_dll));
    }
    matches.sort_by(|a, b| {
        b.0.cmp(&a.0)
            .then_with(|| crate::discovery::cmp_versions(&b.1, &a.1))
            .then_with(|| b.2.cmp(&a.2))
    });
    matches
        .into_iter()
        .next()
        .map(|(_, _, _, dll)| (dll.clone(), format!("https://xdebug.org/files/{dll}")))
}

/// Downloads the matching official Xdebug Windows x64 DLL into `<php_dir>\ext\php_xdebug.dll`,
/// configures `[xdebug]` in `php.ini`, and verifies it loads via `php -v`.
pub async fn install_xdebug_for_php(
    php_dir: &Path,
    php_version: &str,
    thread_safe: bool,
) -> Result<String, String> {
    let folder = php_dir
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or(php_version);
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(90))
        .tcp_nodelay(true)
        .user_agent("NeoLocalServer/2.1")
        .build()
        .map_err(|e| format!("HTTP client error: {e}"))?;

    let mut chosen: Option<(String, String)> = None;
    for page in ["https://xdebug.org/download", "https://xdebug.org/download/historical"] {
        if let Ok(resp) = client.get(page).send().await {
            if let Ok(html) = resp.text().await {
                if let Some(hit) = pick_xdebug_dll_from_html(&html, php_version, thread_safe, folder) {
                    chosen = Some(hit);
                    break;
                }
            }
        }
    }
    let Some((dll_name, url)) = chosen else {
        return Err(format!(
            "No official Windows Xdebug DLL found yet for PHP {php_version} ({}). Try PHP 8.1–8.5.",
            if thread_safe { "TS" } else { "NTS" }
        ));
    };

    let resp = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("Failed downloading Xdebug ({url}): {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("Xdebug download failed with HTTP {}.", resp.status()));
    }
    let bytes = resp
        .bytes()
        .await
        .map_err(|e| format!("Failed reading Xdebug DLL: {e}"))?;

    let ext_dir = php_dir.join("ext");
    fs::create_dir_all(&ext_dir).map_err(|e| format!("Failed creating ext/ dir: {e}"))?;
    let dst_dll = ext_dir.join("php_xdebug.dll");
    fs::write(&dst_dll, &bytes).map_err(|e| format!("Failed saving php_xdebug.dll: {e}"))?;

    let cfg = crate::debug::XdebugConfig {
        installed: true,
        enabled: true,
        mode: "debug,develop".into(),
        client_port: 9003,
        start_with_request: "trigger".into(),
        output_dir: String::new(),
    };
    crate::debug::update_xdebug_config(php_dir, &cfg)?;

    let php_exe = php_dir.join("php.exe");
    let verified = if php_exe.is_file() {
        crate::util::silent_cmd(&php_exe)
            .arg("-v")
            .stdin(std::process::Stdio::null())
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).to_ascii_lowercase().contains("xdebug"))
            .unwrap_or(false)
    } else {
        false
    };
    Ok(format!(
        "Installed {dll_name} for PHP {php_version}{}.",
        if verified { " and verified via php -v" } else { "" }
    ))
}

/// Offline instant import: copies selected runtime categories from C:\laragon\bin (read-only)
/// into profile.root_dir\bin and auto-configures every service ready to use.
pub fn import_stack_from_laragon<F>(
    profile: &mut Profile,
    laragon_path: &str,
    categories: &[String],
    cancel: &Arc<AtomicBool>,
    on_progress: F,
) -> Result<Vec<String>, String>
where
    F: Fn(InstallProgress),
{
    let src_root = Path::new(laragon_path);
    let src_bin = src_root.join("bin");
    if !src_bin.is_dir() {
        return Err(format!("Laragon bin/ folder not found at {laragon_path}"));
    }
    let dst_bin = PathBuf::from(&profile.root_dir).join("bin");
    fs::create_dir_all(&dst_bin).ok();

    let mut imported = Vec::new();
    let total = categories.len().max(1);

    for (idx, cat) in categories.iter().enumerate() {
        if cancel.load(Ordering::SeqCst) {
            return Err("Import cancelled.".into());
        }
        let base_pct = ((idx * 90) / total) as u8;
        on_progress(InstallProgress {
            item_id: format!("laragon-{cat}"),
            task: cat.clone(),
            stage: "extracting".into(),
            percent: base_pct.max(5),
            message: format!("Importing {cat} from {laragon_path}…"),
        });

        match cat.as_str() {
            "php" => {
                let mut dirs: Vec<PathBuf> = fs::read_dir(src_bin.join("php"))
                    .ok()
                    .map(|rd| rd.flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect())
                    .unwrap_or_default();
                dirs.sort();
                dirs.reverse();
                for d in dirs.into_iter().take(2) {
                    if let Some(name) = d.file_name().and_then(|n| n.to_str()) {
                        let _ = copy_dir_recursive(&d, &dst_bin.join("php").join(name));
                        let _ = auto_configure_after_install(profile, "php", name);
                        imported.push(format!("php/{name}"));
                    }
                }
            }
            "mysql" => {
                let mut dirs: Vec<PathBuf> = fs::read_dir(src_bin.join("mysql"))
                    .ok()
                    .map(|rd| rd.flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect())
                    .unwrap_or_default();
                dirs.sort();
                let picked = dirs
                    .iter()
                    .rev()
                    .find(|p| p.file_name().and_then(|n| n.to_str()).unwrap_or("").to_ascii_lowercase().starts_with("mariadb"))
                    .or_else(|| dirs.last())
                    .cloned();
                if let Some(d) = picked {
                    if let Some(name) = d.file_name().and_then(|n| n.to_str()) {
                        let _ = copy_dir_recursive(&d, &dst_bin.join("mysql").join(name));
                        let _ = auto_configure_after_install(profile, "mysql", name);
                        imported.push(format!("mysql/{name}"));
                    }
                }
            }
            "apache" => {
                let mut dirs: Vec<PathBuf> = fs::read_dir(src_bin.join("apache"))
                    .ok()
                    .map(|rd| rd.flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect())
                    .unwrap_or_default();
                dirs.sort();
                if let Some(d) = dirs.last() {
                    if let Some(name) = d.file_name().and_then(|n| n.to_str()) {
                        let _ = copy_dir_recursive(d, &dst_bin.join("apache").join(name));
                        // Copy mod_fcgid.so if present in Laragon so PHP NTS works with Apache immediately
                        let fcgid = src_root.join("etc/apache2/modules/mod_fcgid.so");
                        if fcgid.is_file() {
                            let dst_mod = PathBuf::from(&profile.root_dir).join("etc/apache2/modules");
                            fs::create_dir_all(&dst_mod).ok();
                            let _ = fs::copy(&fcgid, dst_mod.join("mod_fcgid.so"));
                        }
                        let _ = auto_configure_after_install(profile, "apache", name);
                        imported.push(format!("apache/{name}"));
                    }
                }
            }
            "nginx" | "mailpit" | "memcached" | "redis" => {
                let mut dirs: Vec<PathBuf> = fs::read_dir(src_bin.join(cat))
                    .ok()
                    .map(|rd| rd.flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect())
                    .unwrap_or_default();
                dirs.sort();
                if let Some(d) = dirs.last() {
                    if let Some(name) = d.file_name().and_then(|n| n.to_str()) {
                        let _ = copy_dir_recursive(d, &dst_bin.join(cat).join(name));
                        let _ = auto_configure_after_install(profile, cat, name);
                        imported.push(format!("{cat}/{name}"));
                    }
                }
            }
            "phpmyadmin" => {
                let pma = src_bin.join("phpmyadmin");
                if pma.is_dir() {
                    let _ = copy_dir_recursive(&pma, &dst_bin.join("phpmyadmin"));
                    let _ = auto_configure_after_install(profile, "phpmyadmin", "phpmyadmin");
                    imported.push("phpmyadmin".into());
                }
            }
            _ => {}
        }
    }

    on_progress(InstallProgress {
        item_id: "laragon-all".into(),
        task: "Laragon Import".into(),
        stage: "done".into(),
        percent: 100,
        message: format!("Imported & configured {} module(s).", imported.len()),
    });
    Ok(imported)
}

/// Safely deletes an installed runtime version directory after verifying strict containment
/// inside the active workspace's `bin/<category>` (or `bin/phpmyadmin*` / `etc/apps/phpmyadmin*`).
pub fn delete_runtime_version(
    profile: &Profile,
    category: &str,
    target_path: &str,
) -> Result<String, String> {
    let target = PathBuf::from(target_path);
    if !target.is_dir() {
        return Err(format!("Runtime folder not found: {}", target.display()));
    }
    let root = fs::canonicalize(&profile.root_dir)
        .map_err(|e| format!("Workspace root inaccessible: {e}"))?;
    let target_canon = fs::canonicalize(&target)
        .map_err(|e| format!("Failed to resolve target folder: {e}"))?;

    if target_canon == root {
        return Err("Refusing to delete workspace root directory.".into());
    }

    let allowed = if category == "phpmyadmin" {
        let mut ok = false;
        for base in [root.join("bin"), root.join("etc").join("apps")] {
            if let Ok(base_canon) = fs::canonicalize(&base) {
                if target_canon != base_canon && target_canon.starts_with(&base_canon) {
                    if let Ok(rel) = target_canon.strip_prefix(&base_canon) {
                        if let Some(first) = rel.components().next() {
                            if first
                                .as_os_str()
                                .to_string_lossy()
                                .to_ascii_lowercase()
                                .starts_with("phpmyadmin")
                            {
                                ok = true;
                                break;
                            }
                        }
                    }
                }
            }
        }
        ok
    } else {
        let cat_dir = root.join("bin").join(category);
        fs::canonicalize(&cat_dir)
            .map(|cat_canon| target_canon != cat_canon && target_canon.starts_with(&cat_canon))
            .unwrap_or(false)
    };

    if !allowed {
        return Err(format!(
            "Refusing to delete path outside managed runtime directory: {}",
            target.display()
        ));
    }

    let label = target
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or(category)
        .to_string();
    fs::remove_dir_all(&target_canon).map_err(|e| {
        format!(
            "Could not delete '{label}' (ensure no running service or editor locks files inside it): {e}"
        )
    })?;
    Ok(format!("Deleted {category} runtime '{label}'."))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn delete_runtime_version_enforces_strict_containment() {
        let root = std::env::temp_dir().join(format!("nls_del_rt_{}", uuid::Uuid::new_v4()));
        let mut prof = Profile::default_standalone();
        prof.root_dir = root.to_string_lossy().into_owned();
        let old_pma = root.join("etc/apps/phpmyadmin6");
        let old_php = root.join("bin/php/php-8.2.0");
        let www = root.join("www/mysite");
        fs::create_dir_all(&old_pma).unwrap();
        fs::create_dir_all(&old_php).unwrap();
        fs::create_dir_all(&www).unwrap();
        fs::write(old_pma.join("index.php"), b"<?php").unwrap();
        fs::write(old_php.join("php.exe"), b"stub").unwrap();

        // Must refuse www, bin, and category parent folders
        assert!(delete_runtime_version(&prof, "php", &www.to_string_lossy()).is_err());
        assert!(delete_runtime_version(&prof, "php", &root.join("bin/php").to_string_lossy()).is_err());
        assert!(delete_runtime_version(&prof, "phpmyadmin", &root.join("bin/php").to_string_lossy()).is_err());
        assert!(delete_runtime_version(&prof, "phpmyadmin", &root.join("etc/apps").to_string_lossy()).is_err());

        // Must delete legitimate runtime folders cleanly
        assert!(delete_runtime_version(&prof, "phpmyadmin", &old_pma.to_string_lossy()).is_ok());
        assert!(!old_pma.exists());
        assert!(delete_runtime_version(&prof, "php", &old_php.to_string_lossy()).is_ok());
        assert!(!old_php.exists());
        assert!(www.exists());

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn extracts_zip_and_strips_single_top_folder() {
        let dir = std::env::temp_dir().join(format!("nls_zip_test_{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        let zip_path = dir.join("sample.zip");
        {
            let f = File::create(&zip_path).unwrap();
            let mut zw = zip::ZipWriter::new(f);
            let opts = zip::write::SimpleFileOptions::default();
            zw.start_file("pkg-1.0/bin/hello.txt", opts).unwrap();
            zw.write_all(b"ok").unwrap();
            zw.finish().unwrap();
        }
        let dest = dir.join("out");
        let n = extract_zip_safe(&zip_path, &dest).unwrap();
        assert_eq!(n, 1);
        assert_eq!(fs::read_to_string(dest.join("bin/hello.txt")).unwrap(), "ok");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn configures_php_and_phpmyadmin_ready_to_use() {
        let dir = std::env::temp_dir().join(format!("nls_cfg_ready_{}", uuid::Uuid::new_v4()));
        let php = dir.join("bin/php/php-8.4.5");
        let pma = dir.join("bin/phpmyadmin");
        fs::create_dir_all(php.join("ext")).unwrap();
        fs::create_dir_all(&pma).unwrap();
        fs::write(
            php.join("php.ini-development"),
            "[PHP]\nmemory_limit = 128M\n;extension=curl\n;extension=mysqli\n;extension=mysqli\n",
        )
        .unwrap();
        fs::write(php.join("ext/php_curl.dll"), b"").unwrap();
        fs::write(php.join("ext/php_mysqli.dll"), b"").unwrap();

        configure_php_ready(&php, &dir).unwrap();
        let ini = fs::read_to_string(php.join("php.ini")).unwrap();
        assert!(ini.contains("memory_limit = 512M"));
        assert!(ini.contains("extension=curl"));
        assert!(!ini.contains(";extension=curl"));
        assert_eq!(ini.matches("\nextension=mysqli").count(), 1);

        fs::write(
            pma.join("index.php"),
            "<?php\ndeclare(strict_types=1);\nif (! defined('ROOT_PATH')) { define('ROOT_PATH', __DIR__); }\n",
        )
        .unwrap();
        configure_phpmyadmin_ready(&pma, 3306, true).unwrap();
        let pma_cfg = fs::read_to_string(pma.join("config.inc.php")).unwrap();
        assert!(pma_cfg.contains("blowfish_secret"));
        assert!(pma_cfg.contains("127.0.0.1"));
        assert!(pma_cfg.contains("'3306'"));
        let user_ini = fs::read_to_string(pma.join(".user.ini")).unwrap();
        assert!(user_ini.contains("display_errors = Off"));
        assert!(user_ini.contains("error_reporting = 6143"));
        let idx = fs::read_to_string(pma.join("index.php")).unwrap();
        assert_eq!(idx.matches("NeoLocalServer PHP 8.4+ guard").count(), 1);
        // Second call must remain idempotent
        configure_phpmyadmin_ready(&pma, 3306, false).unwrap();
        let idx2 = fs::read_to_string(pma.join("index.php")).unwrap();
        assert_eq!(idx2.matches("NeoLocalServer PHP 8.4+ guard").count(), 1);

        // phpMyAdmin 6 public/ entrypoint + short blowfish_secret upgrade (< 32 bytes)
        let pma6 = dir.join("phpmyadmin6");
        fs::create_dir_all(pma6.join("public")).unwrap();
        fs::write(
            pma6.join("public/index.php"),
            "<?php\ndeclare(strict_types=1);\necho 'pma6';\n",
        )
        .unwrap();
        fs::write(
            pma6.join("config.inc.php"),
            "<?php\n$cfg['blowfish_secret'] = 'short_secret';\n$cfg['Servers'][1]['port'] = 3306;\n",
        )
        .unwrap();
        configure_phpmyadmin_ready(&pma6, 3306, false).unwrap();
        assert!(pma6.join("public/.user.ini").is_file());
        let pma6_idx = fs::read_to_string(pma6.join("public/index.php")).unwrap();
        assert_eq!(pma6_idx.matches("NeoLocalServer PHP 8.4+ guard").count(), 1);
        let pma6_cfg = fs::read_to_string(pma6.join("config.inc.php")).unwrap();
        assert!(!pma6_cfg.contains("'short_secret'"));
        assert!(pma6_cfg.contains("$cfg['blowfish_secret'] = '"));
        assert!(pma6_cfg.contains("$cfg['Servers'][1]['port'] = 3306;"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn unwraps_apache_lounge_nested_apache24_folder() {
        let dir = std::env::temp_dir().join(format!("nls_apache_zip_{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        let zip_path = dir.join("httpd.zip");
        {
            let f = File::create(&zip_path).unwrap();
            let mut zw = zip::ZipWriter::new(f);
            let opts = zip::write::SimpleFileOptions::default();
            zw.start_file("ReadMe.txt", opts).unwrap();
            zw.write_all(b"apache lounge").unwrap();
            zw.start_file("Apache24/bin/httpd.exe", opts).unwrap();
            zw.write_all(b"stub").unwrap();
            zw.start_file("Apache24/conf/httpd.conf", opts).unwrap();
            zw.write_all(b"# conf").unwrap();
            zw.finish().unwrap();
        }
        let dest = dir.join("out");
        extract_zip_safe(&zip_path, &dest).unwrap();
        assert!(dest.join("bin/httpd.exe").is_file());
        assert!(dest.join("conf/httpd.conf").is_file());
        assert!(!dest.join("Apache24").exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn parses_live_php_and_nginx_directory_listings() {
        let php_html = r#"
            <a href="php-8.3.38-nts-Win32-vs16-x64.zip">php-8.3.38-nts</a>
            <a href="php-8.6.1-Win32-vs18-x64.zip">php-8.6.1-ts</a>
            <a href="php-8.6.1-nts-Win32-vs18-x64.zip">php-8.6.1-nts</a>
            <a href="php-8.5.14-Win32-vs17-x64.zip">php-8.5.14-ts</a>
        "#;
        let phps = parse_php_windows_listing(php_html);
        assert_eq!(phps.len(), 4);
        assert_eq!(phps[0].version, "8.6.1");
        assert!(phps[0].label.contains("Thread Safe"));
        assert!(phps[0].recommended);
        assert_eq!(phps[1].version, "8.6.1");
        assert!(phps[1].label.contains("NTS"));
        assert_eq!(phps[2].version, "8.5.14");

        let ng_html = r#"
            <a href="nginx-1.30.7.zip">1.30.7</a>
            <a href="nginx-1.31.8.zip">1.31.8</a>
            <a href="nginx-1.31.9.zip">1.31.9</a>
        "#;
        let ngs = parse_nginx_download_listing(ng_html);
        assert_eq!(ngs.len(), 2);
        assert_eq!(ngs[0].version, "1.31.9");
        assert_eq!(ngs[1].version, "1.30.7");
    }

    #[test]
    fn detects_runtime_category_from_zip_name_and_contents() {
        let dir = std::env::temp_dir().join(format!("nls_zip_det_{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();

        // 1. Detection by filename
        let p_php = dir.join("php-8.5.0-Win32-vs17-x64.zip");
        fs::write(&p_php, b"stub").unwrap();
        let (cat, folder) = detect_runtime_from_zip(&p_php).unwrap();
        assert_eq!(cat, "php");
        assert_eq!(folder, "php-8.5.0-Win32-vs17-x64");

        // 2. Detection by internal ZIP entries when filename is generic
        let p_generic = dir.join("my-custom-server.zip");
        {
            let f = File::create(&p_generic).unwrap();
            let mut zw = zip::ZipWriter::new(f);
            let opts = zip::write::SimpleFileOptions::default();
            zw.start_file("Apache24/bin/httpd.exe", opts).unwrap();
            zw.write_all(b"stub").unwrap();
            zw.finish().unwrap();
        }
        let (cat2, folder2) = detect_runtime_from_zip(&p_generic).unwrap();
        assert_eq!(cat2, "apache");
        assert_eq!(folder2, "my-custom-server");

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn resolves_official_ioncube_windows_urls() {
        let (u84n, v84n) = ioncube_windows_zip_url("8.4.5", false, "php-8.4.5-nts-Win32-vs17-x64");
        assert_eq!(v84n, "8.4");
        assert_eq!(
            u84n,
            "https://downloads.ioncube.com/loader_downloads/ioncube_loaders_win_nonts_vc17_x86-64.zip"
        );
        let (u84t, _) = ioncube_windows_zip_url("8.4.5", true, "php-8.4.5-Win32-vs17-x64");
        assert_eq!(
            u84t,
            "https://downloads.ioncube.com/loader_downloads/ioncube_loaders_win_vc17_x86-64.zip"
        );
        let (u83t, v83t) = ioncube_windows_zip_url("8.3.16", true, "php-8.3.16-Win32-vs16-x64");
        assert_eq!(v83t, "8.3");
        assert_eq!(
            u83t,
            "https://downloads.ioncube.com/loader_downloads/ioncube_loaders_win_vc16_x86-64.zip"
        );
        let (u81n, v81n) = ioncube_windows_zip_url("8.1.30", false, "php-8.1.30-nts-Win32-vs16-x64");
        assert_eq!(v81n, "8.1");
        assert_eq!(
            u81n,
            "https://downloads.ioncube.com/loader_downloads/ioncube_loaders_win_nonts_vc16_x86-64.zip"
        );
    }

    #[test]
    fn extracts_mariadb_stable_branches_and_python_ftp() {
        let mdb_json = serde_json::json!({
            "major_releases": [
                { "release_id": "13.2", "release_status": "RC", "release_support_type": "Rolling" },
                { "release_id": "13.1", "release_status": "Stable", "release_support_type": "Rolling" },
                { "release_id": "12.3", "release_status": "Stable", "release_support_type": "Long Term Support" },
                { "release_id": "11.8", "release_status": "Stable", "release_support_type": "Long Term Support" },
                { "release_id": "11.4", "release_status": "Stable", "release_support_type": "Long Term Support" }
            ]
        });
        let branches = extract_mariadb_stable_branches(&mdb_json, 3);
        assert_eq!(
            branches,
            vec![
                ("13.1".to_string(), "Rolling".to_string()),
                ("12.3".to_string(), "LTS".to_string()),
                ("11.8".to_string(), "LTS".to_string()),
            ]
        );

        let py_html = r#"
            <a href="3.11.9/">3.11.9/</a>
            <a href="3.13.2/">3.13.2/</a>
            <a href="3.13.3/">3.13.3/</a>
            <a href="3.14.0/">3.14.0/</a>
            <a href="3.15.1/">3.15.1/</a>
            <a href="3.15.3/">3.15.3/</a>
        "#;
        assert_eq!(parse_python_ftp_listing(py_html), vec!["3.15.3", "3.14.0"]);
    }

    #[test]
    fn phpmyadmin_catalog_matching_is_version_aware() {
        let installed = vec![crate::discovery::RuntimeEntry {
            category: "phpmyadmin".into(),
            version: "5.2.2".into(),
            is_active: true,
            folder_name: "phpmyadmin".into(),
            path: "C:/NeoLocalServer/bin/phpmyadmin".into(),
            executable: "C:/NeoLocalServer/bin/phpmyadmin/index.php".into(),
            thread_safe: None,
            engine: Some("phpmyadmin".into()),
            has_ini: true,
            has_xdebug: false,
        }];
        let pma_522 = CatalogItem {
            id: "phpmyadmin-5.2.2".into(),
            category: "phpmyadmin".into(),
            label: "phpMyAdmin 5.2.2".into(),
            version: "5.2.2".into(),
            folder_name: "phpmyadmin-5.2.2".into(),
            url: String::new(),
            note: String::new(),
            recommended: false,
            size_hint: String::new(),
        };
        let pma_523 = CatalogItem {
            id: "phpmyadmin-5.2.3".into(),
            version: "5.2.3".into(),
            folder_name: "phpmyadmin-5.2.3".into(),
            ..pma_522.clone()
        };
        let pma_60 = CatalogItem {
            id: "phpmyadmin-6.0-dev".into(),
            version: "6.0.0-dev".into(),
            folder_name: "phpmyadmin-6.0-dev".into(),
            ..pma_522.clone()
        };
        assert!(catalog_item_matches_list(&installed, &pma_522));
        assert!(!catalog_item_matches_list(&installed, &pma_523));
        assert!(!catalog_item_matches_list(&installed, &pma_60));
    }

    #[test]
    fn computes_contiguous_download_ranges() {
        let r = compute_download_ranges(100, 6);
        assert_eq!(r.len(), 6);
        assert_eq!(r.first().unwrap().0, 0);
        assert_eq!(r.last().unwrap().1, 99);
        for w in r.windows(2) {
            assert_eq!(w[0].1 + 1, w[1].0);
        }
        assert!(compute_download_ranges(0, 6).is_empty());
    }

    #[test]
    fn picks_best_xdebug_dll_for_php_version_and_mode() {
        let html = r#"
            <a href="/files/php_xdebug-3.6.0alpha1-8.4-nts-vs17-x86_64.dll">alpha</a>
            <a href="/files/php_xdebug-3.5.3-8.4-nts-vs17-x86_64.dll">8.4 nts</a>
            <a href="/files/php_xdebug-3.5.3-8.4-ts-vs17-x86_64.dll">8.4 ts</a>
            <a href="/files/php_xdebug-3.4.0-8.4-nts-vs17-x86_64.dll">old</a>
            <a href="/files/php_xdebug-3.5.3-8.3-ts-vs16-x86_64.dll">8.3 ts</a>
        "#;
        let (dll_nts, url_nts) =
            pick_xdebug_dll_from_html(html, "8.4.5", false, "php-8.4.5-nts-Win32-vs17-x64")
                .unwrap();
        assert_eq!(dll_nts, "php_xdebug-3.5.3-8.4-nts-vs17-x86_64.dll");
        assert_eq!(
            url_nts,
            "https://xdebug.org/files/php_xdebug-3.5.3-8.4-nts-vs17-x86_64.dll"
        );
        let (dll_ts, _) =
            pick_xdebug_dll_from_html(html, "8.3.16", true, "php-8.3.16-Win32-vs16-x64").unwrap();
        assert_eq!(dll_ts, "php_xdebug-3.5.3-8.3-ts-vs16-x86_64.dll");
        assert!(
            pick_xdebug_dll_from_html(html, "8.6.1", true, "php-8.6.1-Win32-vs18-x64").is_none()
        );
    }
}
