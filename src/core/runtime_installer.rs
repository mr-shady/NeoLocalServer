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
            label: "Apache 2.4.66 (Win64 VS17)".into(),
            version: "2.4.66".into(),
            folder_name: "httpd-2.4.66-251206-win64-VS17".into(),
            url: "https://www.apachelounge.com/download/VS17/binaries/httpd-2.4.66-251206-win64-VS17.zip".into(),
            note: "Default web server — HTTPS, .htaccess, auto Virtual Hosts & mod_php".into(),
            recommended: true,
            size_hint: "~12 MB".into(),
        },
        CatalogItem {
            id: "php-8.4-ts".into(),
            category: "php".into(),
            label: "PHP 8.4.5 (Thread Safe x64 VS17)".into(),
            version: "8.4.5".into(),
            folder_name: "php-8.4.5-Win32-vs17-x64".into(),
            url: "https://windows.php.net/downloads/releases/archives/php-8.4.5-Win32-vs17-x64.zip".into(),
            note: "Latest PHP — pairs natively with Apache mod_php".into(),
            recommended: true,
            size_hint: "~31 MB".into(),
        },
        CatalogItem {
            id: "php-8.3-ts".into(),
            category: "php".into(),
            label: "PHP 8.3.16 (Thread Safe x64 VS16)".into(),
            version: "8.3.16".into(),
            folder_name: "php-8.3.16-Win32-vs16-x64".into(),
            url: "https://windows.php.net/downloads/releases/archives/php-8.3.16-Win32-vs16-x64.zip".into(),
            note: "LTS favorite for WordPress & Laravel with Apache".into(),
            recommended: true,
            size_hint: "~30 MB".into(),
        },
        CatalogItem {
            id: "php-8.4-nts".into(),
            category: "php".into(),
            label: "PHP 8.4.5 (NTS x64 VS17)".into(),
            version: "8.4.5".into(),
            folder_name: "php-8.4.5-nts-Win32-vs17-x64".into(),
            url: "https://windows.php.net/downloads/releases/archives/php-8.4.5-nts-Win32-vs17-x64.zip".into(),
            note: "Latest PHP NTS — for Nginx FastCGI & Apache mod_fcgid".into(),
            recommended: false,
            size_hint: "~31 MB".into(),
        },
        CatalogItem {
            id: "php-8.3-nts".into(),
            category: "php".into(),
            label: "PHP 8.3.16 (NTS x64 VS16)".into(),
            version: "8.3.16".into(),
            folder_name: "php-8.3.16-nts-Win32-vs16-x64".into(),
            url: "https://windows.php.net/downloads/releases/archives/php-8.3.16-nts-Win32-vs16-x64.zip".into(),
            note: "LTS NTS for Nginx FastCGI & mod_fcgid".into(),
            recommended: false,
            size_hint: "~30 MB".into(),
        },
        CatalogItem {
            id: "mariadb-11.4".into(),
            category: "mysql".into(),
            label: "MariaDB 11.4.5 LTS (WinX64)".into(),
            version: "11.4.5".into(),
            folder_name: "mariadb-11.4.5-winx64".into(),
            url: "https://archive.mariadb.org/mariadb-11.4.5/winx64-packages/mariadb-11.4.5-winx64.zip".into(),
            note: "Default database engine (LTS, fast, Laragon-compatible)".into(),
            recommended: true,
            size_hint: "~88 MB".into(),
        },
        CatalogItem {
            id: "phpmyadmin-5.2".into(),
            category: "phpmyadmin".into(),
            label: "phpMyAdmin 5.2.2 (All Languages)".into(),
            version: "5.2.2".into(),
            folder_name: "phpmyadmin".into(),
            url: "https://files.phpmyadmin.net/phpMyAdmin/5.2.2/phpMyAdmin-5.2.2-all-languages.zip".into(),
            note: "Web database manager auto-configured at /phpmyadmin".into(),
            recommended: true,
            size_hint: "~14 MB".into(),
        },
        CatalogItem {
            id: "nginx-1.27".into(),
            category: "nginx".into(),
            label: "Nginx 1.27.4 (Windows)".into(),
            version: "1.27.4".into(),
            folder_name: "nginx-1.27.4".into(),
            url: "https://nginx.org/download/nginx-1.27.4.zip".into(),
            note: "Optional lightweight web server (pairs with PHP NTS)".into(),
            recommended: false,
            size_hint: "~2 MB".into(),
        },
        CatalogItem {
            id: "mailpit-1.22".into(),
            category: "mailpit".into(),
            label: "Mailpit 1.22.3 (Windows amd64)".into(),
            version: "1.22.3".into(),
            folder_name: "1.22.3".into(),
            url: "https://github.com/axllent/mailpit/releases/download/v1.22.3/mailpit-windows-amd64.zip".into(),
            note: "Local SMTP catcher with Web UI on :8025".into(),
            recommended: false,
            size_hint: "~11 MB".into(),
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
    ]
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
pub fn configure_phpmyadmin_ready(pma_dir: &Path, port: u16, force: bool) -> Result<(), String> {
    let tmp_dir = pma_dir.join("tmp");
    fs::create_dir_all(&tmp_dir).ok();

    // Always ensure .user.ini + .htaccess + index.php runtime guard silence PHP 8.4+ E_DEPRECATED spam in phpMyAdmin 5.2.x.
    // 6143 == E_ALL & ~E_DEPRECATED & ~E_USER_DEPRECATED & ~E_STRICT on PHP 8.x.
    let user_ini = pma_dir.join(".user.ini");
    let _ = atomic_write(
        &user_ini,
        b"; Managed by NeoLocalServer - keeps phpMyAdmin 5.2 clean on PHP 8.4+\ndisplay_errors = Off\ndisplay_startup_errors = Off\nerror_reporting = 6143\n",
    );

    // Inject idempotent runtime guard into index.php BEFORE vendor/autoload.php compiles legacy Safe\ wrappers.
    // Works universally on Apache mod_php, Apache mod_fcgid, and Nginx FastCGI (where alias sits outside DOCUMENT_ROOT).
    let idx_php = pma_dir.join("index.php");
    if idx_php.is_file() {
        if let Ok(src) = fs::read_to_string(&idx_php) {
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
                    let _ = atomic_write(&idx_php, patched.as_bytes());
                }
            }
        }
    }

    let cfg_path = pma_dir.join("config.inc.php");
    if cfg_path.is_file() && !force {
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
            if profile.active_versions.mysql.is_none()
                || folder_name.to_ascii_lowercase().contains("mariadb")
            {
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
            let pma_dir = bin.join("phpmyadmin");
            let port = profile.services.get("mysql").map(|c| c.port).unwrap_or(3306);
            let _ = configure_phpmyadmin_ready(&pma_dir, port, false);
            profile.phpmyadmin_enabled = true;
            profile.active_phpmyadmin = Some(folder_name.to_string());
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
        PathBuf::from(&profile.root_dir).join("bin").join("phpmyadmin")
    } else {
        PathBuf::from(&profile.root_dir)
            .join("bin")
            .join(category)
            .join(folder_name)
    };
    let copied = copy_dir_recursive(Path::new(source_folder), &dest)?;
    Ok(format!("Imported {category}/{folder_name} ({copied} files)."))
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
        PathBuf::from(&profile.root_dir).join("bin").join("phpmyadmin")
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
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36 NeoLocalServer/2.0")
        .connect_timeout(std::time::Duration::from_secs(30))
        .read_timeout(std::time::Duration::from_secs(90))
        .build()
        .map_err(|e| format!("HTTP client error: {e}"))?;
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
                        "Downloading {:.1} / {:.1} MB",
                        downloaded as f64 / 1_048_576.0,
                        total as f64 / 1_048_576.0
                    ),
                });
            }
        } else if downloaded % (512 * 1024) < chunk.len() as u64 {
            on_progress(InstallProgress {
                item_id: item_id.into(),
                task: folder_name.into(),
                stage: "downloading".into(),
                percent: 40,
                message: format!("Downloading {:.1} MB…", downloaded as f64 / 1_048_576.0),
            });
        }
    }
    drop(file);

    if cancel.load(Ordering::SeqCst) {
        let _ = fs::remove_file(&tmp_zip);
        return Err("Installation cancelled.".into());
    }

    let dest = if category == "phpmyadmin" {
        PathBuf::from(&profile.root_dir).join("bin").join("phpmyadmin")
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

#[cfg(test)]
mod tests {
    use super::*;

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
}
