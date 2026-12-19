use crate::util::{silent_cmd, validate_domain};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

pub const HOSTS_START: &str = "# NeoLocalServer START";
pub const HOSTS_END: &str = "# NeoLocalServer END";

pub fn default_hosts_path() -> PathBuf {
    PathBuf::from(r"C:\Windows\System32\drivers\etc\hosts")
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HostsInfo {
    pub path: String,
    pub managed_domains: Vec<String>,
    pub other_entries_count: usize,
    pub raw_content: String,
}

pub fn read_hosts_file(path: &Path) -> Result<HostsInfo, String> {
    let raw = fs::read_to_string(path)
        .map_err(|e| format!("Failed to read hosts file {}: {e}", path.display()))?;
    let mut managed = Vec::new();
    let mut other_count = 0usize;
    let mut in_block = false;

    for line in raw.lines() {
        let t = line.trim();
        if t == HOSTS_START {
            in_block = true;
            continue;
        }
        if t == HOSTS_END {
            in_block = false;
            continue;
        }
        if in_block {
            let parts: Vec<&str> = t.split_whitespace().collect();
            if parts.len() >= 2 && !parts[0].starts_with('#') {
                managed.push(parts[1].to_ascii_lowercase());
            }
        } else if !t.is_empty() && !t.starts_with('#') {
            other_count += 1;
        }
    }

    Ok(HostsInfo {
        path: path.to_string_lossy().into_owned(),
        managed_domains: managed,
        other_entries_count: other_count,
        raw_content: raw,
    })
}

/// Replaces only the `# NeoLocalServer START .. END` block while preserving all other lines untouched.
pub fn build_updated_hosts_content(existing: &str, domains: &[String]) -> Result<String, String> {
    let mut kept_lines: Vec<&str> = Vec::new();
    let mut in_block = false;
    for line in existing.lines() {
        let t = line.trim();
        if t == HOSTS_START {
            in_block = true;
            continue;
        }
        if t == HOSTS_END {
            in_block = false;
            continue;
        }
        if !in_block {
            kept_lines.push(line);
        }
    }
    while kept_lines.last().map(|l| l.trim().is_empty()).unwrap_or(false) {
        kept_lines.pop();
    }

    let mut clean_domains: BTreeSet<String> = BTreeSet::new();
    for d in domains {
        clean_domains.insert(validate_domain(d)?);
    }

    let mut out = kept_lines.join("\r\n");
    if !out.is_empty() {
        out.push_str("\r\n\r\n");
    }
    if !clean_domains.is_empty() {
        out.push_str(HOSTS_START);
        out.push_str("\r\n");
        for d in clean_domains {
            out.push_str(&format!("127.0.0.1\t{d}\r\n"));
        }
        out.push_str(HOSTS_END);
        out.push_str("\r\n");
    }
    Ok(out)
}

pub fn sync_hosts_at_path(path: &Path, domains: &[String]) -> Result<String, String> {
    let existing = fs::read_to_string(path).unwrap_or_default();
    let updated = build_updated_hosts_content(&existing, domains)?;

    match fs::write(path, updated.as_bytes()) {
        Ok(()) => Ok(format!("Synced {} domain(s) to hosts file.", domains.len())),
        Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => {
            #[cfg(windows)]
            {
                let tmp = std::env::temp_dir()
                    .join(format!("nls_hosts_{}.tmp", uuid::Uuid::new_v4().simple()));
                fs::write(&tmp, updated.as_bytes())
                    .map_err(|ew| format!("Failed to stage temp hosts file: {ew}"))?;
                let src = tmp.to_string_lossy().replace('\'', "''");
                let dst = path.to_string_lossy().replace('\'', "''");
                let ps_cmd = format!(
                    "Start-Process -FilePath 'cmd.exe' -ArgumentList '/c copy /Y \"{src}\" \"{dst}\"' -Verb RunAs -Wait -WindowStyle Hidden"
                );
                let res = silent_cmd("powershell")
                    .args(["-NoProfile", "-Command", &ps_cmd])
                    .output()
                    .map_err(|ep| format!("Failed to request elevation for hosts file: {ep}"))?;
                let _ = fs::remove_file(&tmp);
                if !res.status.success() {
                    return Err("Elevation was cancelled or denied while updating hosts file.".into());
                }
                let verify = fs::read_to_string(path).unwrap_or_default();
                if !verify.contains(HOSTS_START) && !domains.is_empty() {
                    return Err("Hosts file was not updated (UAC prompt may have been cancelled).".into());
                }
                Ok(format!("Synced {} domain(s) to hosts file (elevated).", domains.len()))
            }
            #[cfg(not(windows))]
            {
                Err(format!("Permission denied writing hosts file: {e}"))
            }
        }
        Err(e) => Err(format!("Failed to write hosts file: {e}")),
    }
}

/// Attempts to sync hosts ONLY if writable without UAC (used by silent background watcher).
pub fn try_sync_hosts_silent(path: &Path, domains: &[String]) -> bool {
    let Ok(existing) = fs::read_to_string(path) else {
        return false;
    };
    let Ok(updated) = build_updated_hosts_content(&existing, domains) else {
        return false;
    };
    if existing == updated {
        return true;
    }
    fs::write(path, updated.as_bytes()).is_ok()
}

/// Saves raw user-edited hosts content directly or via UAC elevation.
pub fn save_raw_hosts_content(path: &Path, content: &str) -> Result<String, String> {
    match fs::write(path, content.as_bytes()) {
        Ok(()) => Ok("Saved hosts file.".into()),
        Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => {
            #[cfg(windows)]
            {
                let tmp = std::env::temp_dir()
                    .join(format!("nls_hosts_raw_{}.tmp", uuid::Uuid::new_v4().simple()));
                fs::write(&tmp, content.as_bytes())
                    .map_err(|ew| format!("Failed to stage temp hosts file: {ew}"))?;
                let src = tmp.to_string_lossy().replace('\'', "''");
                let dst = path.to_string_lossy().replace('\'', "''");
                let ps_cmd = format!(
                    "Start-Process -FilePath 'cmd.exe' -ArgumentList '/c copy /Y \"{src}\" \"{dst}\"' -Verb RunAs -Wait -WindowStyle Hidden"
                );
                let res = silent_cmd("powershell")
                    .args(["-NoProfile", "-Command", &ps_cmd])
                    .output()
                    .map_err(|ep| format!("Failed to request elevation: {ep}"))?;
                let _ = fs::remove_file(&tmp);
                if !res.status.success() {
                    return Err("Elevation cancelled or denied.".into());
                }
                Ok("Saved hosts file (elevated).".into())
            }
            #[cfg(not(windows))]
            {
                Err(format!("Permission denied writing hosts file: {e}"))
            }
        }
        Err(e) => Err(format!("Failed to write hosts file: {e}")),
    }
}

/// Opens Windows hosts file in Notepad++ if found, otherwise Notepad (with UAC prompt option via Shell).
pub fn open_hosts_in_editor(root_dir: &Path) -> Result<String, String> {
    let hosts = default_hosts_path();
    let npp = root_dir.join("bin/notepad++/notepad++.exe");
    let editor = if npp.is_file() {
        npp
    } else {
        PathBuf::from("notepad.exe")
    };
    std::process::Command::new(editor)
        .arg(&hosts)
        .spawn()
        .map_err(|e| format!("Failed to launch editor: {e}"))?;
    Ok("Opened hosts file in editor.".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_existing_hosts_entries() {
        let dir = std::env::temp_dir().join(format!("nls_hosts_test_{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("hosts");
        fs::write(
            &path,
            "# header\r\n127.0.0.1 localhost\r\n# NeoLocalServer START\r\n127.0.0.1\told.test\r\n# NeoLocalServer END\r\n192.168.1.5 nas.local\r\n",
        )
        .unwrap();

        sync_hosts_at_path(&path, &["alpha.test".into(), "beta.test".into()]).unwrap();
        let info = read_hosts_file(&path).unwrap();
        assert!(info.raw_content.contains("127.0.0.1 localhost"));
        assert!(info.raw_content.contains("192.168.1.5 nas.local"));
        assert!(!info.raw_content.contains("old.test"));
        assert_eq!(info.managed_domains, vec!["alpha.test", "beta.test"]);

        let _ = fs::remove_dir_all(&dir);
    }
}
