use crate::config::Profile;
use crate::util::validate_safe_name;
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::Write;
use std::path::{Component, Path, PathBuf};
use tauri::Emitter;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CatalogItem {
    pub id: String,
    pub category: String,
    pub label: String,
    pub version: String,
    pub folder_name: String,
    pub url: String,
    pub note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstallProgress {
    pub task: String,
    pub percent: u8,
    pub message: String,
}

pub fn get_runtime_catalog() -> Vec<CatalogItem> {
    vec![
        CatalogItem {
            id: "php-8.4-nts".into(),
            category: "php".into(),
            label: "PHP 8.4.5 (NTS x64 VS17)".into(),
            version: "8.4.5".into(),
            folder_name: "php-8.4.5-nts-Win32-vs17-x64".into(),
            url: "https://windows.php.net/downloads/releases/archives/php-8.4.5-nts-Win32-vs17-x64.zip".into(),
            note: "Latest PHP — ideal for Nginx FastCGI & Apache mod_fcgid".into(),
        },
        CatalogItem {
            id: "php-8.4-ts".into(),
            category: "php".into(),
            label: "PHP 8.4.5 (Thread Safe x64 VS17)".into(),
            version: "8.4.5".into(),
            folder_name: "php-8.4.5-Win32-vs17-x64".into(),
            url: "https://windows.php.net/downloads/releases/archives/php-8.4.5-Win32-vs17-x64.zip".into(),
            note: "Latest PHP — compatible with Apache mod_php".into(),
        },
        CatalogItem {
            id: "php-8.3-nts".into(),
            category: "php".into(),
            label: "PHP 8.3.16 (NTS x64 VS16)".into(),
            version: "8.3.16".into(),
            folder_name: "php-8.3.16-nts-Win32-vs16-x64".into(),
            url: "https://windows.php.net/downloads/releases/archives/php-8.3.16-nts-Win32-vs16-x64.zip".into(),
            note: "Popular LTS PHP — Nginx & Apache mod_fcgid".into(),
        },
        CatalogItem {
            id: "php-8.3-ts".into(),
            category: "php".into(),
            label: "PHP 8.3.16 (Thread Safe x64 VS16)".into(),
            version: "8.3.16".into(),
            folder_name: "php-8.3.16-Win32-vs16-x64".into(),
            url: "https://windows.php.net/downloads/releases/archives/php-8.3.16-Win32-vs16-x64.zip".into(),
            note: "Popular LTS PHP — Apache mod_php".into(),
        },
        CatalogItem {
            id: "mariadb-11.4".into(),
            category: "mysql".into(),
            label: "MariaDB 11.4.5 LTS (WinX64)".into(),
            version: "11.4.5".into(),
            folder_name: "mariadb-11.4.5-winx64".into(),
            url: "https://archive.mariadb.org/mariadb-11.4.5/winx64-packages/mariadb-11.4.5-winx64.zip".into(),
            note: "Default recommended database engine (LTS)".into(),
        },
        CatalogItem {
            id: "nginx-1.27".into(),
            category: "nginx".into(),
            label: "Nginx 1.27.4 (Windows)".into(),
            version: "1.27.4".into(),
            folder_name: "nginx-1.27.4".into(),
            url: "https://nginx.org/download/nginx-1.27.4.zip".into(),
            note: "Lightweight high-concurrency web server".into(),
        },
        CatalogItem {
            id: "mailpit-1.22".into(),
            category: "mailpit".into(),
            label: "Mailpit 1.22.3 (Windows amd64)".into(),
            version: "1.22.3".into(),
            folder_name: "1.22.3".into(),
            url: "https://github.com/axllent/mailpit/releases/download/v1.22.3/mailpit-windows-amd64.zip".into(),
            note: "Local SMTP catcher with Web UI on :8025".into(),
        },
        CatalogItem {
            id: "phpmyadmin-5.2".into(),
            category: "phpmyadmin".into(),
            label: "phpMyAdmin 5.2.2 (All Languages)".into(),
            version: "5.2.2".into(),
            folder_name: "phpmyadmin".into(),
            url: "https://files.phpmyadmin.net/phpMyAdmin/5.2.2/phpMyAdmin-5.2.2-all-languages.zip".into(),
            note: "Web database manager available at /phpmyadmin".into(),
        },
    ]
}

/// Copies an already-extracted runtime folder into bin/<category>/<folder_name>.
pub fn install_runtime_folder(
    profile: &Profile,
    category: &str,
    source_folder: &str,
    folder_name: &str,
) -> Result<String, String> {
    validate_safe_name(category)?;
    validate_safe_name(folder_name)?;
    let src = Path::new(source_folder);
    if !src.is_dir() {
        return Err(format!("Source folder does not exist: {source_folder}"));
    }
    let dest = if category == "phpmyadmin" {
        PathBuf::from(&profile.root_dir).join("bin").join("phpmyadmin")
    } else {
        PathBuf::from(&profile.root_dir)
            .join("bin")
            .join(category)
            .join(folder_name)
    };
    let mut copied = 0usize;
    for entry in walkdir::WalkDir::new(src).follow_links(false).into_iter().flatten() {
        let p = entry.path();
        let Ok(rel) = p.strip_prefix(src) else {
            continue;
        };
        let target = dest.join(rel);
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
    Ok(format!("Imported {category}/{folder_name} ({copied} files)."))
}

/// Extracts a ZIP archive into `dest_dir` with strict zip-slip protection.
pub fn extract_zip_safe(zip_path: &Path, dest_dir: &Path) -> Result<usize, String> {
    let file = File::open(zip_path).map_err(|e| format!("Failed to open archive: {e}"))?;
    let mut archive =
        zip::ZipArchive::new(file).map_err(|e| format!("Invalid ZIP archive: {e}"))?;
    fs::create_dir_all(dest_dir)
        .map_err(|e| format!("Failed to create destination folder: {e}"))?;

    // Detect if archive wraps all entries inside a single top-level folder so we don't double-nest.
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
        // Zip-slip protection: reject absolute paths and `..` components.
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
    Ok(extracted)
}

pub fn install_runtime_from_zip(
    profile: &Profile,
    category: &str,
    zip_path: &str,
    folder_name: &str,
    app: &tauri::AppHandle,
) -> Result<String, String> {
    validate_safe_name(category)?;
    validate_safe_name(folder_name)?;
    let dest = PathBuf::from(&profile.root_dir)
        .join("bin")
        .join(category)
        .join(folder_name);
    let _ = app.emit(
        "runtime-progress",
        InstallProgress {
            task: folder_name.into(),
            percent: 20,
            message: format!("Extracting {folder_name}..."),
        },
    );
    let count = extract_zip_safe(Path::new(zip_path), &dest)?;
    let _ = app.emit(
        "runtime-progress",
        InstallProgress {
            task: folder_name.into(),
            percent: 100,
            message: format!("Installed {folder_name} ({count} files)."),
        },
    );
    Ok(format!("Installed {category}/{folder_name} ({count} files)."))
}

pub async fn download_and_install_runtime(
    profile: &Profile,
    category: &str,
    url: &str,
    folder_name: &str,
    app: &tauri::AppHandle,
) -> Result<String, String> {
    validate_safe_name(category)?;
    validate_safe_name(folder_name)?;
    if !url.starts_with("https://") {
        return Err("Only HTTPS download URLs are permitted.".into());
    }

    let tmp_zip = std::env::temp_dir()
        .join(format!("nls_dl_{}.zip", uuid::Uuid::new_v4().simple()));
    let client = reqwest::Client::builder()
        .user_agent("NeoLocalServer/1.0")
        .build()
        .map_err(|e| format!("HTTP client error: {e}"))?;
    let resp = client
        .get(url)
        .send()
        .await
        .map_err(|e| format!("Download failed: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("Server returned HTTP {}", resp.status()));
    }
    let total = resp.content_length().unwrap_or(0);
    let mut downloaded: u64 = 0;
    let mut file = File::create(&tmp_zip)
        .map_err(|e| format!("Failed creating temp file: {e}"))?;
    let mut stream = resp.bytes_stream();
    let mut last_pct: u8 = 0;

    while let Some(chunk_res) = stream.next().await {
        let chunk = chunk_res.map_err(|e| format!("Download stream error: {e}"))?;
        file.write_all(&chunk)
            .map_err(|e| format!("Failed writing downloaded data: {e}"))?;
        downloaded += chunk.len() as u64;
        if total > 0 {
            let pct = ((downloaded * 80) / total) as u8;
            if pct >= last_pct + 2 || pct == 80 {
                last_pct = pct;
                let _ = app.emit(
                    "runtime-progress",
                    InstallProgress {
                        task: folder_name.into(),
                        percent: pct,
                        message: format!(
                            "Downloading {:.1} / {:.1} MB",
                            downloaded as f64 / 1_048_576.0,
                            total as f64 / 1_048_576.0
                        ),
                    },
                );
            }
        }
    }
    drop(file);

    let dest = PathBuf::from(&profile.root_dir)
        .join("bin")
        .join(category)
        .join(folder_name);
    let _ = app.emit(
        "runtime-progress",
        InstallProgress {
            task: folder_name.into(),
            percent: 85,
            message: format!("Extracting {folder_name}..."),
        },
    );
    let res = extract_zip_safe(&tmp_zip, &dest);
    let _ = fs::remove_file(&tmp_zip);
    let count = res?;
    let _ = app.emit(
        "runtime-progress",
        InstallProgress {
            task: folder_name.into(),
            percent: 100,
            message: format!("Installed {folder_name} ({count} files)."),
        },
    );
    Ok(format!("Downloaded & installed {category}/{folder_name} ({count} files)."))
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
}
