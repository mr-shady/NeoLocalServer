use crate::discovery::cmp_versions;
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::fs::File;
use std::io::Write;
use tauri::Emitter;

pub const GITHUB_RELEASES_API: &str =
    "https://api.github.com/repos/mr-shady/NeoLocalServer/releases";
const EMBEDDED_CHANGELOG: &str = include_str!("../../CHANGELOG.md");

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReleaseEntry {
    pub version: String,
    pub name: String,
    pub published_at: Option<String>,
    pub notes: String,
    pub html_url: String,
    pub download_url: Option<String>,
    pub asset_size: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateCheckResult {
    pub current_version: String,
    pub latest_version: String,
    pub has_update: bool,
    pub download_url: Option<String>,
    pub release_notes: String,
    pub releases: Vec<ReleaseEntry>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateProgress {
    pub percent: u8,
    pub message: String,
}

#[derive(Debug, Deserialize)]
struct GhAsset {
    name: String,
    browser_download_url: String,
    size: u64,
}

#[derive(Debug, Deserialize)]
struct GhRelease {
    tag_name: String,
    name: Option<String>,
    published_at: Option<String>,
    body: Option<String>,
    html_url: String,
    prerelease: bool,
    draft: bool,
    #[serde(default)]
    assets: Vec<GhAsset>,
}

pub fn current_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

/// Parses embedded CHANGELOG.md so users always see version history even offline.
pub fn parse_changelog_markdown(md: &str) -> Vec<ReleaseEntry> {
    let mut entries = Vec::new();
    let mut cur_ver = String::new();
    let mut cur_date: Option<String> = None;
    let mut cur_notes: Vec<String> = Vec::new();

    let flush = |ver: &mut String,
                 date: &mut Option<String>,
                 notes: &mut Vec<String>,
                 out: &mut Vec<ReleaseEntry>| {
        if !ver.is_empty() {
            out.push(ReleaseEntry {
                version: ver.clone(),
                name: format!("NeoLocalServer v{ver}"),
                published_at: date.clone(),
                notes: notes.join("\n").trim().to_string(),
                html_url: format!("https://github.com/mr-shady/NeoLocalServer/releases/tag/v{ver}"),
                download_url: None,
                asset_size: None,
            });
            ver.clear();
            *date = None;
            notes.clear();
        }
    };

    for line in md.lines() {
        let t = line.trim();
        if let Some(rest) = t.strip_prefix("## [") {
            flush(&mut cur_ver, &mut cur_date, &mut cur_notes, &mut entries);
            if let Some((v, tail)) = rest.split_once(']') {
                cur_ver = v.trim().trim_start_matches('v').to_string();
                let dt = tail.trim().trim_start_matches('-').trim();
                cur_date = if dt.is_empty() {
                    None
                } else {
                    Some(dt.to_string())
                };
            }
        } else if !cur_ver.is_empty() && !t.is_empty() {
            cur_notes.push(t.to_string());
        }
    }
    flush(&mut cur_ver, &mut cur_date, &mut cur_notes, &mut entries);
    entries
}

pub fn get_embedded_changelog() -> Vec<ReleaseEntry> {
    parse_changelog_markdown(EMBEDDED_CHANGELOG)
}

pub async fn check_for_updates() -> UpdateCheckResult {
    let cur = current_version();
    let fallback_entries = get_embedded_changelog();

    let client = match reqwest::Client::builder()
        .user_agent("NeoLocalServer-Updater/1.1")
        .timeout(std::time::Duration::from_secs(12))
        .build()
    {
        Ok(c) => c,
        Err(e) => {
            return UpdateCheckResult {
                current_version: cur.clone(),
                latest_version: cur,
                has_update: false,
                download_url: None,
                release_notes: fallback_entries
                    .first()
                    .map(|r| r.notes.clone())
                    .unwrap_or_default(),
                releases: fallback_entries,
                error: Some(format!("HTTP client error: {e}")),
            };
        }
    };

    match client.get(GITHUB_RELEASES_API).send().await {
        Ok(resp) if resp.status().is_success() => {
            let gh_list: Vec<GhRelease> = resp.json().await.unwrap_or_default();
            let mut releases: Vec<ReleaseEntry> = gh_list
                .into_iter()
                .filter(|r| !r.draft && !r.prerelease)
                .map(|r| {
                    let ver = r.tag_name.trim_start_matches('v').to_string();
                    let asset = r
                        .assets
                        .iter()
                        .find(|a| a.name.to_ascii_lowercase().ends_with("-setup.exe"))
                        .or_else(|| {
                            r.assets
                                .iter()
                                .find(|a| a.name.to_ascii_lowercase().ends_with(".exe"))
                        });
                    ReleaseEntry {
                        version: ver.clone(),
                        name: r.name.unwrap_or_else(|| format!("v{ver}")),
                        published_at: r.published_at.map(|d| d.chars().take(10).collect()),
                        notes: r.body.unwrap_or_default(),
                        html_url: r.html_url,
                        download_url: asset.map(|a| a.browser_download_url.clone()),
                        asset_size: asset.map(|a| a.size),
                    }
                })
                .collect();

            if releases.is_empty() {
                return UpdateCheckResult {
                    current_version: cur.clone(),
                    latest_version: cur,
                    has_update: false,
                    download_url: None,
                    release_notes: fallback_entries
                        .first()
                        .map(|r| r.notes.clone())
                        .unwrap_or_default(),
                    releases: fallback_entries,
                    error: None,
                };
            }

            let latest = releases[0].clone();
            let has_update = cmp_versions(&latest.version, &cur) == Ordering::Greater;
            // Append any older embedded changelog versions missing from GitHub Releases
            for fb in fallback_entries {
                if !releases.iter().any(|r| r.version == fb.version) {
                    releases.push(fb);
                }
            }

            UpdateCheckResult {
                current_version: cur,
                latest_version: latest.version,
                has_update,
                download_url: latest.download_url,
                release_notes: latest.notes,
                releases,
                error: None,
            }
        }
        Ok(resp) => {
            let status = resp.status();
            let err = if status.as_u16() == 404 {
                None
            } else {
                Some(format!("GitHub API returned HTTP {status}"))
            };
            UpdateCheckResult {
                current_version: cur.clone(),
                latest_version: cur,
                has_update: false,
                download_url: None,
                release_notes: fallback_entries
                    .first()
                    .map(|r| r.notes.clone())
                    .unwrap_or_default(),
                releases: fallback_entries,
                error: err,
            }
        }
        Err(e) => UpdateCheckResult {
            current_version: cur.clone(),
            latest_version: cur,
            has_update: false,
            download_url: None,
            release_notes: fallback_entries
                .first()
                .map(|r| r.notes.clone())
                .unwrap_or_default(),
            releases: fallback_entries,
            error: Some(format!("Unable to reach GitHub: {e}")),
        },
    }
}

pub async fn download_update_installer(
    download_url: &str,
    app: &tauri::AppHandle,
) -> Result<String, String> {
    if !download_url.starts_with("https://github.com/")
        && !download_url.starts_with("https://objects.githubusercontent.com/")
    {
        return Err("Refusing to download update from untrusted host.".into());
    }

    let tmp_exe = std::env::temp_dir().join("NeoLocalServer-Update-setup.exe");
    let client = reqwest::Client::builder()
        .user_agent("NeoLocalServer-Updater/1.1")
        .build()
        .map_err(|e| format!("HTTP client error: {e}"))?;
    let resp = client
        .get(download_url)
        .send()
        .await
        .map_err(|e| format!("Download failed: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("Server returned HTTP {}", resp.status()));
    }
    let total = resp.content_length().unwrap_or(0);
    let mut downloaded: u64 = 0;
    let mut file = File::create(&tmp_exe)
        .map_err(|e| format!("Failed creating temp installer: {e}"))?;
    let mut stream = resp.bytes_stream();
    let mut last_pct: u8 = 0;

    while let Some(chunk_res) = stream.next().await {
        let chunk = chunk_res.map_err(|e| format!("Download interrupted: {e}"))?;
        file.write_all(&chunk)
            .map_err(|e| format!("Failed writing installer: {e}"))?;
        downloaded += chunk.len() as u64;
        if total > 0 {
            let pct = ((downloaded * 100) / total).min(100) as u8;
            if pct >= last_pct + 2 || pct == 100 {
                last_pct = pct;
                let _ = app.emit(
                    "update-progress",
                    UpdateProgress {
                        percent: pct,
                        message: format!(
                            "Downloading update: {:.1} / {:.1} MB",
                            downloaded as f64 / 1_048_576.0,
                            total as f64 / 1_048_576.0
                        ),
                    },
                );
            }
        }
    }
    drop(file);
    let _ = app.emit(
        "update-progress",
        UpdateProgress {
            percent: 100,
            message: "Launching installer…".into(),
        },
    );
    Ok(tmp_exe.to_string_lossy().into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_embedded_changelog_entries() {
        let list = get_embedded_changelog();
        assert!(list.len() >= 3);
        assert_eq!(list[0].version, current_version());
        assert!(list.iter().any(|r| r.version == "1.1.0" && r.notes.contains("Server Prism")));
        assert!(list.iter().any(|r| r.version == "1.0.0"));
    }
}
