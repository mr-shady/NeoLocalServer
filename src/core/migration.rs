use crate::config::{build_laragon_linked_profile, Profile};
use crate::discovery::{discover_all, discover_all_with_pma, RuntimeEntry};
use crate::util::{dir_stats, silent_cmd};
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::Write;
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Stdio};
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

fn default_db_transfer_mode() -> String {
    "sql_dump".into()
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
    #[serde(default = "default_db_transfer_mode")]
    pub db_transfer_mode: String, // "sql_dump" | "raw_copy"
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
    #[serde(default)]
    pub databases_migrated: usize,
    #[serde(default)]
    pub databases_failed: Vec<String>,
    #[serde(default)]
    pub dump_dir: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DbTransferReport {
    pub src_folder: String,
    pub dst_folder: String,
    pub src_datadir: String,
    pub dst_datadir: String,
    pub backup_dir: String,
    pub imported_count: usize,
    pub total_count: usize,
    pub failed: Vec<String>,
}

/// Safely transfers all user databases from one installed MariaDB/MySQL runtime to another
/// using a read-only SQL dump into `<root>/backup/db-transfer/<timestamp>/` and a clean isolated
/// target data folder (`data/<engine>-<major>.<minor>`). Source data stays 100% untouched.
pub fn transfer_databases_between_runtimes<F>(
    profile: &Profile,
    src_folder: &str,
    dst_folder: &str,
    mut on_progress: F,
) -> Result<DbTransferReport, String>
where
    F: FnMut(MigrationProgress),
{
    if src_folder.eq_ignore_ascii_case(dst_folder) {
        return Err("Source and target database versions must be different.".into());
    }
    let root = PathBuf::from(&profile.root_dir);
    let disc = discover_all(&root, &profile.active_versions);
    let src_rt = disc
        .mysql
        .iter()
        .find(|r| r.folder_name.eq_ignore_ascii_case(src_folder))
        .ok_or_else(|| format!("Source runtime '{src_folder}' is not installed."))?;
    let dst_rt = disc
        .mysql
        .iter()
        .find(|r| r.folder_name.eq_ignore_ascii_case(dst_folder))
        .ok_or_else(|| format!("Target runtime '{dst_folder}' is not installed."))?;

    let src_dd = crate::services::resolve_mysql_data_dir(profile, src_rt);
    let dst_dd = crate::services::versioned_mysql_data_dir(profile, dst_rt);
    if src_dd == dst_dd {
        return Err(format!(
            "Both versions share the same data folder ({}). Switch directly using 'Set Active' — no transfer needed.",
            dst_dd.display()
        ));
    }

    let src_tools = mysql_tools_from_bin_dir(&Path::new(&src_rt.path).join("bin"))
        .ok_or_else(|| format!("Source executables missing inside '{}'.", src_rt.path))?;
    let dst_tools = mysql_tools_from_bin_dir(&Path::new(&dst_rt.path).join("bin"))
        .ok_or_else(|| format!("Target executables missing inside '{}'.", dst_rt.path))?;

    let port = profile.services.get("mysql").map(|c| c.port).unwrap_or(3306);

    on_progress(MigrationProgress {
        step: "dumping".into(),
        percent: 5,
        message: format!("Connecting to source {src_folder}…"),
        files_copied: 0,
        bytes_copied: 0,
        current_item: src_dd.to_string_lossy().into_owned(),
    });

    // 1. Read-only SQL dump from source (use live port if source is already running on it, else temp reader).
    let live_src_ok = profile
        .active_versions
        .mysql
        .as_deref()
        .map(|s| s.eq_ignore_ascii_case(src_folder))
        .unwrap_or(false)
        && silent_cmd(&src_tools.client)
            .args([
                "-u",
                "root",
                "-h",
                "127.0.0.1",
                "-P",
                &port.to_string(),
                "-e",
                "SELECT 1;",
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false);

    let mut temp_guard: Option<TempDbGuard> = None;
    let src_port = if live_src_ok {
        port
    } else {
        if !src_dd.join("mysql").is_dir() {
            return Err(format!(
                "Source data folder '{}' has no initialized databases yet.",
                src_dd.display()
            ));
        }
        on_progress(MigrationProgress {
            step: "dumping".into(),
            percent: 10,
            message: format!("Starting temporary read-only reader for {src_folder}…"),
            files_copied: 0,
            bytes_copied: 0,
            current_item: src_dd.to_string_lossy().into_owned(),
        });
        let g = spawn_temp_source_db(&src_tools, &src_dd)?;
        let p = g.port;
        temp_guard = Some(g);
        p
    };

    let list_out = silent_cmd(&src_tools.client)
        .args([
            "-u",
            "root",
            "-h",
            "127.0.0.1",
            "-P",
            &src_port.to_string(),
            "--batch",
            "--skip-column-names",
            "-e",
            "SHOW DATABASES;",
        ])
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("Failed listing source databases: {e}"))?;
    if !list_out.status.success() {
        return Err(format!(
            "Could not list databases from {src_folder}: {}",
            String::from_utf8_lossy(&list_out.stderr).trim()
        ));
    }
    let db_names: Vec<String> = String::from_utf8_lossy(&list_out.stdout)
        .lines()
        .map(|l| l.trim().to_string())
        .filter(|l| is_user_database_name(l))
        .collect();

    let stamp = chrono::Local::now().format("%Y%m%d_%H%M%S").to_string();
    let backup_dir = root.join("backup").join("db-transfer").join(&stamp);
    fs::create_dir_all(&backup_dir)
        .map_err(|e| format!("Failed creating backup folder: {e}"))?;

    let mut dumps: Vec<(String, PathBuf)> = Vec::new();
    let mut failed: Vec<String> = Vec::new();
    let dump_total = db_names.len().max(1);
    for (idx, db) in db_names.iter().enumerate() {
        let pct = 12 + (((idx + 1) * 38) / dump_total) as u8;
        on_progress(MigrationProgress {
            step: "dumping".into(),
            percent: pct.min(50),
            message: format!("Dumping DB {}/{}: {db}…", idx + 1, db_names.len()),
            files_copied: idx,
            bytes_copied: 0,
            current_item: format!("{db}.sql"),
        });
        let sql_path = backup_dir.join(format!("{db}.sql"));
        let Ok(file) = File::create(&sql_path) else {
            failed.push(format!("{db} (cannot create dump file)"));
            continue;
        };
        let args = build_mysqldump_args(src_port, db, "");
        match silent_cmd(&src_tools.dumper)
            .args(&args)
            .stdin(Stdio::null())
            .stdout(Stdio::from(file))
            .stderr(Stdio::piped())
            .output()
        {
            Ok(out) if out.status.success() => dumps.push((db.clone(), sql_path)),
            Ok(out) => {
                let _ = fs::remove_file(&sql_path);
                let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
                let short = err.lines().next().unwrap_or("dump error").to_string();
                failed.push(format!("{db} (dump: {short})"));
            }
            Err(e) => {
                let _ = fs::remove_file(&sql_path);
                failed.push(format!("{db} (dump: {e})"));
            }
        }
    }
    // Explicitly release temporary source reader before booting target on the live port.
    drop(temp_guard);

    // 2. Gracefully stop active DB and prepare a clean isolated target data dir.
    on_progress(MigrationProgress {
        step: "preparing".into(),
        percent: 53,
        message: format!("Initializing clean isolated data folder for {dst_folder}…"),
        files_copied: 0,
        bytes_copied: 0,
        current_item: dst_dd.to_string_lossy().into_owned(),
    });
    stop_all_mysql_processes_gracefully(port, Some(&dst_tools));

    if dst_dd.exists() {
        let archived = dst_dd.with_file_name(format!(
            "{}.pre-transfer-{stamp}",
            dst_dd.file_name().and_then(|s| s.to_str()).unwrap_or("data")
        ));
        let _ = fs::rename(&dst_dd, &archived);
    }
    init_fresh_datadir(dst_rt, &dst_dd)?;

    let ini = crate::services::generate_mysql_config(profile, dst_rt, &dst_dd)?;
    let child = silent_cmd(&dst_tools.daemon)
        .arg(format!("--defaults-file={}", ini.display()))
        .current_dir(&dst_tools.bin_dir)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("Failed starting target DB server {dst_folder}: {e}"))?;
    let dst_guard = TempDbGuard {
        child,
        admin: dst_tools.admin.clone(),
        port,
    };
    if !wait_for_mysql_ready(&dst_tools.client, port, Duration::from_secs(20)) {
        return Err(format!("Target DB server {dst_folder} did not become ready on port {port}."));
    }

    // 3. Stream-import every .sql dump into the clean target instance.
    let mut imported_count = 0usize;
    let imp_total = dumps.len().max(1);
    for (idx, (db, sql_path)) in dumps.iter().enumerate() {
        let pct = 56 + (((idx + 1) * 39) / imp_total) as u8;
        on_progress(MigrationProgress {
            step: "importing".into(),
            percent: pct.min(95),
            message: format!("Importing DB {}/{}: {db}…", idx + 1, dumps.len()),
            files_copied: idx,
            bytes_copied: 0,
            current_item: format!("{db}.sql"),
        });
        let mut child = match silent_cmd(&dst_tools.client)
            .args([
                "-u",
                "root",
                "-h",
                "127.0.0.1",
                "-P",
                &port.to_string(),
                "--default-character-set=utf8mb4",
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
        {
            Ok(c) => c,
            Err(e) => {
                failed.push(format!("{db} (spawn client: {e})"));
                continue;
            }
        };
        let write_ok = if let Some(mut stdin) = child.stdin.take() {
            let _ = stdin.write_all(b"SET FOREIGN_KEY_CHECKS=0; SET UNIQUE_CHECKS=0; SET SQL_MODE='';\n");
            let r = File::open(sql_path).and_then(|mut f| std::io::copy(&mut f, &mut stdin));
            let _ = stdin.flush();
            drop(stdin);
            r
        } else {
            Err(std::io::Error::other("missing stdin"))
        };
        if let Err(e) = write_ok {
            let _ = child.kill();
            let _ = child.wait();
            failed.push(format!("{db} ({e})"));
            continue;
        }
        match child.wait_with_output() {
            Ok(out) if out.status.success() => imported_count += 1,
            Ok(out) => {
                let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
                let short = err.lines().next().unwrap_or("import error").to_string();
                failed.push(format!("{db} ({short})"));
            }
            Err(e) => failed.push(format!("{db} ({e})")),
        }
    }

    drop(dst_guard);

    on_progress(MigrationProgress {
        step: "done".into(),
        percent: 100,
        message: format!("Transferred {imported_count}/{} databases to {dst_folder}.", db_names.len()),
        files_copied: imported_count,
        bytes_copied: 0,
        current_item: dst_dd.to_string_lossy().into_owned(),
    });

    Ok(DbTransferReport {
        src_folder: src_folder.to_string(),
        dst_folder: dst_folder.to_string(),
        src_datadir: src_dd.to_string_lossy().into_owned(),
        dst_datadir: dst_dd.to_string_lossy().into_owned(),
        backup_dir: backup_dir.to_string_lossy().into_owned(),
        imported_count,
        total_count: db_names.len(),
        failed,
    })
}

/// Returns true for user schemas (excludes MariaDB/MySQL internal schemas).
pub fn is_user_database_name(name: &str) -> bool {
    let t = name.trim();
    if t.is_empty() || t.starts_with('#') || t.starts_with('.') {
        return false;
    }
    !matches!(
        t.to_ascii_lowercase().as_str(),
        "information_schema" | "mysql" | "performance_schema" | "sys"
    )
}

/// Pure argument builder for `mariadb-dump` / `mysqldump` (safe live InnoDB dump, full UTF-8 + routines).
pub fn build_mysqldump_args(port: u16, db_name: &str, password: &str) -> Vec<String> {
    let mut args = vec![
        "-u".to_string(),
        "root".into(),
        "-h".into(),
        "127.0.0.1".into(),
        "-P".into(),
        port.to_string(),
        "--single-transaction".into(),
        "--quick".into(),
        "--routines".into(),
        "--triggers".into(),
        "--events".into(),
        "--hex-blob".into(),
        "--default-character-set=utf8mb4".into(),
        "--add-drop-database".into(),
        "--databases".into(),
        db_name.to_string(),
    ];
    if !password.is_empty() {
        args.push(format!("-p{password}"));
    }
    args
}

struct MysqlToolBinaries {
    bin_dir: PathBuf,
    client: PathBuf,
    dumper: PathBuf,
    admin: PathBuf,
    daemon: PathBuf,
}

fn mysql_tools_from_bin_dir(bin_dir: &Path) -> Option<MysqlToolBinaries> {
    let pick = |a: &str, b: &str| {
        if bin_dir.join(a).is_file() {
            Some(bin_dir.join(a))
        } else if bin_dir.join(b).is_file() {
            Some(bin_dir.join(b))
        } else {
            None
        }
    };
    Some(MysqlToolBinaries {
        bin_dir: bin_dir.to_path_buf(),
        client: pick("mariadb.exe", "mysql.exe")?,
        dumper: pick("mariadb-dump.exe", "mysqldump.exe")?,
        admin: pick("mariadb-admin.exe", "mysqladmin.exe")?,
        daemon: pick("mariadbd.exe", "mysqld.exe")?,
    })
}

fn find_mysql_tool_dir(root: &Path, kind: &str) -> Option<MysqlToolBinaries> {
    if kind == "xampp" {
        return mysql_tools_from_bin_dir(&root.join("mysql/bin"));
    }
    let disc = discover_all(root, &crate::config::ActiveVersions::default());
    let mut candidates = disc.mysql;
    candidates.sort_by(|a, b| {
        let a_m = a.engine.as_deref() == Some("mariadb");
        let b_m = b.engine.as_deref() == Some("mariadb");
        b_m.cmp(&a_m).then_with(|| b.version.cmp(&a.version))
    });
    for rt in candidates {
        let bin = Path::new(&rt.path).join("bin");
        if let Some(tools) = mysql_tools_from_bin_dir(&bin) {
            return Some(tools);
        }
    }
    None
}

fn find_source_datadir(src: &Path, kind: &str) -> Option<PathBuf> {
    if kind == "xampp" {
        let d = src.join("mysql/data");
        return d.join("mysql").is_dir().then_some(d);
    }
    let data_root = src.join("data");
    let rd = fs::read_dir(&data_root).ok()?;
    let mut best: Option<(bool, u64, PathBuf)> = None;
    for e in rd.flatten() {
        let p = e.path();
        if !p.is_dir() || !p.join("mysql").is_dir() {
            continue;
        }
        let n = p
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        if !n.starts_with("mariadb") && !n.starts_with("mysql") {
            continue;
        }
        let is_maria = n.starts_with("mariadb");
        let sz = dir_stats(&p, 5_000).1;
        if best
            .as_ref()
            .map(|(bm, bsz, _)| (is_maria, sz) > (*bm, *bsz))
            .unwrap_or(true)
        {
            best = Some((is_maria, sz, p));
        }
    }
    best.map(|(_, _, p)| p)
}

fn detect_running_source_db_port(src: &Path) -> Option<u16> {
    let src_norm = src
        .to_string_lossy()
        .replace('/', "\\")
        .trim_end_matches('\\')
        .to_ascii_lowercase();
    for (port, pid) in crate::monitor::get_listening_pids_for_ports(&[3306]) {
        if let Some(exe) = crate::monitor::resolve_process_exe_path(pid) {
            let exe_norm = exe.replace('/', "\\").to_ascii_lowercase();
            let file_name = Path::new(&exe_norm)
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("");
            if exe_norm.starts_with(&src_norm)
                && (file_name.contains("mysqld") || file_name.contains("mariadbd"))
            {
                return Some(port);
            }
        }
    }
    None
}

fn wait_for_tcp_port(port: u16, timeout: Duration) -> bool {
    let start = Instant::now();
    while start.elapsed() < timeout {
        if TcpStream::connect_timeout(
            &format!("127.0.0.1:{port}").parse().unwrap(),
            Duration::from_millis(250),
        )
        .is_ok()
        {
            return true;
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    false
}

fn wait_for_mysql_ready(client: &Path, port: u16, timeout: Duration) -> bool {
    let start = Instant::now();
    while start.elapsed() < timeout {
        if wait_for_tcp_port(port, Duration::from_millis(300)) {
            let ok = silent_cmd(client)
                .args(["-u", "root", "-h", "127.0.0.1", "-P", &port.to_string(), "-e", "SELECT 1;"])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .map(|s| s.success())
                .unwrap_or(false);
            if ok {
                return true;
            }
        }
        std::thread::sleep(Duration::from_millis(300));
    }
    false
}

fn stop_all_mysql_processes_gracefully(port: u16, tools: Option<&MysqlToolBinaries>) {
    if let Some(t) = tools {
        let _ = silent_cmd(&t.admin)
            .args(["-u", "root", "-h", "127.0.0.1", "-P", &port.to_string(), "shutdown"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .output();
    }
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(4) {
        if crate::monitor::get_listening_pids_for_ports(&[port]).is_empty() {
            return;
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    for (_, pid) in crate::monitor::get_listening_pids_for_ports(&[port]) {
        let name = crate::monitor::resolve_process_exe_path(pid)
            .map(|p| p.to_ascii_lowercase())
            .unwrap_or_default();
        if name.contains("mysqld") || name.contains("mariadbd") {
            let _ = crate::monitor::kill_pid_safely(pid);
        }
    }
    let kill_start = Instant::now();
    while kill_start.elapsed() < Duration::from_secs(3) {
        if crate::monitor::get_listening_pids_for_ports(&[port]).is_empty() {
            return;
        }
        std::thread::sleep(Duration::from_millis(200));
    }
}

struct TempDbGuard {
    child: Child,
    admin: PathBuf,
    port: u16,
}

impl Drop for TempDbGuard {
    fn drop(&mut self) {
        let _ = silent_cmd(&self.admin)
            .args(["-u", "root", "-h", "127.0.0.1", "-P", &self.port.to_string(), "shutdown"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .output();
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(4) {
            if matches!(self.child.try_wait(), Ok(Some(_))) {
                return;
            }
            std::thread::sleep(Duration::from_millis(200));
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn spawn_temp_source_db(tools: &MysqlToolBinaries, datadir: &Path) -> Result<TempDbGuard, String> {
    let listener = TcpListener::bind("127.0.0.1:0")
        .map_err(|e| format!("Failed to allocate ephemeral port: {e}"))?;
    let port = listener
        .local_addr()
        .map_err(|e| format!("Failed to read ephemeral port: {e}"))?
        .port();
    drop(listener);

    let child = silent_cmd(&tools.daemon)
        .args([
            &format!("--datadir={}", crate::util::to_unix_slashes(datadir)),
            &format!("--port={port}"),
            "--bind-address=127.0.0.1",
            "--skip-grant-tables",
            "--console",
        ])
        .current_dir(&tools.bin_dir)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("Failed to launch temporary source DB reader: {e}"))?;

    let guard = TempDbGuard {
        child,
        admin: tools.admin.clone(),
        port,
    };
    if !wait_for_mysql_ready(&tools.client, port, Duration::from_secs(18)) {
        return Err("Timed out starting temporary read-only source DB for SQL dump.".into());
    }
    Ok(guard)
}

fn is_datadir_corrupt(data_dir: &Path) -> bool {
    if !data_dir.join("mysql").is_dir() {
        return false;
    }
    if !data_dir.join("ibdata1").is_file() {
        return true;
    }
    let bin_idx = data_dir.join("mysql-bin.index");
    if bin_idx.is_file() {
        if let Ok(meta) = fs::metadata(&bin_idx) {
            if meta.len() == 0 {
                return true;
            }
        }
    }
    false
}

fn init_fresh_datadir(rt: &RuntimeEntry, data_dir: &Path) -> Result<(), String> {
    fs::create_dir_all(data_dir)
        .map_err(|e| format!("Failed to create clean DB data dir: {e}"))?;
    let is_maria = rt.engine.as_deref() == Some("mariadb");
    let unix_dd = crate::util::to_unix_slashes(data_dir);
    let out = if is_maria {
        let install_db = Path::new(&rt.path).join("bin/mariadb-install-db.exe");
        if !install_db.is_file() {
            return Err("mariadb-install-db.exe not found in destination MariaDB bin/.".into());
        }
        silent_cmd(&install_db)
            .arg(format!("--datadir={unix_dd}"))
            .stdin(Stdio::null())
            .output()
            .map_err(|e| format!("Failed running mariadb-install-db.exe: {e}"))?
    } else {
        silent_cmd(&rt.executable)
            .args(["--initialize-insecure", &format!("--datadir={unix_dd}")])
            .stdin(Stdio::null())
            .output()
            .map_err(|e| format!("Failed running mysqld --initialize-insecure: {e}"))?
    };
    if !out.status.success() {
        return Err(format!(
            "Database initialization failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(())
}

fn dump_all_source_databases<F>(
    src: &Path,
    kind: &str,
    dest: &Path,
    on_progress: &mut F,
) -> Result<(PathBuf, Vec<(String, PathBuf)>, Vec<String>), String>
where
    F: FnMut(MigrationProgress),
{
    let tools = find_mysql_tool_dir(src, kind)
        .ok_or("No MariaDB/MySQL dump binary found in source installation.")?;
    let _temp_guard: Option<TempDbGuard>;
    let src_port = if let Some(p) = detect_running_source_db_port(src) {
        p
    } else {
        let dd = find_source_datadir(src, kind)
            .ok_or("No source MariaDB/MySQL data directory found to dump.")?;
        on_progress(MigrationProgress {
            step: "databases".into(),
            percent: 56,
            message: "Opening temporary source DB reader for clean SQL dump…".into(),
            files_copied: 0,
            bytes_copied: 0,
            current_item: dd.to_string_lossy().into_owned(),
        });
        let g = spawn_temp_source_db(&tools, &dd)?;
        let p = g.port;
        _temp_guard = Some(g);
        p
    };

    let list_out = silent_cmd(&tools.client)
        .args([
            "-u",
            "root",
            "-h",
            "127.0.0.1",
            "-P",
            &src_port.to_string(),
            "--batch",
            "--skip-column-names",
            "-e",
            "SHOW DATABASES;",
        ])
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("Failed querying source databases: {e}"))?;
    if !list_out.status.success() {
        return Err(format!(
            "Could not list source databases (is root password set?): {}",
            String::from_utf8_lossy(&list_out.stderr).trim()
        ));
    }
    let db_names: Vec<String> = String::from_utf8_lossy(&list_out.stdout)
        .lines()
        .map(|l| l.trim().to_string())
        .filter(|l| is_user_database_name(l))
        .collect();

    let stamp = chrono::Local::now().format("%Y%m%d_%H%M%S").to_string();
    let dump_dir = dest.join("backup").join("migration").join(stamp);
    fs::create_dir_all(&dump_dir)
        .map_err(|e| format!("Failed to create SQL dump backup folder: {e}"))?;

    let total = db_names.len().max(1);
    let mut dumps = Vec::new();
    let mut failed = Vec::new();

    for (idx, db) in db_names.iter().enumerate() {
        let pct = 58 + (((idx + 1) * 18) / total) as u8;
        on_progress(MigrationProgress {
            step: "databases".into(),
            percent: pct.min(76),
            message: format!("Dumping DB {}/{}: {db}…", idx + 1, db_names.len()),
            files_copied: idx,
            bytes_copied: 0,
            current_item: format!("{db}.sql"),
        });

        let sql_path = dump_dir.join(format!("{db}.sql"));
        let Ok(file) = File::create(&sql_path) else {
            failed.push(format!("{db} (cannot create dump file)"));
            continue;
        };
        let args = build_mysqldump_args(src_port, db, "");
        let status = silent_cmd(&tools.dumper)
            .args(&args)
            .stdin(Stdio::null())
            .stdout(Stdio::from(file))
            .stderr(Stdio::piped())
            .output();
        match status {
            Ok(out) if out.status.success() => {
                dumps.push((db.clone(), sql_path));
            }
            Ok(out) => {
                let _ = fs::remove_file(&sql_path);
                let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
                let short = if err.is_empty() {
                    "dump exited non-zero".into()
                } else {
                    err.lines().next().unwrap_or("dump error").to_string()
                };
                failed.push(format!("{db} ({short})"));
            }
            Err(e) => {
                let _ = fs::remove_file(&sql_path);
                failed.push(format!("{db} ({e})"));
            }
        }
    }

    Ok((dump_dir, dumps, failed))
}

fn import_sql_dumps_into_dest<F>(
    dest_profile: &Profile,
    dumps: &[(String, PathBuf)],
    on_progress: &mut F,
) -> Result<(usize, Vec<String>), String>
where
    F: FnMut(MigrationProgress),
{
    let disc = discover_all(Path::new(&dest_profile.root_dir), &dest_profile.active_versions);
    let rt = crate::services::find_active_runtime(&disc.mysql, &dest_profile.active_versions.mysql)
        .ok_or("No destination MariaDB/MySQL binary found in destination bin/mysql.")?;
    let tools = mysql_tools_from_bin_dir(&Path::new(&rt.path).join("bin"))
        .ok_or("Destination MariaDB/MySQL client/server executables missing.")?;
    let port = dest_profile
        .services
        .get("mysql")
        .map(|c| c.port)
        .unwrap_or(3306);
    let dest_dd = crate::services::resolve_mysql_data_dir(dest_profile, rt);

    on_progress(MigrationProgress {
        step: "importing_db".into(),
        percent: 77,
        message: "Preparing clean destination MariaDB/MySQL instance…".into(),
        files_copied: 0,
        bytes_copied: 0,
        current_item: dest_dd.to_string_lossy().into_owned(),
    });

    // Ensure destination DB owns port (gracefully stops source/Laragon DB if holding it)
    stop_all_mysql_processes_gracefully(port, Some(&tools));

    let stamp = chrono::Local::now().format("%Y%m%d_%H%M%S").to_string();
    if is_datadir_corrupt(&dest_dd) {
        let backup = dest_dd.with_file_name(format!(
            "{}.pre-sql-{stamp}",
            dest_dd
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("data")
        ));
        let _ = fs::rename(&dest_dd, &backup);
    }
    if !dest_dd.join("mysql").is_dir() {
        init_fresh_datadir(rt, &dest_dd)?;
    }

    let start_dest = |dd: &Path| -> Result<TempDbGuard, String> {
        let ini = crate::services::generate_mysql_config(dest_profile, rt, dd)?;
        let child = silent_cmd(&tools.daemon)
            .arg(format!("--defaults-file={}", ini.display()))
            .current_dir(&tools.bin_dir)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("Failed starting destination DB server: {e}"))?;
        let guard = TempDbGuard {
            child,
            admin: tools.admin.clone(),
            port,
        };
        if !wait_for_mysql_ready(&tools.client, port, Duration::from_secs(18)) {
            return Err("Destination DB server did not become ready on port.".into());
        }
        Ok(guard)
    };

    let _dest_guard = match start_dest(&dest_dd) {
        Ok(g) => g,
        Err(_) => {
            // Archive broken existing datadir and initialize a clean one once.
            let backup = dest_dd.with_file_name(format!(
                "{}.broken-{stamp}",
                dest_dd
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or("data")
            ));
            let _ = fs::rename(&dest_dd, &backup);
            init_fresh_datadir(rt, &dest_dd)?;
            start_dest(&dest_dd)?
        }
    };

    let total = dumps.len().max(1);
    let mut imported = 0usize;
    let mut failed = Vec::new();
    for (idx, (db, sql_path)) in dumps.iter().enumerate() {
        let pct = 78 + (((idx + 1) * 14) / total) as u8;
        on_progress(MigrationProgress {
            step: "importing_db".into(),
            percent: pct.min(92),
            message: format!("Importing DB {}/{}: {db}…", idx + 1, dumps.len()),
            files_copied: idx,
            bytes_copied: 0,
            current_item: format!("{db}.sql"),
        });

        let mut child = match silent_cmd(&tools.client)
            .args([
                "-u",
                "root",
                "-h",
                "127.0.0.1",
                "-P",
                &port.to_string(),
                "--default-character-set=utf8mb4",
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
        {
            Ok(c) => c,
            Err(e) => {
                failed.push(format!("{db} (spawn client: {e})"));
                continue;
            }
        };

        let write_ok = if let Some(mut stdin) = child.stdin.take() {
            let _ = stdin.write_all(b"SET FOREIGN_KEY_CHECKS=0; SET UNIQUE_CHECKS=0; SET SQL_MODE='';\n");
            let r = File::open(sql_path).and_then(|mut f| std::io::copy(&mut f, &mut stdin));
            let _ = stdin.flush();
            drop(stdin);
            r
        } else {
            Err(std::io::Error::other("missing stdin"))
        };

        if let Err(e) = write_ok {
            let _ = child.kill();
            let _ = child.wait();
            failed.push(format!("{db} ({e})"));
            continue;
        }

        match child.wait_with_output() {
            Ok(out) if out.status.success() => {
                imported += 1;
            }
            Ok(out) => {
                let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
                let short = err.lines().next().unwrap_or("import error").to_string();
                failed.push(format!("{db} ({short})"));
            }
            Err(e) => failed.push(format!("{db} ({e})")),
        }
    }

    // `_dest_guard` drops here and gracefully flushes & shuts down destination DB so start_all_services() manages it.
    Ok((imported, failed))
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

    let emit = |cb: &mut dyn FnMut(MigrationProgress),
                step: &str,
                pct: u8,
                msg: String,
                files: usize,
                bytes: u64,
                item: &str| {
        cb(MigrationProgress {
            step: step.into(),
            percent: pct,
            message: msg,
            files_copied: files,
            bytes_copied: bytes,
            current_item: item.into(),
        });
    };

    if req.include_runtimes {
        emit(&mut on_progress, "runtimes", 10, "Copying runtime binaries…".into(), total_files, total_bytes, "bin/");
        let base_f = total_files;
        let base_b = total_bytes;
        let (f, b, s) = match kind {
            "laragon" => copy_dir_skipping_locks(&src.join("bin"), &dest.join("bin"), |cf, cb, item| {
                let pct = (10 + (cf / 120).min(24)) as u8;
                emit(
                    &mut on_progress,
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
                    emit(&mut on_progress, "runtimes", 16, format!("Copying PHP… ({item})"), base_f + cf, base_b + cb, item);
                });
                let m = copy_dir_skipping_locks(&src.join("bin/mysql"), &dest.join("bin/mysql"), |cf, cb, item| {
                    emit(&mut on_progress, "runtimes", 24, format!("Copying MySQL… ({item})"), base_f + acc.0 + cf, base_b + acc.1 + cb, item);
                });
                let a = copy_dir_skipping_locks(&src.join("bin/apache"), &dest.join("bin/apache"), |cf, cb, item| {
                    emit(&mut on_progress, "runtimes", 30, format!("Copying Apache… ({item})"), base_f + acc.0 + m.0 + cf, base_b + acc.1 + m.1 + cb, item);
                });
                acc.0 += m.0 + a.0;
                acc.1 += m.1 + a.1;
                acc.2 += m.2 + a.2;
                acc
            }
            "xampp" => {
                let mut acc = copy_dir_skipping_locks(&src.join("php"), &dest.join("bin/php/php-xampp"), |cf, cb, item| {
                    emit(&mut on_progress, "runtimes", 16, format!("Copying PHP… ({item})"), base_f + cf, base_b + cb, item);
                });
                let m = copy_dir_skipping_locks(&src.join("mysql"), &dest.join("bin/mysql/mysql-xampp"), |cf, cb, item| {
                    emit(&mut on_progress, "runtimes", 24, format!("Copying MySQL… ({item})"), base_f + acc.0 + cf, base_b + acc.1 + cb, item);
                });
                let a = copy_dir_skipping_locks(&src.join("apache"), &dest.join("bin/apache/apache-xampp"), |cf, cb, item| {
                    emit(&mut on_progress, "runtimes", 30, format!("Copying Apache… ({item})"), base_f + acc.0 + m.0 + cf, base_b + acc.1 + m.1 + cb, item);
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
        emit(&mut on_progress, "sites", 36, "Copying project websites…".into(), total_files, total_bytes, "www/");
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
                &mut on_progress,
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

    let mut databases_migrated = 0usize;
    let mut databases_failed: Vec<String> = Vec::new();
    let mut dump_dir_str: Option<String> = None;
    let use_sql_dump = req.include_databases && req.db_transfer_mode != "raw_copy";

    let mut pending_sql_dumps: Vec<(String, PathBuf)> = Vec::new();
    if req.include_databases {
        if use_sql_dump {
            emit(&mut on_progress, "databases", 55, "Dumping source databases cleanly via mysqldump…".into(), total_files, total_bytes, "backup/migration/");
            match dump_all_source_databases(src, kind, &dest, &mut on_progress) {
                Ok((ddir, dumps, failed)) => {
                    dump_dir_str = Some(ddir.to_string_lossy().into_owned());
                    pending_sql_dumps = dumps;
                    databases_failed.extend(failed);
                }
                Err(e) => {
                    databases_failed.push(format!("Dump failed: {e}"));
                }
            }
        } else {
            // Raw copy mode: flush & stop running source DB first so active InnoDB files aren't skipped.
            let src_tools = find_mysql_tool_dir(src, kind);
            if is_db_process_running() {
                emit(&mut on_progress, "databases", 66, "Stopping source DB cleanly before raw data/ copy…".into(), total_files, total_bytes, "data/");
                stop_all_mysql_processes_gracefully(3306, src_tools.as_ref());
            }
            emit(&mut on_progress, "databases", 68, "Copying database data directories…".into(), total_files, total_bytes, "data/");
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
                    &mut on_progress,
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
            // Clean empty binlog index / stale recovery files if copied mid-transition.
            if let Ok(rd) = fs::read_dir(dest.join("data")) {
                for e in rd.flatten() {
                    let p = e.path();
                    if p.is_dir() {
                        let idx = p.join("mysql-bin.index");
                        if idx.is_file() && fs::metadata(&idx).map(|m| m.len() == 0).unwrap_or(false) {
                            let _ = fs::remove_file(&idx);
                        }
                    }
                }
            }
        }
    }

    // Only copy safe reusable modules/apps from Laragon etc/ — NEVER copy stale hardcoded sites-enabled/ or ssl/!
    if req.include_vhosts && kind == "laragon" {
        emit(&mut on_progress, "vhosts", 86, "Importing reusable modules & preparing clean configs…".into(), total_files, total_bytes, "etc/");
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
                            emit(&mut on_progress, "vhosts", 89, format!("Copying phpMyAdmin ({item})…"), total_files + cf, total_bytes + cb, item);
                        });
                        total_files += f;
                        total_bytes += b;
                        total_skipped += s;
                    }
                }
            }
        }
    }

    emit(&mut on_progress, "configuring", 93, "Configuring runtimes, SSL certs & clean Virtual Hosts…".into(), total_files, total_bytes, "vhosts");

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

    if use_sql_dump && !pending_sql_dumps.is_empty() {
        match import_sql_dumps_into_dest(&profile, &pending_sql_dumps, &mut on_progress) {
            Ok((ok_cnt, imp_failed)) => {
                databases_migrated = ok_cnt;
                databases_failed.extend(imp_failed);
            }
            Err(e) => {
                databases_failed.push(format!("Import failed: {e}"));
            }
        }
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

    let warning = if !databases_failed.is_empty() {
        Some(format!(
            "{} database issue(s): {}",
            databases_failed.len(),
            databases_failed.join(" • ")
        ))
    } else if !use_sql_dump && req.include_databases && total_skipped > 0 {
        Some(format!(
            "{total_skipped} lock/active file(s) were skipped. Switch to SQL Dump & Import for zero-lock database migration."
        ))
    } else {
        None
    };

    emit(&mut on_progress, "done", 100, "Migration completed successfully.".into(), total_files, total_bytes, "");
    Ok(MigrationSummary {
        mode: if use_sql_dump { "copy + sql_dump".into() } else { "copy".into() },
        profile,
        items_copied: total_files,
        bytes_copied: total_bytes,
        skipped: total_skipped,
        warning,
        databases_migrated,
        databases_failed,
        dump_dir: dump_dir_str,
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
            databases_migrated: 0,
            databases_failed: Vec::new(),
            dump_dir: None,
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
                db_transfer_mode: "raw_copy".into(),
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

    #[test]
    fn builds_safe_mysqldump_args() {
        let args = build_mysqldump_args(3306, "bagstudio", "");
        assert!(args.contains(&"--single-transaction".to_string()));
        assert!(args.contains(&"--routines".to_string()));
        assert!(args.contains(&"--triggers".to_string()));
        assert!(args.contains(&"--events".to_string()));
        assert!(args.contains(&"--hex-blob".to_string()));
        assert!(args.contains(&"--default-character-set=utf8mb4".to_string()));
        assert!(args.contains(&"--add-drop-database".to_string()));
        assert!(args.contains(&"--databases".to_string()));
        assert!(args.contains(&"bagstudio".to_string()));
        assert!(!args.iter().any(|a| a.starts_with("-p")));

        let with_pw = build_mysqldump_args(3307, "app", "secret");
        assert!(with_pw.contains(&"3307".to_string()));
        assert!(with_pw.contains(&"-psecret".to_string()));
    }

    #[test]
    fn filters_system_schemas() {
        assert!(is_user_database_name("bagstudio"));
        assert!(is_user_database_name("reza_nemati"));
        assert!(!is_user_database_name("mysql"));
        assert!(!is_user_database_name("information_schema"));
        assert!(!is_user_database_name("performance_schema"));
        assert!(!is_user_database_name("sys"));
        assert!(!is_user_database_name("#innodb_temp"));
        assert!(!is_user_database_name(""));
    }

    #[test]
    fn versioned_mysql_data_dir_isolates_major_minor_branches() {
        let mut p = Profile::default_standalone();
        p.root_dir = "C:/NLS".into();
        p.data_dir = "C:/NLS/data".into();
        let make_rt = |eng: &str, ver: &str, folder: &str| RuntimeEntry {
            category: "mysql".into(),
            version: ver.into(),
            is_active: false,
            folder_name: folder.into(),
            path: format!("C:/NLS/bin/mysql/{folder}"),
            executable: String::new(),
            thread_safe: None,
            engine: Some(eng.into()),
            has_ini: false,
            has_xdebug: false,
        };
        let d12 = crate::services::versioned_mysql_data_dir(
            &p,
            &make_rt("mariadb", "12.0.2", "mariadb-12.0.2-winx64"),
        );
        let d13 = crate::services::versioned_mysql_data_dir(
            &p,
            &make_rt("mariadb", "13.1.1", "mariadb-13.1.1-winx64"),
        );
        let dmy = crate::services::versioned_mysql_data_dir(
            &p,
            &make_rt("mysql", "8.4.4", "mysql-8.4.4-winx64"),
        );
        assert_eq!(d12.file_name().unwrap(), "mariadb-12.0");
        assert_eq!(d13.file_name().unwrap(), "mariadb-13.1");
        assert_eq!(dmy.file_name().unwrap(), "mysql-8.4");
        assert_ne!(d12, d13);
        assert_ne!(d13, dmy);
    }

    #[test]
    fn db_transfer_guards_same_version_and_missing_runtimes() {
        let base = std::env::temp_dir().join(format!("nls_xfer_guard_{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&base).unwrap();
        let mut p = Profile::default_standalone();
        p.root_dir = base.to_string_lossy().into_owned();
        p.data_dir = base.join("data").to_string_lossy().into_owned();
        let same = transfer_databases_between_runtimes(&p, "mariadb-12.0", "mariadb-12.0", |_| {});
        assert!(same.is_err());
        assert!(same.unwrap_err().contains("different"));

        let missing = transfer_databases_between_runtimes(&p, "mariadb-12.0", "mariadb-13.1", |_| {});
        assert!(missing.is_err());
        assert!(missing.unwrap_err().contains("not installed"));
        let _ = fs::remove_dir_all(&base);
    }
}
