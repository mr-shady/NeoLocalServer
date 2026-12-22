pub mod bugs;
pub mod config;
pub mod database;
pub mod debug;
pub mod discovery;
pub mod hosts;
pub mod mcp;
pub mod migration;
pub mod monitor;
pub mod runtime_installer;
pub mod services;
pub mod sites;
pub mod ssl;
pub mod tray;
pub mod tunnel;
pub mod updater;
pub mod util;

use config::{AppConfig, Profile};
use services::{BatchServiceResult, RunningService};
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use sysinfo::System;
use tunnel::RunningTunnel;

static TOKIO_RT: OnceLock<tokio::runtime::Runtime> = OnceLock::new();

pub fn runtime() -> &'static tokio::runtime::Runtime {
    TOKIO_RT.get_or_init(|| {
        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .expect("Failed to initialize Tokio runtime")
    })
}

pub struct CoreState {
    pub config: Mutex<AppConfig>,
    pub services: Mutex<HashMap<String, RunningService>>,
    pub tunnels: Mutex<HashMap<String, RunningTunnel>>,
    pub cancel_install: Arc<AtomicBool>,
    pub sys: Mutex<System>,
    pub auto_sync_notice: Mutex<Option<String>>,
}

impl CoreState {
    /// Instant startup initializer for the GUI (< 2ms): loads config & opens the window immediately
    /// without blocking Frame 1 on filesystem scans or subprocesses. Call `finish_background_init()`
    /// on a worker thread right after opening the window.
    pub fn init_fast() -> Arc<Self> {
        let cfg = AppConfig::load();
        config::ensure_default_workspace(cfg.active_profile());
        Arc::new(Self {
            config: Mutex::new(cfg),
            services: Mutex::new(HashMap::new()),
            tunnels: Mutex::new(HashMap::new()),
            cancel_install: Arc::new(AtomicBool::new(false)),
            sys: Mutex::new(System::new()),
            auto_sync_notice: Mutex::new(None),
        })
    }

    /// Runs the deferred workspace seeding, auto-selection, and standalone PHP/phpMyAdmin readiness
    /// checks off the main UI thread.
    pub fn finish_background_init(&self) {
        let profile = self.active_profile();
        seed_bundled_runtimes_if_empty(&profile);
        let disc = discovery::discover_all_with_pma(
            Path::new(&profile.root_dir),
            &profile.active_versions,
            &profile.active_phpmyadmin,
        );
        {
            let mut cfg = self.config.lock().unwrap();
            discovery::auto_select_defaults(cfg.active_profile_mut(), &disc);
            let _ = cfg.save();
        }
        let updated = self.active_profile();
        if updated.linked_from.is_none() {
            let root_path = std::path::PathBuf::from(&updated.root_dir);
            for php_rt in &disc.php {
                let php_dir = Path::new(&php_rt.path);
                if !php_dir.join("php.ini").is_file() {
                    let _ = runtime_installer::configure_php_ready(php_dir, &root_path);
                }
            }
            let db_port = updated
                .services
                .get("mysql")
                .map(|s| s.port)
                .unwrap_or(3306);
            for pma in &disc.phpmyadmin {
                let _ = runtime_installer::configure_phpmyadmin_ready(
                    Path::new(&pma.path),
                    db_port,
                    false,
                );
            }
        }
        self.sys.lock().unwrap().refresh_cpu_usage();
    }

    pub fn init() -> Arc<Self> {
        let state = Self::init_fast();
        state.finish_background_init();
        state
    }

    pub fn active_profile(&self) -> Profile {
        self.config.lock().unwrap().active_profile().clone()
    }

    pub fn get_config(&self) -> AppConfig {
        self.config.lock().unwrap().clone()
    }

    pub fn save_config(&self, config: AppConfig) -> Result<AppConfig, String> {
        let prev_startup = self.config.lock().unwrap().run_at_startup;
        if prev_startup != config.run_at_startup {
            let _ = config::set_run_at_startup(config.run_at_startup);
        }
        config.save()?;
        *self.config.lock().unwrap() = config.clone();
        Ok(config)
    }

    pub fn set_theme(&self, theme: &str) -> Result<AppConfig, String> {
        let mut cfg = self.config.lock().unwrap();
        cfg.theme = config::normalize_theme(theme);
        cfg.save()?;
        Ok(cfg.clone())
    }

    pub fn switch_profile(&self, profile_id: &str) -> Result<AppConfig, String> {
        let mut cfg = self.config.lock().unwrap();
        if !cfg.profiles.iter().any(|p| p.id == profile_id) {
            return Err(format!("Profile '{profile_id}' not found."));
        }
        cfg.active_profile_id = profile_id.to_string();
        let disc = discovery::discover_all_with_pma(
            Path::new(&cfg.active_profile().root_dir),
            &cfg.active_profile().active_versions,
            &cfg.active_profile().active_phpmyadmin,
        );
        discovery::auto_select_defaults(cfg.active_profile_mut(), &disc);
        cfg.save()?;
        Ok(cfg.clone())
    }

    pub fn create_standalone_profile(&self, name: &str, root_dir: &str) -> Result<AppConfig, String> {
        let mut cfg = self.config.lock().unwrap();
        let id = format!("env-{}", &uuid::Uuid::new_v4().simple().to_string()[..6]);
        let mut p = Profile::default_standalone();
        p.id = id.clone();
        p.name = name.trim().to_string();
        p.root_dir = root_dir.trim().to_string();
        p.document_root = Path::new(&p.root_dir).join("www").to_string_lossy().into_owned();
        p.data_dir = Path::new(&p.root_dir).join("data").to_string_lossy().into_owned();
        config::ensure_default_workspace(&p);
        let disc = discovery::discover_all(Path::new(&p.root_dir), &p.active_versions);
        discovery::auto_select_defaults(&mut p, &disc);
        cfg.active_profile_id = id;
        cfg.profiles.push(p);
        cfg.save()?;
        Ok(cfg.clone())
    }

    pub fn delete_profile(&self, profile_id: &str) -> Result<AppConfig, String> {
        let mut cfg = self.config.lock().unwrap();
        if cfg.profiles.len() <= 1 {
            return Err("Cannot delete the last remaining profile.".into());
        }
        cfg.profiles.retain(|p| p.id != profile_id);
        if !cfg.profiles.iter().any(|p| p.id == cfg.active_profile_id) {
            cfg.active_profile_id = cfg.profiles[0].id.clone();
        }
        cfg.save()?;
        Ok(cfg.clone())
    }

    /// Reuses an existing profile matching the same normalized root_dir + linked_from
    /// so repeated migrations never create duplicate profile entries.
    pub fn upsert_migrated_profile(&self, profile: Profile) -> Profile {
        let mut cfg = self.config.lock().unwrap();
        let active = upsert_migrated_profile_in_cfg(&mut cfg, profile);
        let _ = cfg.save();
        active
    }

    /// Gracefully stops any external Apache/Nginx/MariaDB/MySQL listening on the active
    /// profile's configured ports whose executable lives outside the active profile's root_dir.
    pub fn stop_external_web_and_db_for_profile_switch(&self) {
        let prof = self.active_profile();
        let root_norm = prof
            .root_dir
            .replace('/', "\\")
            .trim_end_matches('\\')
            .to_ascii_lowercase();
        let mut ports = Vec::new();
        for sid in ["apache", "nginx", "mysql"] {
            if let Some(sc) = prof.services.get(sid) {
                if sc.enabled {
                    ports.push(sc.port);
                    if sc.ssl_enabled {
                        if let Some(sp) = sc.ssl_port {
                            ports.push(sp);
                        }
                    }
                }
            }
        }
        if ports.is_empty() {
            return;
        }
        for (_, pid) in monitor::get_listening_pids_for_ports(&ports) {
            let Some(exe) = monitor::resolve_process_exe_path(pid) else {
                continue;
            };
            let exe_norm = exe.replace('/', "\\").to_ascii_lowercase();
            if exe_norm.starts_with(&root_norm) {
                continue;
            }
            let fname = Path::new(&exe_norm)
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("");
            if fname.contains("httpd")
                || fname.contains("nginx")
                || fname.contains("mysqld")
                || fname.contains("mariadbd")
            {
                let _ = monitor::kill_pid_safely(pid);
            }
        }
        let start = std::time::Instant::now();
        while start.elapsed() < std::time::Duration::from_secs(3) {
            if monitor::get_listening_pids_for_ports(&ports).is_empty() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(200));
        }
    }

    pub fn link_laragon_folder(&self, path: &str) -> Result<AppConfig, String> {
        let p = Path::new(path);
        if !p.is_dir() {
            return Err(format!("Directory does not exist: {path}"));
        }
        let mut cfg = self.config.lock().unwrap();
        let existing_id = cfg
            .profiles
            .iter()
            .find(|pr| pr.root_dir.eq_ignore_ascii_case(path))
            .map(|pr| pr.id.clone());

        if let Some(id) = existing_id {
            cfg.active_profile_id = id;
        } else {
            let id = "laragon-linked".to_string();
            let mut profile = config::build_laragon_linked_profile(p, &id, "Laragon (Linked)");
            let disc = discovery::discover_all(p, &profile.active_versions);
            discovery::auto_select_defaults(&mut profile, &disc);
            cfg.active_profile_id = profile.id.clone();
            cfg.profiles.push(profile);
        }
        cfg.save()?;
        Ok(cfg.clone())
    }

    pub fn set_active_version(&self, category: &str, folder_name: &str) -> Result<AppConfig, String> {
        let mut cfg = self.config.lock().unwrap();
        let av = &mut cfg.active_profile_mut().active_versions;
        let val = Some(folder_name.to_string());
        match category {
            "apache" => av.apache = val,
            "nginx" => av.nginx = val,
            "php" => av.php = val,
            "mysql" => av.mysql = val,
            "redis" => av.redis = val,
            "memcached" => av.memcached = val,
            "mailpit" => av.mailpit = val,
            "nodejs" => av.nodejs = val,
            "python" => av.python = val,
            "postgresql" => av.postgresql = val,
            "mongodb" => av.mongodb = val,
            _ => return Err(format!("Unknown runtime category: {category}")),
        }
        cfg.save()?;
        Ok(cfg.clone())
    }

    pub fn toggle_phpmyadmin(&self, enabled: bool) -> Result<AppConfig, String> {
        let prof = {
            let mut cfg = self.config.lock().unwrap();
            cfg.active_profile_mut().phpmyadmin_enabled = enabled;
            cfg.save()?;
            cfg.active_profile().clone()
        };
        let disc = discovery::discover_all_with_pma(
            Path::new(&prof.root_dir),
            &prof.active_versions,
            &prof.active_phpmyadmin,
        );
        if let Some(ap) = services::find_active_runtime(&disc.apache, &prof.active_versions.apache) {
            let php = services::find_active_runtime(&disc.php, &prof.active_versions.php);
            let _ = services::generate_apache_config(&prof, ap, php);
        }
        if let Some(ng) = services::find_active_runtime(&disc.nginx, &prof.active_versions.nginx) {
            let _ = services::generate_nginx_config(&prof, ng);
        }
        Ok(self.get_config())
    }

    pub fn set_active_phpmyadmin(&self, selector: &str) -> Result<AppConfig, String> {
        // Resolve selector (full path or folder name) to exact path so duplicates stay distinct.
        let resolved_path = {
            let prof = self.active_profile();
            let disc = discovery::discover_all_with_pma(
                Path::new(&prof.root_dir),
                &prof.active_versions,
                &prof.active_phpmyadmin,
            );
            let norm = |s: &str| s.replace('\\', "/").trim_end_matches('/').to_ascii_lowercase();
            let sel_n = norm(selector);
            disc.phpmyadmin
                .iter()
                .find(|p| norm(&p.path) == sel_n)
                .or_else(|| {
                    disc.phpmyadmin
                        .iter()
                        .find(|p| p.folder_name.eq_ignore_ascii_case(selector))
                })
                .map(|p| p.path.clone())
                .unwrap_or_else(|| selector.to_string())
        };
        let prof = {
            let mut cfg = self.config.lock().unwrap();
            cfg.active_profile_mut().active_phpmyadmin = Some(resolved_path);
            cfg.save()?;
            cfg.active_profile().clone()
        };
        let disc = discovery::discover_all_with_pma(
            Path::new(&prof.root_dir),
            &prof.active_versions,
            &prof.active_phpmyadmin,
        );
        if let Some(pma) = disc.phpmyadmin.iter().find(|p| p.is_active) {
            let port = prof.services.get("mysql").map(|c| c.port).unwrap_or(3306);
            let _ = runtime_installer::configure_phpmyadmin_ready(Path::new(&pma.path), port, false);
        }
        if let Some(ap) = services::find_active_runtime(&disc.apache, &prof.active_versions.apache) {
            let php = services::find_active_runtime(&disc.php, &prof.active_versions.php);
            let _ = services::generate_apache_config(&prof, ap, php);
        }
        if let Some(ng) = services::find_active_runtime(&disc.nginx, &prof.active_versions.nginx) {
            let _ = services::generate_nginx_config(&prof, ng);
        }
        Ok(self.get_config())
    }

    pub fn delete_runtime_version(
        &self,
        category: &str,
        target_path: &str,
    ) -> Result<String, String> {
        let prof = self.active_profile();
        let disc = discovery::discover_all_with_pma(
            Path::new(&prof.root_dir),
            &prof.active_versions,
            &prof.active_phpmyadmin,
        );
        let entries = match category {
            "apache" => &disc.apache,
            "nginx" => &disc.nginx,
            "php" => &disc.php,
            "mysql" => &disc.mysql,
            "redis" => &disc.redis,
            "memcached" => &disc.memcached,
            "mailpit" => &disc.mailpit,
            "postgresql" => &disc.postgresql,
            "mongodb" => &disc.mongodb,
            "nodejs" => &disc.nodejs,
            "python" => &disc.python,
            "phpmyadmin" => &disc.phpmyadmin,
            _ => return Err(format!("Unsupported runtime category: {category}")),
        };
        let target_entry = entries
            .iter()
            .find(|e| e.path.eq_ignore_ascii_case(target_path))
            .ok_or_else(|| "Selected runtime version was not found on disk.".to_string())?;

        if target_entry.is_active && entries.len() > 1 {
            return Err("Switch to another version first before deleting the active version.".into());
        }
        if target_entry.is_active {
            let mut running = self.services.lock().unwrap();
            let statuses = services::collect_statuses(&prof, &mut running);
            if statuses.iter().any(|s| s.id == category && s.running) {
                return Err(format!(
                    "Stop {category} first before deleting its active version."
                ));
            }
        }

        let msg = runtime_installer::delete_runtime_version(&prof, category, &target_entry.path)?;

        // Refresh defaults & web server aliases if active version was removed
        let updated_prof = {
            let mut cfg = self.config.lock().unwrap();
            {
                let p = cfg.active_profile_mut();
                let disc_after = discovery::discover_all_with_pma(
                    Path::new(&p.root_dir),
                    &p.active_versions,
                    &p.active_phpmyadmin,
                );
                discovery::auto_select_defaults(p, &disc_after);
            }
            let _ = cfg.save();
            cfg.active_profile().clone()
        };
        if matches!(category, "phpmyadmin" | "php" | "apache" | "nginx") {
            let disc_after = discovery::discover_all_with_pma(
                Path::new(&updated_prof.root_dir),
                &updated_prof.active_versions,
                &updated_prof.active_phpmyadmin,
            );
            if let Some(ap) =
                services::find_active_runtime(&disc_after.apache, &updated_prof.active_versions.apache)
            {
                let php =
                    services::find_active_runtime(&disc_after.php, &updated_prof.active_versions.php);
                let _ = services::generate_apache_config(&updated_prof, ap, php);
            }
            if let Some(ng) =
                services::find_active_runtime(&disc_after.nginx, &updated_prof.active_versions.nginx)
            {
                let _ = services::generate_nginx_config(&updated_prof, ng);
            }
        }
        Ok(msg)
    }

    pub fn configure_phpmyadmin_now(&self) -> Result<String, String> {
        let prof = self.active_profile();
        let disc = discovery::discover_all_with_pma(
            Path::new(&prof.root_dir),
            &prof.active_versions,
            &prof.active_phpmyadmin,
        );
        let pma = disc
            .phpmyadmin
            .iter()
            .find(|p| p.is_active)
            .or_else(|| disc.phpmyadmin.last())
            .ok_or("No phpMyAdmin installation found in bin/.")?;
        let port = prof.services.get("mysql").map(|c| c.port).unwrap_or(3306);
        runtime_installer::configure_phpmyadmin_ready(Path::new(&pma.path), port, true)?;
        Ok(format!("Regenerated config.inc.php for {} (port {port}).", pma.folder_name))
    }

    pub fn start_all_services(&self) -> BatchServiceResult {
        let profile = self.active_profile();
        let mut result = BatchServiceResult::default();
        let mut running = self.services.lock().unwrap();
        let statuses = services::collect_statuses(&profile, &mut running);
        for st in statuses {
            if !st.enabled {
                continue;
            }
            if st.running {
                let note = if st.external {
                    format!("{} already running (external on :{})", st.name, st.port)
                } else {
                    format!("{} already running", st.name)
                };
                result.skipped.push(note);
                continue;
            }
            if !st.installed {
                result.missing_services.push(st.id.clone());
                result
                    .errors
                    .push(format!("{}: binary not found in bin/{}", st.name, st.id));
                continue;
            }
            match services::start_service(&st.id, &profile, &mut running) {
                Ok(m) => result.started.push(m),
                Err(e) => result.errors.push(format!("{}: {e}", st.name)),
            }
        }
        result
    }

    pub fn stop_all_services(&self) -> Vec<String> {
        let profile = self.active_profile();
        let mut running = self.services.lock().unwrap();
        let statuses = services::collect_statuses(&profile, &mut running);
        let mut msgs = Vec::new();
        for st in statuses {
            if st.running || running.contains_key(&st.id) {
                if let Ok(m) = services::stop_service(&st.id, &profile, &mut running) {
                    msgs.push(m);
                }
            }
        }
        msgs
    }

    pub fn shutdown_everything(&self) {
        let profile = self.active_profile();
        let mut running = self.services.lock().unwrap();
        let ids: Vec<String> = running.keys().cloned().collect();
        for id in ids {
            let _ = services::stop_service(&id, &profile, &mut running);
        }
        drop(running);
        tunnel::stop_all_tunnels(&self.tunnels);
    }

    /// Reloads whichever web server (Apache or Nginx, including External instances) is currently running.
    pub fn reload_running_web_server(&self) -> Option<Result<String, String>> {
        let profile = self.active_profile();
        let mut running = self.services.lock().unwrap();
        let statuses = services::collect_statuses(&profile, &mut running);
        for ws in ["apache", "nginx"] {
            if statuses.iter().any(|s| s.id == ws && s.running) {
                return Some(services::reload_service(ws, &profile, &mut running));
            }
        }
        None
    }

    /// Stops the active profile's running services, switches to `profile_id`, refreshes its
    /// vhosts/SSL/hosts, and starts its enabled services cleanly.
    pub fn switch_profile_and_restart_services(&self, profile_id: &str) -> Result<String, String> {
        let _ = self.stop_all_services();
        self.switch_profile(profile_id)?;
        let profile = self.active_profile();
        if profile.auto_vhosts {
            let site_list = sites::scan_sites(&profile);
            if !site_list.is_empty() {
                let domains: Vec<String> = site_list.iter().map(|s| s.domain.clone()).collect();
                let _ = ssl::generate_site_bundle_cert(&profile.resolved_ssl_dir(), &domains);
                let _ = sites::regenerate_vhosts(&profile, &site_list);
                let _ = hosts::try_sync_hosts_silent(&hosts::default_hosts_path(), &domains);
            }
        }
        let res = self.start_all_services();
        if res.errors.is_empty() {
            Ok(format!(
                "Switched to '{}' ({} service(s) started).",
                profile.name,
                res.started.len()
            ))
        } else {
            Ok(format!(
                "Switched to '{}' ({} started, {} issue(s): {}).",
                profile.name,
                res.started.len(),
                res.errors.len(),
                res.errors.join(" • ")
            ))
        }
    }

    pub fn sync_sites_hosts_and_ssl(&self) -> Result<String, String> {
        let profile = self.active_profile();
        let site_list = sites::scan_sites(&profile);
        let domains: Vec<String> = site_list.iter().map(|s| s.domain.clone()).collect();
        ssl::generate_site_bundle_cert(&profile.resolved_ssl_dir(), &domains)?;
        let vhost_count = sites::regenerate_vhosts(&profile, &site_list)?;
        let hosts_msg = hosts::sync_hosts_at_path(&hosts::default_hosts_path(), &domains)?;
        let reload_note = match self.reload_running_web_server() {
            Some(Ok(_)) => " Web server reloaded.",
            Some(Err(_)) => " Reload web server failed.",
            None => "",
        };
        Ok(format!(
            "Generated {vhost_count} vhost(s) & SAN SSL cert. {hosts_msg}{reload_note}"
        ))
    }

    pub fn trust_root_ca_and_reload(&self) -> Result<String, String> {
        let profile = self.active_profile();
        let msg = ssl::trust_root_ca(&profile.resolved_ssl_dir())?;
        let site_list = sites::scan_sites(&profile);
        let domains: Vec<String> = site_list.iter().map(|s| s.domain.clone()).collect();
        let _ = ssl::generate_site_bundle_cert(&profile.resolved_ssl_dir(), &domains);
        let _ = sites::regenerate_vhosts(&profile, &site_list);
        {
            let mut running = self.services.lock().unwrap();
            let statuses = services::collect_statuses(&profile, &mut running);
            for ws in ["apache", "nginx"] {
                if statuses.iter().any(|s| s.id == ws && s.running) {
                    let _ = services::reload_service(ws, &profile, &mut running);
                }
            }
        }
        Ok(msg)
    }

    pub fn localhost_url(&self) -> String {
        let profile = self.active_profile();
        let ap = profile.services.get("apache");
        let ng = profile.services.get("nginx");
        let (port, ssl_port, use_ssl) = if ap.map(|s| s.enabled).unwrap_or(false) {
            (
                ap.map(|s| s.port).unwrap_or(80),
                ap.and_then(|s| s.ssl_port).unwrap_or(443),
                ap.map(|s| s.ssl_enabled).unwrap_or(true),
            )
        } else {
            (
                ng.map(|s| s.port).unwrap_or(80),
                ng.and_then(|s| s.ssl_port).unwrap_or(443),
                ng.map(|s| s.ssl_enabled).unwrap_or(true),
            )
        };
        if use_ssl && ssl::get_ssl_status(&profile.resolved_ssl_dir()).ca_trusted {
            if ssl_port == 443 {
                "https://localhost".into()
            } else {
                format!("https://localhost:{ssl_port}")
            }
        } else if port == 80 {
            "http://localhost".into()
        } else {
            format!("http://localhost:{port}")
        }
    }

    pub fn phpmyadmin_url(&self, db_name: Option<&str>) -> String {
        let prof = self.active_profile();
        // Fast O(1) path check first so clicking phpMyAdmin never triggers a full bin/ scan.
        let pma_dir: Option<std::path::PathBuf> = prof
            .active_phpmyadmin
            .as_deref()
            .map(std::path::PathBuf::from)
            .filter(|p| p.is_dir())
            .or_else(|| {
                let disc = discovery::discover_all_with_pma(
                    Path::new(&prof.root_dir),
                    &prof.active_versions,
                    &prof.active_phpmyadmin,
                );
                disc.phpmyadmin
                    .iter()
                    .find(|p| p.is_active)
                    .or_else(|| disc.phpmyadmin.last())
                    .map(|p| std::path::PathBuf::from(&p.path))
            });
        phpmyadmin_url_for_dir(&self.localhost_url(), pma_dir.as_deref(), db_name)
    }

    pub fn cancel_install(&self) {
        self.cancel_install.store(true, Ordering::SeqCst);
    }

    pub fn reset_cancel(&self) {
        self.cancel_install.store(false, Ordering::SeqCst);
    }

    pub fn spawn_background_watcher(self: &Arc<Self>) {
        let core = Arc::clone(self);
        runtime().spawn(async move {
            // Ensure vhosts & SAN SSL cert match current www/ BEFORE auto-starting services,
            // so Apache/Nginx never boot with missing site vhosts or stale certificates.
            let (mut last_profile_id, mut known_sites) = {
                let profile = core.active_profile();
                let mut initial_known = std::collections::HashSet::new();
                if profile.auto_vhosts {
                    let initial_list = sites::scan_sites(&profile);
                    if !initial_list.is_empty() {
                        let domains: Vec<String> =
                            initial_list.iter().map(|s| s.domain.clone()).collect();
                        let _ = ssl::generate_site_bundle_cert(
                            &profile.resolved_ssl_dir(),
                            &domains,
                        );
                        let _ = sites::regenerate_vhosts(&profile, &initial_list);
                        let _ = hosts::try_sync_hosts_silent(
                            &hosts::default_hosts_path(),
                            &domains,
                        );
                    }
                    initial_known = initial_list.iter().map(|s| s.name.clone()).collect();
                }
                (profile.id.clone(), initial_known)
            };

            // Optional auto-start on launch
            let auto_start = core.config.lock().unwrap().start_all_on_launch;
            if auto_start {
                tokio::time::sleep(std::time::Duration::from_millis(300)).await;
                let res = core.start_all_services();
                if !res.started.is_empty() {
                    *core.auto_sync_notice.lock().unwrap() = Some(format!(
                        "Auto-started {} service(s) — localhost is ready.",
                        res.started.len()
                    ));
                }
            }

            loop {
                let profile = core.active_profile();
                if profile.auto_sync_sites {
                    let current_list = sites::scan_sites(&profile);
                    let current_names: std::collections::HashSet<String> =
                        current_list.iter().map(|s| s.name.clone()).collect();

                    if profile.id != last_profile_id {
                        last_profile_id = profile.id.clone();
                        known_sites = current_names;
                        if profile.auto_vhosts && !current_list.is_empty() {
                            let domains: Vec<String> =
                                current_list.iter().map(|s| s.domain.clone()).collect();
                            let _ = ssl::generate_site_bundle_cert(
                                &profile.resolved_ssl_dir(),
                                &domains,
                            );
                            let _ = sites::regenerate_vhosts(&profile, &current_list);
                            let _ = hosts::try_sync_hosts_silent(
                                &hosts::default_hosts_path(),
                                &domains,
                            );
                        }
                    } else if current_names != known_sites {
                        let added: Vec<String> =
                            current_names.difference(&known_sites).cloned().collect();
                        let removed: Vec<String> =
                            known_sites.difference(&current_names).cloned().collect();
                        known_sites = current_names;

                        let domains: Vec<String> =
                            current_list.iter().map(|s| s.domain.clone()).collect();
                        let _ = ssl::generate_site_bundle_cert(
                            &profile.resolved_ssl_dir(),
                            &domains,
                        );
                        let _ = sites::regenerate_vhosts(&profile, &current_list);
                        let hosts_synced = hosts::try_sync_hosts_silent(
                            &hosts::default_hosts_path(),
                            &domains,
                        );
                        let reloaded = matches!(core.reload_running_web_server(), Some(Ok(_)));
                        let mut parts = Vec::new();
                        if !added.is_empty() {
                            parts.push(format!("+{}", added.join(", ")));
                        }
                        if !removed.is_empty() {
                            parts.push(format!("-{}", removed.join(", ")));
                        }
                        let reload_txt = if reloaded { " & web server reloaded" } else { "" };
                        let suffix = if hosts_synced {
                            format!("vhosts, SSL, hosts synced{reload_txt}.")
                        } else {
                            format!("vhosts & SSL updated{reload_txt} (click Sync Hosts for admin hosts edit).")
                        };
                        *core.auto_sync_notice.lock().unwrap() =
                            Some(format!("Detected {}: {suffix}", parts.join(" / ")));
                    }
                }
                tokio::time::sleep(std::time::Duration::from_secs(3)).await;
            }
        });
    }
}

/// Builds the direct phpMyAdmin URL. phpMyAdmin 6+ serves from `public/index.php` and redirects
/// root `index.php` via meta-refresh without preserving query strings, so targeting `public/index.php`
/// directly preserves `?route=/database/structure&db=<name>`.
pub fn phpmyadmin_url_for_dir(
    localhost_base: &str,
    pma_dir: Option<&Path>,
    db_name: Option<&str>,
) -> String {
    let base = format!("{}/phpmyadmin/", localhost_base.trim_end_matches('/'));
    let uses_public = pma_dir
        .map(|d| d.join("public").join("index.php").is_file())
        .unwrap_or(false);
    let prefix = if uses_public { "public/" } else { "" };
    match db_name.map(str::trim) {
        Some(db) if !db.is_empty() => {
            let encoded = encode_uri_component(db);
            format!("{base}{prefix}index.php?route=/database/structure&db={encoded}")
        }
        _ => format!("{base}{prefix}"),
    }
}

fn encode_uri_component(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for b in input.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// Opens a URL directly via Win32 ShellExecuteW on a dedicated STA background thread so query
/// parameters (`&db=...`) are never split by `cmd.exe` and COM/Win32 message pumping never
/// re-enters the GPUI UI thread (which causes `RefCell already mutably borrowed` panics).
pub fn open_url(url: &str) {
    #[cfg(windows)]
    {
        let url_owned = url.to_string();
        std::thread::spawn(move || {
            use std::ffi::OsStr;
            use std::os::windows::ffi::OsStrExt;
            use std::ptr;

            #[link(name = "ole32")]
            extern "system" {
                fn CoInitializeEx(pv_reserved: *mut std::ffi::c_void, dw_co_init: u32) -> i32;
                fn CoUninitialize();
            }

            #[link(name = "shell32")]
            extern "system" {
                fn ShellExecuteW(
                    hwnd: *mut std::ffi::c_void,
                    lp_operation: *const u16,
                    lp_file: *const u16,
                    lp_parameters: *const u16,
                    lp_directory: *const u16,
                    n_show_cmd: i32,
                ) -> isize;
            }

            let op: Vec<u16> = OsStr::new("open").encode_wide().chain(Some(0)).collect();
            let target: Vec<u16> = OsStr::new(&url_owned).encode_wide().chain(Some(0)).collect();
            unsafe {
                // COINIT_APARTMENTTHREADED = 0x2 (required by ShellExecuteW on worker threads)
                let hr = CoInitializeEx(ptr::null_mut(), 0x2);
                ShellExecuteW(
                    ptr::null_mut(),
                    op.as_ptr(),
                    target.as_ptr(),
                    ptr::null(),
                    ptr::null(),
                    1, // SW_SHOWNORMAL
                );
                if hr >= 0 {
                    CoUninitialize();
                }
            }
        });
    }
    #[cfg(not(windows))]
    {
        let _ = url;
    }
}

pub fn open_in_explorer(path: &str) -> Result<(), String> {
    #[cfg(windows)]
    {
        util::silent_cmd("explorer")
            .arg(path)
            .spawn()
            .map_err(|e| format!("Failed to open Explorer: {e}"))?;
    }
    #[cfg(not(windows))]
    {
        let _ = path;
    }
    Ok(())
}

pub fn seed_bundled_runtimes_if_empty(profile: &Profile) {
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let Some(exe_dir) = exe.parent() else {
        return;
    };
    let bundle_dir = exe_dir.join("resources").join("bundle");
    if !bundle_dir.is_dir() {
        return;
    }
    let dst_bin = Path::new(&profile.root_dir).join("bin");
    let already_seeded = dst_bin.join("php").is_dir() || dst_bin.join("mysql").is_dir();
    if already_seeded {
        return;
    }
    for entry in walkdir::WalkDir::new(&bundle_dir)
        .follow_links(false)
        .into_iter()
        .flatten()
    {
        let p = entry.path();
        let Ok(rel) = p.strip_prefix(&bundle_dir) else {
            continue;
        };
        let target = Path::new(&profile.root_dir).join(rel);
        if entry.file_type().is_dir() {
            let _ = fs::create_dir_all(&target);
        } else {
            if let Some(parent) = target.parent() {
                let _ = fs::create_dir_all(parent);
            }
            if !target.exists() {
                let _ = fs::copy(p, &target);
            }
        }
    }
}

pub fn upsert_migrated_profile_in_cfg(cfg: &mut AppConfig, profile: Profile) -> Profile {
    let norm = |s: &str| s.replace('\\', "/").trim_end_matches('/').to_ascii_lowercase();
    let target_root = norm(&profile.root_dir);
    if let Some(existing) = cfg
        .profiles
        .iter_mut()
        .find(|p| norm(&p.root_dir) == target_root && p.linked_from == profile.linked_from)
    {
        existing.name = profile.name;
        existing.document_root = profile.document_root;
        existing.data_dir = profile.data_dir;
        existing.active_versions = profile.active_versions;
        existing.active_phpmyadmin = profile.active_phpmyadmin;
        let id = existing.id.clone();
        let out = existing.clone();
        cfg.active_profile_id = id;
        return out;
    }
    let id = profile.id.clone();
    cfg.active_profile_id = id;
    cfg.profiles.push(profile.clone());
    profile
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upsert_migrated_profile_deduplicates_same_root() {
        let mut cfg = AppConfig::default();
        cfg.profiles.clear();

        let mut p1 = Profile::default_standalone();
        p1.id = "migrated-111".into();
        p1.name = "LocalServer".into();
        p1.root_dir = r"C:\NeoLocalServer".into();
        let r1 = upsert_migrated_profile_in_cfg(&mut cfg, p1);
        assert_eq!(cfg.profiles.len(), 1);
        assert_eq!(r1.id, "migrated-111");

        let mut p2 = Profile::default_standalone();
        p2.id = "migrated-222".into();
        p2.name = "LocalServer".into();
        p2.root_dir = "c:/NeoLocalServer/".into();
        p2.active_versions.php = Some("php-8.4.5".into());
        let r2 = upsert_migrated_profile_in_cfg(&mut cfg, p2);
        assert_eq!(cfg.profiles.len(), 1);
        assert_eq!(r2.id, "migrated-111");
        assert_eq!(cfg.active_profile_id, "migrated-111");
        assert_eq!(cfg.profiles[0].active_versions.php.as_deref(), Some("php-8.4.5"));
    }

    #[test]
    fn phpmyadmin_url_handles_v5_and_v6_public_entrypoint() {
        let root = std::env::temp_dir().join(format!("nls_pma_url_{}", uuid::Uuid::new_v4()));
        let v5 = root.join("pma5");
        let v6 = root.join("pma6");
        fs::create_dir_all(&v5).unwrap();
        fs::create_dir_all(v6.join("public")).unwrap();
        fs::write(v5.join("index.php"), b"<?php").unwrap();
        fs::write(v6.join("public/index.php"), b"<?php").unwrap();

        assert_eq!(
            phpmyadmin_url_for_dir("https://localhost", Some(&v5), Some("bagstudio")),
            "https://localhost/phpmyadmin/index.php?route=/database/structure&db=bagstudio"
        );
        assert_eq!(
            phpmyadmin_url_for_dir("https://localhost", Some(&v6), Some("bagstudio")),
            "https://localhost/phpmyadmin/public/index.php?route=/database/structure&db=bagstudio"
        );
        assert_eq!(
            phpmyadmin_url_for_dir("https://localhost", Some(&v6), None),
            "https://localhost/phpmyadmin/public/"
        );
        let _ = fs::remove_dir_all(&root);
    }
}
