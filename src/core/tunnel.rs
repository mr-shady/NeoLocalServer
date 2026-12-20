use crate::util::silent_cmd;
use futures_util::StreamExt;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Stdio};
use std::sync::{mpsc, Mutex, OnceLock};
use std::time::{Duration, Instant};

static CACHED_CLOUDFLARED: OnceLock<Mutex<Option<PathBuf>>> = OnceLock::new();

const CLOUDFLARED_WIN64_URL: &str =
    "https://github.com/cloudflare/cloudflared/releases/latest/download/cloudflared-windows-amd64.exe";

pub struct RunningTunnel {
    pub child: Child,
    pub info: ActiveTunnelInfo,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActiveTunnelInfo {
    pub site_name: String,
    pub domain: String,
    pub local_url: String,
    pub public_url: String,
    pub provider: String,
    pub pid: u32,
    pub started_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TunnelStatus {
    pub cloudflared_installed: bool,
    pub cloudflared_path: Option<String>,
    pub active_tunnels: Vec<ActiveTunnelInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TunnelProgress {
    pub percent: u8,
    pub message: String,
}

pub fn find_cloudflared(root_dir: &Path) -> Option<PathBuf> {
    let managed = root_dir.join("bin").join("cloudflared").join("cloudflared.exe");
    if managed.is_file() {
        return Some(managed);
    }
    let cache = CACHED_CLOUDFLARED.get_or_init(|| Mutex::new(None));
    if let Ok(g) = cache.lock() {
        if let Some(ref p) = *g {
            if p.is_file() {
                return Some(p.clone());
            }
        }
    }
    #[cfg(windows)]
    {
        for known in [
            r"C:\Program Files (x86)\cloudflared\cloudflared.exe",
            r"C:\Program Files\cloudflared\cloudflared.exe",
        ] {
            let p = PathBuf::from(known);
            if p.is_file() {
                if let Ok(mut g) = cache.lock() {
                    *g = Some(p.clone());
                }
                return Some(p);
            }
        }
        if let Ok(out) = silent_cmd("where").arg("cloudflared").output() {
            if out.status.success() {
                if let Some(first) = String::from_utf8_lossy(&out.stdout).lines().next() {
                    let p = PathBuf::from(first.trim());
                    if p.is_file() {
                        if let Ok(mut g) = cache.lock() {
                            *g = Some(p.clone());
                        }
                        return Some(p);
                    }
                }
            }
        }
    }
    None
}

pub fn extract_trycloudflare_url(line: &str) -> Option<String> {
    let re = Regex::new(r"https://[a-zA-Z0-9-]+\.trycloudflare\.com").ok()?;
    re.find(line).map(|m| m.as_str().to_string())
}

pub async fn install_cloudflared<F>(root_dir: &Path, on_progress: F) -> Result<String, String>
where
    F: Fn(TunnelProgress),
{
    let dir = root_dir.join("bin").join("cloudflared");
    fs::create_dir_all(&dir).map_err(|e| format!("Failed creating bin/cloudflared: {e}"))?;
    let dest = dir.join("cloudflared.exe");
    let tmp = dir.join("cloudflared.exe.tmp");

    on_progress(TunnelProgress {
        percent: 4,
        message: "Connecting to GitHub for Cloudflare Tunnel…".into(),
    });

    let client = reqwest::Client::builder()
        .user_agent("NeoLocalServer/2.0")
        .connect_timeout(Duration::from_secs(30))
        .read_timeout(Duration::from_secs(90))
        .build()
        .map_err(|e| format!("HTTP client error: {e}"))?;

    let resp = client
        .get(CLOUDFLARED_WIN64_URL)
        .send()
        .await
        .map_err(|e| format!("Failed downloading cloudflared: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("GitHub returned HTTP {}", resp.status()));
    }

    let total = resp.content_length().unwrap_or(0);
    let mut downloaded: u64 = 0;
    let mut file = File::create(&tmp).map_err(|e| format!("Failed creating file: {e}"))?;
    let mut stream = resp.bytes_stream();
    let mut last_pct: u8 = 0;

    while let Some(chunk_res) = stream.next().await {
        let chunk = chunk_res.map_err(|e| format!("Download interrupted: {e}"))?;
        file.write_all(&chunk)
            .map_err(|e| format!("Failed writing cloudflared: {e}"))?;
        downloaded += chunk.len() as u64;
        if total > 0 {
            let pct = ((downloaded * 98) / total).min(98) as u8;
            if pct >= last_pct + 3 || pct == 98 {
                last_pct = pct;
                on_progress(TunnelProgress {
                    percent: pct.max(5),
                    message: format!(
                        "Downloading cloudflared ({:.1} / {:.1} MB)…",
                        downloaded as f64 / 1_048_576.0,
                        total as f64 / 1_048_576.0
                    ),
                });
            }
        }
    }
    drop(file);
    let _ = fs::remove_file(&dest);
    fs::rename(&tmp, &dest).map_err(|e| format!("Failed finalizing cloudflared.exe: {e}"))?;

    on_progress(TunnelProgress {
        percent: 100,
        message: "Cloudflare Tunnel ready.".into(),
    });
    Ok(dest.to_string_lossy().into_owned())
}

pub fn collect_tunnel_status(
    root_dir: &Path,
    tunnels: &Mutex<HashMap<String, RunningTunnel>>,
) -> TunnelStatus {
    let cf = find_cloudflared(root_dir);
    let mut map = tunnels.lock().unwrap();
    let dead: Vec<String> = map
        .iter_mut()
        .filter_map(|(k, rt)| match rt.child.try_wait() {
            Ok(Some(_)) => Some(k.clone()),
            _ => None,
        })
        .collect();
    for k in dead {
        map.remove(&k);
    }
    let mut active: Vec<ActiveTunnelInfo> = map.values().map(|v| v.info.clone()).collect();
    active.sort_by(|a, b| a.site_name.cmp(&b.site_name));
    TunnelStatus {
        cloudflared_installed: cf.is_some(),
        cloudflared_path: cf.map(|p| p.to_string_lossy().into_owned()),
        active_tunnels: active,
    }
}

pub fn start_tunnel(
    root_dir: &Path,
    site_name: &str,
    domain: &str,
    local_port: u16,
    tunnels: &Mutex<HashMap<String, RunningTunnel>>,
) -> Result<ActiveTunnelInfo, String> {
    {
        let mut map = tunnels.lock().unwrap();
        if let Some(existing) = map.get_mut(site_name) {
            if matches!(existing.child.try_wait(), Ok(None)) {
                return Ok(existing.info.clone());
            }
            map.remove(site_name);
        }
    }

    let cf_exe = find_cloudflared(root_dir)
        .ok_or("Cloudflare Tunnel (cloudflared.exe) is not installed. Click Install first.")?;
    let local_url = format!("http://127.0.0.1:{local_port}");
    let mut child = silent_cmd(&cf_exe)
        .args([
            "tunnel",
            "--url",
            &local_url,
            "--http-host-header",
            domain,
            "--no-autoupdate",
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Failed launching cloudflared: {e}"))?;

    let pid = child.id();
    let stderr = child
        .stderr
        .take()
        .ok_or("Failed to attach to cloudflared stderr stream")?;

    let (tx, rx) = mpsc::channel::<Result<String, String>>();
    std::thread::spawn(move || {
        let reader = BufReader::new(stderr);
        let mut found = false;
        let mut tail_err = String::new();
        for line in reader.lines().map_while(Result::ok) {
            if !found {
                if let Some(url) = extract_trycloudflare_url(&line) {
                    found = true;
                    let _ = tx.send(Ok(url));
                } else if line.to_ascii_lowercase().contains("error")
                    || line.to_ascii_lowercase().contains("failed")
                {
                    tail_err = line;
                }
            }
            // Keep draining stderr after URL is found so cloudflared never blocks on a full pipe.
        }
        if !found {
            let msg = if tail_err.is_empty() {
                "cloudflared exited before assigning a public URL.".into()
            } else {
                tail_err
            };
            let _ = tx.send(Err(msg));
        }
    });

    let deadline = Instant::now() + Duration::from_secs(20);
    let public_url = loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            let _ = child.kill();
            return Err("Timed out waiting for Cloudflare Quick Tunnel URL (check internet access).".into());
        }
        match rx.recv_timeout(remaining.min(Duration::from_millis(400))) {
            Ok(Ok(url)) => break url,
            Ok(Err(e)) => {
                let _ = child.kill();
                return Err(e);
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {
                if let Ok(Some(status)) = child.try_wait() {
                    return Err(format!("cloudflared exited early ({status})."));
                }
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                let _ = child.kill();
                return Err("cloudflared stream closed unexpectedly.".into());
            }
        }
    };

    let info = ActiveTunnelInfo {
        site_name: site_name.to_string(),
        domain: domain.to_string(),
        local_url,
        public_url,
        provider: "Cloudflare Quick Tunnel".into(),
        pid,
        started_at: chrono::Local::now().format("%H:%M:%S").to_string(),
    };

    let mut map = tunnels.lock().unwrap();
    map.insert(
        site_name.to_string(),
        RunningTunnel {
            child,
            info: info.clone(),
        },
    );
    Ok(info)
}

pub fn stop_tunnel(
    site_name: &str,
    tunnels: &Mutex<HashMap<String, RunningTunnel>>,
) -> Result<String, String> {
    let mut map = tunnels.lock().unwrap();
    if let Some(mut rt) = map.remove(site_name) {
        let _ = rt.child.kill();
        let _ = rt.child.wait();
        Ok(format!("Stopped public tunnel for {site_name}."))
    } else {
        Ok(format!("No active tunnel for {site_name}."))
    }
}

pub fn stop_all_tunnels(tunnels: &Mutex<HashMap<String, RunningTunnel>>) {
    let mut map = tunnels.lock().unwrap();
    for (_, mut rt) in map.drain() {
        let _ = rt.child.kill();
        let _ = rt.child.wait();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_cloudflare_quick_tunnel_url() {
        let sample = "2026-12-20T01:02:03Z INF |  https://gentle-river-4821.trycloudflare.com  |";
        assert_eq!(
            extract_trycloudflare_url(sample).as_deref(),
            Some("https://gentle-river-4821.trycloudflare.com")
        );
        assert_eq!(extract_trycloudflare_url("INF Requesting new quick Tunnel"), None);
    }
}
