use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use walkdir::WalkDir;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
pub const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Creates a Command that never flashes a console window on Windows.
pub fn silent_cmd<S: AsRef<std::ffi::OsStr>>(program: S) -> Command {
    let mut cmd = Command::new(program);
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd
}

/// Validates a single path segment name (site, runtime folder, DB name).
pub fn validate_safe_name(name: &str) -> Result<(), String> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err("Name cannot be empty".into());
    }
    if trimmed.contains("..")
        || trimmed.contains('/')
        || trimmed.contains('\\')
        || trimmed.contains(':')
        || trimmed.contains('\0')
        || trimmed.starts_with('.')
    {
        return Err(format!("Invalid name '{trimmed}': contains disallowed characters"));
    }
    if trimmed.len() > 100 {
        return Err("Name is too long (max 100 characters)".into());
    }
    Ok(())
}

/// Validates a domain/hostname for hosts file and virtual host configs.
pub fn validate_domain(domain: &str) -> Result<String, String> {
    let d = domain.trim().to_ascii_lowercase();
    if d.is_empty() || d.len() > 253 {
        return Err("Invalid domain length".into());
    }
    if !d
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_')
    {
        return Err(format!("Invalid characters in domain '{d}'"));
    }
    if d.starts_with('.') || d.ends_with('.') || d.contains("..") {
        return Err(format!("Malformed domain '{d}'"));
    }
    Ok(d)
}

/// Writes bytes to a sibling temp file then renames atomically so crashes never corrupt JSON/configs.
pub fn atomic_write(path: &Path, content: &[u8]) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create directory {}: {e}", parent.display()))?;
    }
    let tmp_name = format!(
        ".{}.{}.tmp",
        path.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("file"),
        uuid::Uuid::new_v4().simple()
    );
    let tmp_path = path.with_file_name(tmp_name);
    fs::write(&tmp_path, content)
        .map_err(|e| format!("Failed to write temp file {}: {e}", tmp_path.display()))?;
    // On Windows rename fails if target exists in some std versions; remove fallback isn't needed on newer Rust, but handle cleanly.
    if let Err(_e) = fs::rename(&tmp_path, path) {
        let _ = fs::remove_file(path);
        fs::rename(&tmp_path, path).map_err(|e2| {
            let _ = fs::remove_file(&tmp_path);
            format!("Failed to finalize {}: {e2}", path.display())
        })?;
    }
    Ok(())
}

/// Preferred default root directory on Windows: C:\NeoLocalServer
pub fn default_root_dir() -> PathBuf {
    #[cfg(windows)]
    {
        PathBuf::from(r"C:\NeoLocalServer")
    }
    #[cfg(not(windows))]
    {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("NeoLocalServer")
    }
}

/// App data directory for config/bugs/etc. Uses C:\NeoLocalServer\etc if creatable/writable,
/// falling back to %APPDATA%\NeoLocalServer only when C:\NeoLocalServer cannot be written.
pub fn neo_data_dir() -> PathBuf {
    let primary = default_root_dir().join("etc");
    if primary.is_dir() || fs::create_dir_all(&primary).is_ok() {
        return primary;
    }
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("NeoLocalServer")
}

/// Legacy %APPDATA%\NeoLocalServer path (used for one-time migration on load).
pub fn legacy_appdata_dir() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("NeoLocalServer")
}

/// Computes total file count and byte size of a directory, skipping lock/temp clutter.
pub fn dir_stats(root: &Path, max_files: usize) -> (usize, u64) {
    let mut count = 0usize;
    let mut bytes = 0u64;
    if !root.exists() {
        return (0, 0);
    }
    for entry in WalkDir::new(root).follow_links(false).into_iter().flatten() {
        if entry.file_type().is_file() {
            count += 1;
            if let Ok(meta) = entry.metadata() {
                bytes += meta.len();
            }
            if count >= max_files {
                break;
            }
        }
    }
    (count, bytes)
}

/// Normalizes Windows path separators to forward slashes for Apache/Nginx configs.
pub fn to_unix_slashes(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_traversal_names() {
        assert!(validate_safe_name("../etc").is_err());
        assert!(validate_safe_name("a\\b").is_err());
        assert!(validate_safe_name("C:foo").is_err());
        assert!(validate_safe_name(".hidden").is_err());
        assert!(validate_safe_name("my-app_01").is_ok());
    }

    #[test]
    fn validates_domains() {
        assert_eq!(validate_domain("MySite.TEST").unwrap(), "mysite.test");
        assert!(validate_domain("bad..test").is_err());
        assert!(validate_domain("bad domain.test").is_err());
    }
}
