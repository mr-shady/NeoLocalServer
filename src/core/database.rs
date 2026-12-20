use crate::config::Profile;
use crate::discovery::discover_all;
use crate::services::{find_active_runtime, resolve_mysql_data_dir};
use crate::util::{silent_cmd, validate_safe_name};
use chrono::Local;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Stdio;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupFile {
    pub file_name: String,
    pub path: String,
    pub db_name: String,
    pub size_bytes: u64,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseOverview {
    pub running: bool,
    pub engine: String,
    pub version: String,
    pub data_dir: String,
    pub live_databases: Vec<String>,
    pub offline_databases: Vec<String>,
    pub error: Option<String>,
}

fn scan_offline_db_dirs(data_dir: &Path) -> Vec<String> {
    let Ok(rd) = fs::read_dir(data_dir) else {
        return Vec::new();
    };
    let mut names: Vec<String> = rd
        .flatten()
        .filter_map(|e| {
            let p = e.path();
            if !p.is_dir() {
                return None;
            }
            let n = p.file_name()?.to_str()?.to_string();
            let low = n.to_ascii_lowercase();
            if n.starts_with('#')
                || n.starts_with('.')
                || matches!(low.as_str(), "mysql" | "performance_schema" | "sys" | "information_schema")
            {
                return None;
            }
            Some(n)
        })
        .collect();
    names.sort_by(|a, b| a.to_ascii_lowercase().cmp(&b.to_ascii_lowercase()));
    names
}

pub fn list_databases_full(profile: &Profile) -> DatabaseOverview {
    let disc = discover_all(Path::new(&profile.root_dir), &profile.active_versions);
    let Some(rt) = find_active_runtime(&disc.mysql, &profile.active_versions.mysql) else {
        return DatabaseOverview {
            running: false,
            engine: "mariadb".into(),
            version: "".into(),
            data_dir: profile.data_dir.clone(),
            live_databases: Vec::new(),
            offline_databases: Vec::new(),
            error: Some("No MariaDB / MySQL runtime installed in bin/mysql.".into()),
        };
    };
    let dd = resolve_mysql_data_dir(profile, rt);
    let offline = scan_offline_db_dirs(&dd);
    match list_databases(profile) {
        Ok(live) => DatabaseOverview {
            running: true,
            engine: rt.engine.clone().unwrap_or_else(|| "mariadb".into()),
            version: rt.version.clone(),
            data_dir: dd.to_string_lossy().into_owned(),
            live_databases: live,
            offline_databases: offline,
            error: None,
        },
        Err(e) => DatabaseOverview {
            running: false,
            engine: rt.engine.clone().unwrap_or_else(|| "mariadb".into()),
            version: rt.version.clone(),
            data_dir: dd.to_string_lossy().into_owned(),
            live_databases: Vec::new(),
            offline_databases: offline,
            error: Some(e),
        },
    }
}

fn push_auth_args(args: &mut Vec<String>, profile: &Profile) {
    if !profile.db_root_password.is_empty() {
        args.push(format!("-p{}", profile.db_root_password));
    }
}

fn mysql_cli_paths(profile: &Profile) -> Result<(PathBuf, PathBuf, u16), String> {
    let disc = discover_all(Path::new(&profile.root_dir), &profile.active_versions);
    let rt = find_active_runtime(&disc.mysql, &profile.active_versions.mysql)
        .ok_or("No MySQL / MariaDB installation found in bin/mysql.")?;
    let bin = PathBuf::from(&rt.path).join("bin");
    let client = if bin.join("mariadb.exe").is_file() {
        bin.join("mariadb.exe")
    } else {
        bin.join("mysql.exe")
    };
    let dumper = if bin.join("mariadb-dump.exe").is_file() {
        bin.join("mariadb-dump.exe")
    } else {
        bin.join("mysqldump.exe")
    };
    let port = profile.services.get("mysql").map(|c| c.port).unwrap_or(3306);
    Ok((client, dumper, port))
}

fn backup_dir(profile: &Profile) -> PathBuf {
    if profile.linked_from.is_some() {
        crate::util::neo_data_dir().join("backups").join("db")
    } else {
        PathBuf::from(&profile.root_dir).join("backup").join("db")
    }
}

pub fn list_databases(profile: &Profile) -> Result<Vec<String>, String> {
    let (client, _, port) = mysql_cli_paths(profile)?;
    let mut args = vec![
        "-u".to_string(),
        "root".into(),
        "-h".into(),
        "127.0.0.1".into(),
        "-P".into(),
        port.to_string(),
        "--batch".into(),
        "--skip-column-names".into(),
        "-e".into(),
        "SHOW DATABASES;".into(),
    ];
    push_auth_args(&mut args, profile);
    let out = silent_cmd(&client)
        .args(&args)
        .output()
        .map_err(|e| format!("Failed to connect to database: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "Could not query databases (is MySQL/MariaDB running?): {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    let dbs = String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty())
        .collect();
    Ok(dbs)
}

pub fn create_database(profile: &Profile, db_name: &str) -> Result<String, String> {
    validate_safe_name(db_name)?;
    let (client, _, port) = mysql_cli_paths(profile)?;
    let sql = format!(
        "CREATE DATABASE `{db_name}` CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;"
    );
    let mut args = vec![
        "-u".to_string(),
        "root".into(),
        "-h".into(),
        "127.0.0.1".into(),
        "-P".into(),
        port.to_string(),
        "-e".into(),
        sql,
    ];
    push_auth_args(&mut args, profile);
    let out = silent_cmd(&client)
        .args(&args)
        .output()
        .map_err(|e| format!("Failed to create database: {e}"))?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }
    Ok(format!("Created database '{db_name}'."))
}

fn truncate_utf8_safe(text: &mut String, max_bytes: usize, suffix: &str) {
    if text.len() > max_bytes {
        let mut end = max_bytes;
        while end > 0 && !text.is_char_boundary(end) {
            end -= 1;
        }
        text.truncate(end);
        text.push_str(suffix);
    }
}

/// Executes an SQL query against the active MariaDB/MySQL instance and returns tabular output.
/// Used by the built-in MCP server so AI agents can inspect schemas or run queries safely.
pub fn run_sql_query(
    profile: &Profile,
    db_name: Option<&str>,
    sql: &str,
) -> Result<String, String> {
    let sql_trimmed = sql.trim();
    if sql_trimmed.is_empty() {
        return Err("SQL statement cannot be empty.".into());
    }
    if let Some(db) = db_name {
        if !db.trim().is_empty() {
            validate_safe_name(db.trim())?;
        }
    }
    let (client, _, port) = mysql_cli_paths(profile)?;
    let mut args = vec![
        "-u".to_string(),
        "root".into(),
        "-h".into(),
        "127.0.0.1".into(),
        "-P".into(),
        port.to_string(),
        "--batch".into(),
    ];
    push_auth_args(&mut args, profile);
    if let Some(db) = db_name {
        let d = db.trim();
        if !d.is_empty() {
            args.push(d.to_string());
        }
    }
    args.push("-e".into());
    args.push(sql_trimmed.to_string());

    let out = silent_cmd(&client)
        .args(&args)
        .output()
        .map_err(|e| format!("Failed to execute SQL query: {e}"))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(if err.is_empty() {
            "SQL query failed (is MySQL/MariaDB running?)".into()
        } else {
            err
        });
    }
    let mut text = String::from_utf8_lossy(&out.stdout).into_owned();
    const MAX_BYTES: usize = 64 * 1024;
    truncate_utf8_safe(&mut text, MAX_BYTES, "\n... [output truncated at 64 KB]");
    if text.trim().is_empty() {
        Ok("Query executed successfully (0 rows returned).".into())
    } else {
        Ok(text)
    }
}

pub fn drop_database(profile: &Profile, db_name: &str) -> Result<String, String> {
    validate_safe_name(db_name)?;
    if matches!(
        db_name.to_ascii_lowercase().as_str(),
        "mysql" | "information_schema" | "performance_schema" | "sys"
    ) {
        return Err("Refusing to drop system database.".into());
    }
    let (client, _, port) = mysql_cli_paths(profile)?;
    let sql = format!("DROP DATABASE `{db_name}`;");
    let mut args = vec![
        "-u".to_string(),
        "root".into(),
        "-h".into(),
        "127.0.0.1".into(),
        "-P".into(),
        port.to_string(),
        "-e".into(),
        sql,
    ];
    push_auth_args(&mut args, profile);
    let out = silent_cmd(&client)
        .args(&args)
        .output()
        .map_err(|e| format!("Failed to drop database: {e}"))?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }
    Ok(format!("Dropped database '{db_name}'."))
}

pub fn backup_database(profile: &Profile, db_name: &str) -> Result<BackupFile, String> {
    validate_safe_name(db_name)?;
    let (_, dumper, port) = mysql_cli_paths(profile)?;
    let bdir = backup_dir(profile);
    fs::create_dir_all(&bdir)
        .map_err(|e| format!("Failed to create backup dir: {e}"))?;
    let stamp = Local::now().format("%Y%m%d_%H%M%S").to_string();
    let file_name = format!("{db_name}__{stamp}.sql");
    let path = bdir.join(&file_name);

    let mut args = vec![
        "-u".to_string(),
        "root".into(),
        "-h".into(),
        "127.0.0.1".into(),
        "-P".into(),
        port.to_string(),
        "--routines".into(),
        "--triggers".into(),
        "--single-transaction".into(),
        db_name.to_string(),
    ];
    push_auth_args(&mut args, profile);
    let out = silent_cmd(&dumper)
        .args(&args)
        .output()
        .map_err(|e| format!("Failed to run mysqldump: {e}"))?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }
    fs::write(&path, &out.stdout)
        .map_err(|e| format!("Failed to save snapshot: {e}"))?;
    Ok(BackupFile {
        file_name,
        path: path.to_string_lossy().into_owned(),
        db_name: db_name.to_string(),
        size_bytes: out.stdout.len() as u64,
        created_at: Local::now().to_rfc3339(),
    })
}

pub fn list_backups(profile: &Profile) -> Vec<BackupFile> {
    let bdir = backup_dir(profile);
    let Ok(rd) = fs::read_dir(&bdir) else {
        return Vec::new();
    };
    let mut items: Vec<BackupFile> = rd
        .flatten()
        .filter_map(|e| {
            let p = e.path();
            if p.extension().and_then(|x| x.to_str()) != Some("sql") {
                return None;
            }
            let file_name = p.file_name()?.to_str()?.to_string();
            let db_name = file_name
                .split("__")
                .next()
                .unwrap_or("unknown")
                .to_string();
            let meta = e.metadata().ok()?;
            let created_at = meta
                .modified()
                .ok()
                .map(|t| chrono::DateTime::<Local>::from(t).to_rfc3339())
                .unwrap_or_default();
            Some(BackupFile {
                file_name,
                path: p.to_string_lossy().into_owned(),
                db_name,
                size_bytes: meta.len(),
                created_at,
            })
        })
        .collect();
    items.sort_by(|a, b| b.created_at.cmp(&a.created_at));
    items
}

pub fn restore_database(profile: &Profile, db_name: &str, sql_path: &str) -> Result<String, String> {
    validate_safe_name(db_name)?;
    let (client, _, port) = mysql_cli_paths(profile)?;
    let file = fs::File::open(sql_path)
        .map_err(|e| format!("Failed to open snapshot file: {e}"))?;
    let mut args = vec![
        "-u".to_string(),
        "root".into(),
        "-h".into(),
        "127.0.0.1".into(),
        "-P".into(),
        port.to_string(),
        db_name.to_string(),
    ];
    push_auth_args(&mut args, profile);
    let out = silent_cmd(&client)
        .args(&args)
        .stdin(Stdio::from(file))
        .output()
        .map_err(|e| format!("Failed to restore database: {e}"))?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }
    Ok(format!("Restored '{db_name}' from snapshot."))
}

/// Opens a specific database directly in HeidiSQL (if found) or an interactive MariaDB/MySQL CLI terminal.
pub fn open_database_in_client(profile: &Profile, db_name: &str) -> Result<String, String> {
    if !db_name.is_empty() {
        validate_safe_name(db_name)?;
    }
    let port = profile.services.get("mysql").map(|c| c.port).unwrap_or(3306);

    let heidi_candidates = [
        PathBuf::from(&profile.root_dir).join("bin/heidisql/heidisql.exe"),
        PathBuf::from(r"C:\laragon\bin\heidisql\heidisql.exe"),
        PathBuf::from(r"C:\Program Files\HeidiSQL\heidisql.exe"),
        PathBuf::from(r"C:\Program Files (x86)\HeidiSQL\heidisql.exe"),
    ];
    for heidi in heidi_candidates {
        if heidi.is_file() {
            let mut args = vec![
                "-h".to_string(),
                "127.0.0.1".into(),
                "-u".into(),
                "root".into(),
                "-P".into(),
                port.to_string(),
            ];
            if !profile.db_root_password.is_empty() {
                args.push("-p".into());
                args.push(profile.db_root_password.clone());
            }
            if !db_name.is_empty() {
                args.push("-d".into());
                args.push(db_name.to_string());
            }
            std::process::Command::new(&heidi)
                .args(&args)
                .spawn()
                .map_err(|e| format!("Failed to launch HeidiSQL: {e}"))?;
            return Ok(format!("Opened '{}' in HeidiSQL.", db_name));
        }
    }

    // Fallback: launch interactive SQL CLI in a visible terminal window.
    let (client, _, _) = mysql_cli_paths(profile)?;
    #[cfg(windows)]
    {
        let mut cmd_str = format!(
            "\"{}\" -u root -h 127.0.0.1 -P {}",
            client.display(),
            port
        );
        if !profile.db_root_password.is_empty() {
            cmd_str.push_str(&format!(" -p\"{}\"", profile.db_root_password));
        }
        if !db_name.is_empty() {
            cmd_str.push_str(&format!(" {db_name}"));
        }
        std::process::Command::new("cmd")
            .args(["/C", "start", "cmd.exe", "/K", &cmd_str])
            .spawn()
            .map_err(|e| format!("Failed opening SQL CLI terminal: {e}"))?;
        Ok(format!("Opened '{}' in SQL CLI terminal.", db_name))
    }
    #[cfg(not(windows))]
    {
        let _ = client;
        Err("SQL client launcher is Windows-only.".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn truncates_multibyte_persian_utf8_without_panicking() {
        let mut s = "سلام".repeat(30); // 240 bytes, 2 bytes per char
        truncate_utf8_safe(&mut s, 15, "…");
        assert!(s.ends_with('…'));
        assert!(s.is_char_boundary(s.len()));
        assert!(s.len() <= 15 + "…".len());
    }
}
