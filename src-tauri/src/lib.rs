mod bugs;
mod config;
mod database;
mod debug;
mod discovery;
mod hosts;
mod migration;
mod monitor;
mod runtime_installer;
mod services;
mod sites;
mod ssl;
mod tray;
mod tunnel;
mod updater;
mod util;

use bugs::{BugTicket, CreateBugInput, UpdateBugInput};
use config::{AppConfig, Profile};
use database::{BackupFile, DatabaseOverview};
use debug::{CompatReport, DiagnosticCheck, LogEntry, LogSource, PhpIniState, XdebugConfig};
use discovery::{DiscoveryResult, SystemRecommendations};
use hosts::HostsInfo;
use migration::{MigrationInventory, MigrationRequest, MigrationSource, MigrationSummary};
use monitor::{ActivePort, SystemMetrics};
use runtime_installer::CatalogItem;
use serde::Serialize;
use services::{BatchServiceResult, RunningService, ServiceStatus};
use sites::{ApacheConfigFile, SiteInfo};
use ssl::SslStatus;
use tunnel::{ActiveTunnelInfo, RunningTunnel, TunnelStatus};
use updater::{ReleaseEntry, UpdateCheckResult};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use sysinfo::System;
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{Emitter, Manager, State};

#[derive(Debug, Clone, Serialize)]
struct SitesAutoSyncedPayload {
    added: Vec<String>,
    removed: Vec<String>,
    hosts_synced: bool,
    total_sites: usize,
}

pub struct AppState {
    pub config: Mutex<AppConfig>,
    pub services: Mutex<HashMap<String, RunningService>>,
    pub tunnels: Mutex<HashMap<String, RunningTunnel>>,
    pub cancel_install: Arc<AtomicBool>,
    pub sys: Mutex<System>,
}

fn active_profile(state: &State<'_, AppState>) -> Profile {
    state.config.lock().unwrap().active_profile().clone()
}

// --- Config & Profiles ---

#[tauri::command]
fn get_config(state: State<'_, AppState>) -> AppConfig {
    state.config.lock().unwrap().clone()
}

#[tauri::command]
fn save_config(state: State<'_, AppState>, config: AppConfig) -> Result<AppConfig, String> {
    let prev_startup = state.config.lock().unwrap().run_at_startup;
    if prev_startup != config.run_at_startup {
        let _ = config::set_run_at_startup(config.run_at_startup);
    }
    config.save()?;
    *state.config.lock().unwrap() = config.clone();
    Ok(config)
}

#[tauri::command]
fn set_theme(state: State<'_, AppState>, theme: String) -> Result<(), String> {
    let mut cfg = state.config.lock().unwrap();
    cfg.theme = config::normalize_theme(&theme);
    cfg.save()
}

#[tauri::command]
fn create_standalone_profile(
    state: State<'_, AppState>,
    name: String,
    root_dir: String,
) -> Result<AppConfig, String> {
    let mut cfg = state.config.lock().unwrap();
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

#[tauri::command]
fn delete_profile(state: State<'_, AppState>, profile_id: String) -> Result<AppConfig, String> {
    let mut cfg = state.config.lock().unwrap();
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

#[tauri::command]
fn switch_profile(state: State<'_, AppState>, profile_id: String) -> Result<AppConfig, String> {
    let mut cfg = state.config.lock().unwrap();
    if !cfg.profiles.iter().any(|p| p.id == profile_id) {
        return Err(format!("Profile '{profile_id}' not found."));
    }
    cfg.active_profile_id = profile_id;
    let disc = discovery::discover_all(
        Path::new(&cfg.active_profile().root_dir),
        &cfg.active_profile().active_versions,
    );
    discovery::auto_select_defaults(cfg.active_profile_mut(), &disc);
    cfg.save()?;
    Ok(cfg.clone())
}

#[tauri::command]
fn set_active_version(
    state: State<'_, AppState>,
    category: String,
    folder_name: String,
) -> Result<AppConfig, String> {
    let mut cfg = state.config.lock().unwrap();
    let av = &mut cfg.active_profile_mut().active_versions;
    let val = Some(folder_name);
    match category.as_str() {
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

#[tauri::command]
fn link_laragon_folder(state: State<'_, AppState>, path: String) -> Result<AppConfig, String> {
    let p = Path::new(&path);
    if !p.is_dir() {
        return Err(format!("Directory does not exist: {path}"));
    }
    let mut cfg = state.config.lock().unwrap();
    let existing_id = cfg
        .profiles
        .iter()
        .find(|pr| pr.root_dir.eq_ignore_ascii_case(&path))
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

// --- Discovery & Runtime Installer ---

#[tauri::command]
fn get_system_recommendations(state: State<'_, AppState>) -> SystemRecommendations {
    let profile = active_profile(&state);
    discovery::get_system_recommendations(&profile)
}

#[tauri::command]
fn install_runtime_folder(
    state: State<'_, AppState>,
    category: String,
    source_folder: String,
    folder_name: String,
    app: tauri::AppHandle,
) -> Result<String, String> {
    let mut profile = active_profile(&state);
    let msg =
        runtime_installer::install_runtime_folder(&profile, &category, &source_folder, &folder_name)?;
    let _ = runtime_installer::auto_configure_after_install(&mut profile, &category, &folder_name);
    {
        let mut cfg = state.config.lock().unwrap();
        *cfg.active_profile_mut() = profile;
        let _ = cfg.save();
    }
    tray::refresh_tray(&app);
    Ok(msg)
}

#[tauri::command]
fn import_stack_from_laragon(
    state: State<'_, AppState>,
    laragon_path: String,
    categories: Vec<String>,
    app: tauri::AppHandle,
) -> Result<Vec<String>, String> {
    state.cancel_install.store(false, Ordering::SeqCst);
    let mut profile = active_profile(&state);
    let imported = runtime_installer::import_stack_from_laragon(
        &mut profile,
        &laragon_path,
        &categories,
        &state.cancel_install,
        &app,
    )?;
    {
        let mut cfg = state.config.lock().unwrap();
        *cfg.active_profile_mut() = profile;
        cfg.setup_wizard_completed = true;
        cfg.save()?;
    }
    tray::refresh_tray(&app);
    Ok(imported)
}

#[tauri::command]
fn cancel_runtime_install(state: State<'_, AppState>) {
    state.cancel_install.store(true, Ordering::SeqCst);
}

#[tauri::command]
fn apply_php_recommended(state: State<'_, AppState>, php_dir: String) -> Result<String, String> {
    let profile = active_profile(&state);
    runtime_installer::configure_php_ready(Path::new(&php_dir), Path::new(&profile.root_dir))?;
    Ok("Applied recommended php.ini settings and essential extensions.".into())
}

#[tauri::command]
fn regenerate_default_index_php(state: State<'_, AppState>) -> Result<String, String> {
    let profile = active_profile(&state);
    let p = config::write_default_index_php(&profile, true)?;
    Ok(format!("Updated localhost dashboard at {}.", p.display()))
}

#[tauri::command]
fn toggle_phpmyadmin(state: State<'_, AppState>, enabled: bool) -> Result<AppConfig, String> {
    let mut cfg = state.config.lock().unwrap();
    cfg.active_profile_mut().phpmyadmin_enabled = enabled;
    let prof = cfg.active_profile().clone();
    cfg.save()?;
    drop(cfg);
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
    Ok(state.config.lock().unwrap().clone())
}

#[tauri::command]
fn set_active_phpmyadmin(
    state: State<'_, AppState>,
    folder_name: String,
) -> Result<AppConfig, String> {
    let mut cfg = state.config.lock().unwrap();
    cfg.active_profile_mut().active_phpmyadmin = Some(folder_name);
    let prof = cfg.active_profile().clone();
    cfg.save()?;
    drop(cfg);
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
    Ok(state.config.lock().unwrap().clone())
}

#[tauri::command]
fn configure_phpmyadmin_now(state: State<'_, AppState>) -> Result<String, String> {
    let prof = active_profile(&state);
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

#[tauri::command]
fn mark_setup_wizard_done(state: State<'_, AppState>) -> Result<(), String> {
    let mut cfg = state.config.lock().unwrap();
    cfg.setup_wizard_completed = true;
    cfg.save()
}

#[tauri::command]
fn list_apache_configs(state: State<'_, AppState>) -> Vec<ApacheConfigFile> {
    let profile = active_profile(&state);
    sites::list_apache_configs(&profile)
}

#[tauri::command]
fn read_text_file(path: String) -> Result<String, String> {
    fs::read_to_string(&path).map_err(|e| format!("Failed to read file: {e}"))
}

#[tauri::command]
fn save_apache_config(
    state: State<'_, AppState>,
    path: String,
    content: String,
) -> Result<String, String> {
    let profile = active_profile(&state);
    sites::save_apache_config_file(&profile, &path, &content)
}

#[tauri::command]
fn reset_auto_vhosts(state: State<'_, AppState>) -> Result<String, String> {
    let profile = active_profile(&state);
    let n = sites::reset_all_auto_vhosts(&profile)?;
    Ok(format!("Regenerated {n} virtual host config(s) and SAN SSL certificate."))
}

#[tauri::command]
fn save_raw_hosts(content: String) -> Result<String, String> {
    hosts::save_raw_hosts_content(&hosts::default_hosts_path(), &content)
}

#[tauri::command]
fn open_hosts_editor(state: State<'_, AppState>) -> Result<String, String> {
    let profile = active_profile(&state);
    hosts::open_hosts_in_editor(Path::new(&profile.root_dir))
}

#[tauri::command]
fn list_databases_full(state: State<'_, AppState>) -> DatabaseOverview {
    let profile = active_profile(&state);
    database::list_databases_full(&profile)
}

#[tauri::command]
fn discover_runtimes(state: State<'_, AppState>) -> DiscoveryResult {
    let profile = active_profile(&state);
    discovery::discover_all_with_pma(
        Path::new(&profile.root_dir),
        &profile.active_versions,
        &profile.active_phpmyadmin,
    )
}

#[tauri::command]
fn get_runtime_catalog() -> Vec<CatalogItem> {
    runtime_installer::get_runtime_catalog()
}

#[tauri::command]
fn install_runtime_zip(
    state: State<'_, AppState>,
    category: String,
    zip_path: String,
    folder_name: String,
    app: tauri::AppHandle,
) -> Result<String, String> {
    let mut profile = active_profile(&state);
    let msg = runtime_installer::install_runtime_from_zip(
        &profile,
        &category,
        &zip_path,
        &folder_name,
        &app,
    )?;
    let _ = runtime_installer::auto_configure_after_install(&mut profile, &category, &folder_name);
    {
        let mut cfg = state.config.lock().unwrap();
        *cfg.active_profile_mut() = profile;
        let _ = cfg.save();
    }
    tray::refresh_tray(&app);
    Ok(msg)
}

#[tauri::command]
async fn download_runtime(
    state: State<'_, AppState>,
    item_id: Option<String>,
    category: String,
    url: String,
    folder_name: String,
    app: tauri::AppHandle,
) -> Result<String, String> {
    state.cancel_install.store(false, Ordering::SeqCst);
    let id = item_id.unwrap_or_else(|| folder_name.clone());
    let mut profile = state.config.lock().unwrap().active_profile().clone();
    let msg = runtime_installer::download_and_install_runtime(
        &profile,
        &id,
        &category,
        &url,
        &folder_name,
        &state.cancel_install,
        &app,
    )
    .await?;
    let _ = runtime_installer::auto_configure_after_install(&mut profile, &category, &folder_name);
    {
        let mut cfg = state.config.lock().unwrap();
        *cfg.active_profile_mut() = profile;
        let _ = cfg.save();
    }
    let _ = app.emit(
        "runtime-progress",
        runtime_installer::InstallProgress {
            item_id: id,
            task: folder_name.clone(),
            stage: "done".into(),
            percent: 100,
            message: format!("Ready: {category}/{folder_name}"),
        },
    );
    tray::refresh_tray(&app);
    Ok(msg)
}

// --- Services ---

#[tauri::command]
fn get_services_status(state: State<'_, AppState>) -> Vec<ServiceStatus> {
    let profile = active_profile(&state);
    let mut running = state.services.lock().unwrap();
    services::collect_statuses(&profile, &mut running)
}

#[tauri::command]
fn get_app_version() -> String {
    updater::current_version()
}

#[tauri::command]
fn acknowledge_version(state: State<'_, AppState>) -> Result<(), String> {
    let mut cfg = state.config.lock().unwrap();
    cfg.last_seen_version = Some(updater::current_version());
    cfg.save()
}

#[tauri::command]
async fn check_for_updates() -> UpdateCheckResult {
    updater::check_for_updates().await
}

#[tauri::command]
fn get_changelog() -> Vec<ReleaseEntry> {
    updater::get_embedded_changelog()
}

#[tauri::command]
async fn download_and_install_update(
    download_url: String,
    app: tauri::AppHandle,
) -> Result<String, String> {
    let exe_path = updater::download_update_installer(&download_url, &app).await?;
    // Stop managed services cleanly before spawning the NSIS setup upgrade
    {
        let state = app.state::<AppState>();
        let profile = state.config.lock().unwrap().active_profile().clone();
        let mut running = state.services.lock().unwrap();
        let ids: Vec<String> = running.keys().cloned().collect();
        for id in ids {
            let _ = services::stop_service(&id, &profile, &mut running);
        }
        tunnel::stop_all_tunnels(&state.tunnels);
    }
    std::process::Command::new(&exe_path)
        .spawn()
        .map_err(|e| format!("Failed to launch update installer: {e}"))?;
    let app_clone = app.clone();
    tokio::spawn(async move {
        tokio::time::sleep(std::time::Duration::from_millis(600)).await;
        app_clone.exit(0);
    });
    Ok(exe_path)
}

#[tauri::command]
fn start_service(
    state: State<'_, AppState>,
    service_id: String,
    app: tauri::AppHandle,
) -> Result<String, String> {
    let profile = active_profile(&state);
    let res = {
        let mut running = state.services.lock().unwrap();
        services::start_service(&service_id, &profile, &mut running)
    };
    tray::refresh_tray(&app);
    res
}

#[tauri::command]
fn stop_service(
    state: State<'_, AppState>,
    service_id: String,
    app: tauri::AppHandle,
) -> Result<String, String> {
    let profile = active_profile(&state);
    let res = {
        let mut running = state.services.lock().unwrap();
        services::stop_service(&service_id, &profile, &mut running)
    };
    tray::refresh_tray(&app);
    res
}

#[tauri::command]
fn reload_service(
    state: State<'_, AppState>,
    service_id: String,
    app: tauri::AppHandle,
) -> Result<String, String> {
    let profile = active_profile(&state);
    let res = {
        let mut running = state.services.lock().unwrap();
        services::reload_service(&service_id, &profile, &mut running)
    };
    tray::refresh_tray(&app);
    res
}

#[tauri::command]
fn start_all_services(state: State<'_, AppState>, app: tauri::AppHandle) -> BatchServiceResult {
    let profile = active_profile(&state);
    let mut result = BatchServiceResult::default();
    {
        let mut running = state.services.lock().unwrap();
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
    }
    tray::refresh_tray(&app);
    result
}

#[tauri::command]
fn stop_all_services(state: State<'_, AppState>, app: tauri::AppHandle) -> Vec<String> {
    let profile = active_profile(&state);
    let msgs = {
        let mut running = state.services.lock().unwrap();
        let mut m_list = Vec::new();
        for (id, _) in services::SERVICE_ORDER {
            if running.contains_key(*id) {
                if let Ok(m) = services::stop_service(id, &profile, &mut running) {
                    m_list.push(m);
                }
            }
        }
        m_list
    };
    tray::refresh_tray(&app);
    msgs
}

#[tauri::command]
fn open_terminal(state: State<'_, AppState>, working_dir: Option<String>) -> Result<String, String> {
    let profile = active_profile(&state);
    services::open_terminal_with_env(&profile, working_dir.as_deref())
}

#[tauri::command]
fn open_path_in_explorer(path: String) -> Result<(), String> {
    #[cfg(windows)]
    {
        util::silent_cmd("explorer")
            .arg(&path)
            .spawn()
            .map_err(|e| format!("Failed to open Explorer: {e}"))?;
        return Ok(());
    }
    #[cfg(not(windows))]
    {
        let _ = path;
        Ok(())
    }
}

#[tauri::command]
fn launch_tool(exe_path: String) -> Result<(), String> {
    let p = Path::new(&exe_path);
    if !p.is_file() {
        return Err(format!("Tool not found: {exe_path}"));
    }
    std::process::Command::new(p)
        .spawn()
        .map_err(|e| format!("Failed to launch tool: {e}"))?;
    Ok(())
}

// --- Sites ---

#[tauri::command]
fn list_sites(state: State<'_, AppState>) -> Vec<SiteInfo> {
    let profile = active_profile(&state);
    sites::scan_sites(&profile)
}

#[tauri::command]
fn update_site_override(
    state: State<'_, AppState>,
    site_name: String,
    custom_domain: Option<String>,
    php_version: Option<String>,
    ssl_enabled: bool,
) -> Result<String, String> {
    let mut cfg = state.config.lock().unwrap();
    let prof = cfg.active_profile_mut();
    let entry = prof.site_overrides.entry(site_name).or_default();
    entry.custom_domain = custom_domain.filter(|s| !s.trim().is_empty());
    entry.php_version = php_version.filter(|s| !s.trim().is_empty());
    entry.ssl_enabled = ssl_enabled;
    let prof_clone = prof.clone();
    cfg.save()?;
    drop(cfg);
    let site_list = sites::scan_sites(&prof_clone);
    sites::regenerate_vhosts(&prof_clone, &site_list)?;
    Ok("Updated site configuration and virtual hosts.".into())
}

#[tauri::command]
fn create_quick_app(
    state: State<'_, AppState>,
    name: String,
    template: String,
) -> Result<SiteInfo, String> {
    let profile = active_profile(&state);
    sites::create_quick_app(&profile, &name, &template)
}

#[tauri::command]
fn delete_site(state: State<'_, AppState>, name: String) -> Result<String, String> {
    let profile = active_profile(&state);
    sites::delete_site(&profile, &name)
}

#[tauri::command]
fn sync_sites_hosts_and_ssl(state: State<'_, AppState>) -> Result<String, String> {
    let profile = active_profile(&state);
    let site_list = sites::scan_sites(&profile);
    let domains: Vec<String> = site_list.iter().map(|s| s.domain.clone()).collect();
    ssl::generate_site_bundle_cert(&profile.resolved_ssl_dir(), &domains)?;
    let vhost_count = sites::regenerate_vhosts(&profile, &site_list)?;
    let hosts_msg = hosts::sync_hosts_at_path(&hosts::default_hosts_path(), &domains)?;
    Ok(format!("Generated {vhost_count} vhost(s) & SAN SSL cert. {hosts_msg}"))
}

// --- SSL & Hosts ---

#[tauri::command]
fn get_ssl_status(state: State<'_, AppState>) -> SslStatus {
    let profile = active_profile(&state);
    ssl::get_ssl_status(&profile.resolved_ssl_dir())
}

#[tauri::command]
fn trust_root_ca(state: State<'_, AppState>, app: tauri::AppHandle) -> Result<String, String> {
    let profile = active_profile(&state);
    let msg = ssl::trust_root_ca(&profile.resolved_ssl_dir())?;
    // Immediately re-sign site certs with the shared CA and reload active web server so HTTPS works right away.
    let site_list = sites::scan_sites(&profile);
    let domains: Vec<String> = site_list.iter().map(|s| s.domain.clone()).collect();
    let _ = ssl::generate_site_bundle_cert(&profile.resolved_ssl_dir(), &domains);
    let _ = sites::regenerate_vhosts(&profile, &site_list);
    {
        let mut running = state.services.lock().unwrap();
        let statuses = services::collect_statuses(&profile, &mut running);
        for ws in ["apache", "nginx"] {
            if statuses.iter().any(|s| s.id == ws && s.running) {
                let _ = services::reload_service(ws, &profile, &mut running);
            }
        }
    }
    tray::refresh_tray(&app);
    Ok(msg)
}

#[tauri::command]
fn regenerate_ssl_certs(state: State<'_, AppState>) -> Result<String, String> {
    let profile = active_profile(&state);
    let site_list = sites::scan_sites(&profile);
    let domains: Vec<String> = site_list.iter().map(|s| s.domain.clone()).collect();
    ssl::generate_site_bundle_cert(&profile.resolved_ssl_dir(), &domains)?;
    sites::regenerate_vhosts(&profile, &site_list)?;
    Ok(format!("Regenerated SAN SSL certificate for {} site(s).", domains.len()))
}

#[tauri::command]
fn get_hosts_info() -> Result<HostsInfo, String> {
    hosts::read_hosts_file(&hosts::default_hosts_path())
}

#[tauri::command]
fn sync_hosts(state: State<'_, AppState>) -> Result<String, String> {
    let profile = active_profile(&state);
    let domains: Vec<String> = sites::scan_sites(&profile)
        .into_iter()
        .map(|s| s.domain)
        .collect();
    hosts::sync_hosts_at_path(&hosts::default_hosts_path(), &domains)
}

// --- Monitoring ---

#[tauri::command]
fn get_system_metrics(state: State<'_, AppState>) -> SystemMetrics {
    let profile = active_profile(&state);
    let tracked: Vec<(String, Option<u32>, u64)> = {
        let mut running = state.services.lock().unwrap();
        services::collect_statuses(&profile, &mut running)
            .into_iter()
            .map(|s| (s.id, s.pid, s.uptime_secs))
            .collect()
    };
    let mut sys = state.sys.lock().unwrap();
    monitor::collect_system_metrics(&mut sys, &profile, &tracked)
}

#[tauri::command]
fn get_active_ports(state: State<'_, AppState>) -> Vec<ActivePort> {
    let profile = active_profile(&state);
    let mut sys = state.sys.lock().unwrap();
    monitor::get_active_ports(&mut sys, &profile)
}

#[tauri::command]
fn kill_process(pid: u32) -> Result<String, String> {
    monitor::kill_pid_safely(pid)
}

// --- Debug, PHP Config & Diagnostics ---

#[tauri::command]
fn list_log_sources(state: State<'_, AppState>) -> Vec<LogSource> {
    let profile = active_profile(&state);
    debug::list_log_sources(&profile)
}

#[tauri::command]
fn read_logs(
    state: State<'_, AppState>,
    source_id: String,
    tail_lines: Option<usize>,
) -> Result<Vec<LogEntry>, String> {
    let profile = active_profile(&state);
    debug::read_parsed_logs(&profile, &source_id, tail_lines.unwrap_or(300))
}

#[tauri::command]
fn clear_log(state: State<'_, AppState>, source_id: String) -> Result<String, String> {
    let profile = active_profile(&state);
    debug::clear_log_file(&profile, &source_id)
}

#[tauri::command]
fn get_php_ini(php_dir: String) -> Result<PhpIniState, String> {
    debug::read_php_ini_state(Path::new(&php_dir))
}

#[tauri::command]
fn toggle_php_extension(
    php_dir: String,
    ext_name: String,
    enabled: bool,
) -> Result<(), String> {
    debug::toggle_php_extension(Path::new(&php_dir), &ext_name, enabled)
}

#[tauri::command]
fn save_php_settings(
    php_dir: String,
    settings: HashMap<String, String>,
) -> Result<(), String> {
    debug::update_php_settings(Path::new(&php_dir), &settings)
}

#[tauri::command]
fn save_xdebug_config(php_dir: String, config: XdebugConfig) -> Result<(), String> {
    debug::update_xdebug_config(Path::new(&php_dir), &config)
}

#[tauri::command]
fn run_diagnostics(state: State<'_, AppState>) -> Vec<DiagnosticCheck> {
    let profile = active_profile(&state);
    debug::run_health_diagnostics(&profile)
}

#[tauri::command]
fn scan_php_compat(
    state: State<'_, AppState>,
    site_name: String,
    php_folder: String,
) -> Result<CompatReport, String> {
    let profile = active_profile(&state);
    debug::scan_php_compatibility(&profile, &site_name, &php_folder)
}

// --- Bug Tracker ---

#[tauri::command]
fn list_bugs() -> Vec<BugTicket> {
    bugs::load_bugs_from(&bugs::bugs_file_path())
}

#[tauri::command]
fn create_bug(input: CreateBugInput) -> Result<BugTicket, String> {
    bugs::create_bug_in(&bugs::bugs_file_path(), input)
}

#[tauri::command]
fn update_bug(input: UpdateBugInput) -> Result<BugTicket, String> {
    bugs::update_bug_in(&bugs::bugs_file_path(), input)
}

#[tauri::command]
fn delete_bug(id: String) -> Result<(), String> {
    bugs::delete_bug_in(&bugs::bugs_file_path(), &id)
}

#[tauri::command]
fn export_bugs_md() -> String {
    bugs::export_bugs_markdown(&bugs::load_bugs_from(&bugs::bugs_file_path()))
}

// --- Databases ---

#[tauri::command]
fn list_databases(state: State<'_, AppState>) -> Result<Vec<String>, String> {
    let profile = active_profile(&state);
    database::list_databases(&profile)
}

#[tauri::command]
fn create_database(state: State<'_, AppState>, db_name: String) -> Result<String, String> {
    let profile = active_profile(&state);
    database::create_database(&profile, &db_name)
}

#[tauri::command]
fn drop_database(state: State<'_, AppState>, db_name: String) -> Result<String, String> {
    let profile = active_profile(&state);
    database::drop_database(&profile, &db_name)
}

#[tauri::command]
fn backup_database(state: State<'_, AppState>, db_name: String) -> Result<BackupFile, String> {
    let profile = active_profile(&state);
    database::backup_database(&profile, &db_name)
}

#[tauri::command]
fn list_db_backups(state: State<'_, AppState>) -> Vec<BackupFile> {
    let profile = active_profile(&state);
    database::list_backups(&profile)
}

#[tauri::command]
fn restore_database(
    state: State<'_, AppState>,
    db_name: String,
    sql_path: String,
) -> Result<String, String> {
    let profile = active_profile(&state);
    database::restore_database(&profile, &db_name, &sql_path)
}

#[tauri::command]
fn open_database_in_client(state: State<'_, AppState>, db_name: String) -> Result<String, String> {
    let profile = active_profile(&state);
    database::open_database_in_client(&profile, &db_name)
}

// --- Public Internet Tunnels (Cloudflare Quick Tunnel) ---

#[tauri::command]
fn get_tunnel_status(state: State<'_, AppState>) -> TunnelStatus {
    let profile = active_profile(&state);
    tunnel::collect_tunnel_status(Path::new(&profile.root_dir), &state.tunnels)
}

#[tauri::command]
async fn install_cloudflared(
    state: State<'_, AppState>,
    app: tauri::AppHandle,
) -> Result<String, String> {
    let root = active_profile(&state).root_dir;
    tunnel::install_cloudflared(Path::new(&root), &app).await
}

#[tauri::command]
async fn start_tunnel(
    state: State<'_, AppState>,
    site_name: String,
    domain: String,
    local_port: Option<u16>,
) -> Result<ActiveTunnelInfo, String> {
    let profile = active_profile(&state);
    let port = local_port.unwrap_or_else(|| {
        let ap_on = profile.services.get("apache").map(|s| s.enabled).unwrap_or(false);
        if ap_on {
            profile.services.get("apache").map(|s| s.port).unwrap_or(80)
        } else {
            profile.services.get("nginx").map(|s| s.port).unwrap_or(80)
        }
    });
    let root = profile.root_dir.clone();
    tunnel::start_tunnel(Path::new(&root), &site_name, &domain, port, &state.tunnels)
}

#[tauri::command]
fn stop_tunnel(state: State<'_, AppState>, site_name: String) -> Result<String, String> {
    tunnel::stop_tunnel(&site_name, &state.tunnels)
}

// --- Migration Wizard ---

#[tauri::command]
fn detect_migration_sources() -> Vec<MigrationSource> {
    migration::detect_migration_sources()
}

#[tauri::command]
fn inspect_migration_source(path: String) -> Result<MigrationInventory, String> {
    migration::inspect_migration_source(&path)
}

#[tauri::command]
fn execute_migration(
    state: State<'_, AppState>,
    request: MigrationRequest,
    app: tauri::AppHandle,
) -> Result<MigrationSummary, String> {
    let summary = migration::execute_migration(request, &app)?;
    let mut cfg = state.config.lock().unwrap();
    cfg.active_profile_id = summary.profile.id.clone();
    cfg.profiles.push(summary.profile.clone());
    cfg.save()?;
    Ok(summary)
}

/// If the installer bundled runtimes under <exe_dir>/resources/bundle/, seed them into <root>/bin once.
fn seed_bundled_runtimes_if_empty(profile: &Profile) {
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
    for entry in walkdir::WalkDir::new(&bundle_dir).follow_links(false).into_iter().flatten() {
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

fn spawn_site_watcher(app_handle: tauri::AppHandle) {
    tauri::async_runtime::spawn(async move {
        let mut last_profile_id = String::new();
        let mut known_sites: HashSet<String> = HashSet::new();
        let mut last_health = tray::TrayHealth::Stopped;
        let mut last_running_count = usize::MAX;
        let mut initialized = false;

        loop {
            let (profile, running_count, health) = {
                let state = app_handle.state::<AppState>();
                let p = state.config.lock().unwrap().active_profile().clone();
                let statuses = {
                    let mut running = state.services.lock().unwrap();
                    services::collect_statuses(&p, &mut running)
                };
                let rc = statuses.iter().filter(|s| s.running).count();
                let h = tray::TrayHealth::from_services(&statuses);
                (p, rc, h)
            };

            let mut need_tray_refresh = !initialized
                || health != last_health
                || running_count != last_running_count
                || profile.id != last_profile_id;
            last_health = health;
            last_running_count = running_count;

            if profile.auto_sync_sites {
                let current_list = sites::scan_sites(&profile);
                let current_names: HashSet<String> =
                    current_list.iter().map(|s| s.name.clone()).collect();

                if profile.id != last_profile_id || !initialized {
                    last_profile_id = profile.id.clone();
                    known_sites = current_names.clone();
                    initialized = true;
                    if profile.auto_vhosts && !current_list.is_empty() {
                        let domains: Vec<String> =
                            current_list.iter().map(|s| s.domain.clone()).collect();
                        let _ = ssl::generate_site_bundle_cert(&profile.resolved_ssl_dir(), &domains);
                        let _ = sites::regenerate_vhosts(&profile, &current_list);
                        let hosts_synced =
                            hosts::try_sync_hosts_silent(&hosts::default_hosts_path(), &domains);
                        let _ = app_handle.emit(
                            "sites-auto-synced",
                            SitesAutoSyncedPayload {
                                added: Vec::new(),
                                removed: Vec::new(),
                                hosts_synced,
                                total_sites: current_list.len(),
                            },
                        );
                    }
                    need_tray_refresh = true;
                } else if current_names != known_sites {
                    let added: Vec<String> =
                        current_names.difference(&known_sites).cloned().collect();
                    let removed: Vec<String> =
                        known_sites.difference(&current_names).cloned().collect();
                    known_sites = current_names;

                    let domains: Vec<String> =
                        current_list.iter().map(|s| s.domain.clone()).collect();
                    let _ = ssl::generate_site_bundle_cert(&profile.resolved_ssl_dir(), &domains);
                    let _ = sites::regenerate_vhosts(&profile, &current_list);
                    let hosts_synced =
                        hosts::try_sync_hosts_silent(&hosts::default_hosts_path(), &domains);

                    let _ = app_handle.emit(
                        "sites-auto-synced",
                        SitesAutoSyncedPayload {
                            added,
                            removed,
                            hosts_synced,
                            total_sites: current_list.len(),
                        },
                    );
                    need_tray_refresh = true;
                }
            } else {
                initialized = true;
            }

            if need_tray_refresh {
                tray::refresh_tray(&app_handle);
            }

            tokio::time::sleep(std::time::Duration::from_secs(3)).await;
        }
    });
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let mut cfg = AppConfig::load();
    config::ensure_default_workspace(cfg.active_profile());
    seed_bundled_runtimes_if_empty(cfg.active_profile());
    let disc = discovery::discover_all(
        Path::new(&cfg.active_profile().root_dir),
        &cfg.active_profile().active_versions,
    );
    discovery::auto_select_defaults(cfg.active_profile_mut(), &disc);
    let _ = cfg.save();

    let mut sys = System::new_all();
    sys.refresh_cpu_usage();

    tauri::Builder::default()
        .manage(AppState {
            config: Mutex::new(cfg),
            services: Mutex::new(HashMap::new()),
            tunnels: Mutex::new(HashMap::new()),
            cancel_install: Arc::new(AtomicBool::new(false)),
            sys: Mutex::new(sys),
        })
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_shell::init())
        .setup(|app| {
            let state = app.state::<AppState>();
            let init_profile = state.config.lock().unwrap().active_profile().clone();
            let init_services = {
                let mut running = state.services.lock().unwrap();
                services::collect_statuses(&init_profile, &mut running)
            };
            let init_sites = sites::scan_sites(&init_profile);
            let init_health = tray::TrayHealth::from_services(&init_services);
            let menu = tray::build_tray_menu(
                app.handle(),
                &init_profile,
                &init_services,
                &init_sites,
            )?;

            TrayIconBuilder::with_id(tray::TRAY_ID)
                .icon(tray::render_tray_icon(init_health))
                .menu(&menu)
                .tooltip(format!(
                    "NeoLocalServer v{} — {}",
                    env!("CARGO_PKG_VERSION"),
                    init_health.label()
                ))
                .on_menu_event(|app, event| {
                    let id = event.id().as_ref();
                    if let Some(url) = id.strip_prefix("site::") {
                        let _ = util::silent_cmd("cmd").args(["/C", "start", "", url]).spawn();
                        return;
                    }
                    if let Some(svc_id) = id.strip_prefix("svc::") {
                        let state = app.state::<AppState>();
                        let profile = state.config.lock().unwrap().active_profile().clone();
                        {
                            let mut running = state.services.lock().unwrap();
                            if running.contains_key(svc_id) {
                                let _ = services::stop_service(svc_id, &profile, &mut running);
                            } else {
                                let _ = services::start_service(svc_id, &profile, &mut running);
                            }
                        }
                        tray::refresh_tray(app);
                        return;
                    }
                    if let Some(tool) = id.strip_prefix("tool::") {
                        let state = app.state::<AppState>();
                        let profile = state.config.lock().unwrap().active_profile().clone();
                        match tool {
                            "terminal" => {
                                let _ = services::open_terminal_with_env(&profile, None);
                            }
                            "www" => {
                                let _ = util::silent_cmd("explorer")
                                    .arg(&profile.document_root)
                                    .spawn();
                            }
                            "root" => {
                                let _ = util::silent_cmd("explorer").arg(&profile.root_dir).spawn();
                            }
                            "hosts" => {
                                let _ = hosts::open_hosts_in_editor(Path::new(&profile.root_dir));
                            }
                            "phpmyadmin" => {
                                let ap_on = profile
                                    .services
                                    .get("apache")
                                    .map(|s| s.enabled)
                                    .unwrap_or(false);
                                let port = if ap_on {
                                    profile.services.get("apache").map(|s| s.port).unwrap_or(80)
                                } else {
                                    profile.services.get("nginx").map(|s| s.port).unwrap_or(80)
                                };
                                let url = if port == 80 {
                                    "http://localhost/phpmyadmin".to_string()
                                } else {
                                    format!("http://localhost:{port}/phpmyadmin")
                                };
                                let _ = util::silent_cmd("cmd")
                                    .args(["/C", "start", "", &url])
                                    .spawn();
                            }
                            "mailpit" => {
                                let ui = profile
                                    .services
                                    .get("mailpit")
                                    .and_then(|s| s.ui_port)
                                    .unwrap_or(8025);
                                let url = format!("http://localhost:{ui}");
                                let _ = util::silent_cmd("cmd")
                                    .args(["/C", "start", "", &url])
                                    .spawn();
                            }
                            "sync" => {
                                let site_list = sites::scan_sites(&profile);
                                let domains: Vec<String> =
                                    site_list.iter().map(|s| s.domain.clone()).collect();
                                let _ = ssl::generate_site_bundle_cert(
                                    &profile.resolved_ssl_dir(),
                                    &domains,
                                );
                                let _ = sites::regenerate_vhosts(&profile, &site_list);
                                let _ = hosts::sync_hosts_at_path(
                                    &hosts::default_hosts_path(),
                                    &domains,
                                );
                            }
                            _ => {}
                        }
                        return;
                    }
                    match id {
                        "open" => {
                            if let Some(w) = app.get_webview_window("main") {
                                let _ = w.show();
                                let _ = w.set_focus();
                            }
                        }
                        "start_all" => {
                            let state = app.state::<AppState>();
                            let profile = state.config.lock().unwrap().active_profile().clone();
                            {
                                let mut running = state.services.lock().unwrap();
                                for (sid, _) in services::SERVICE_ORDER {
                                    if profile.services.get(*sid).map(|c| c.enabled).unwrap_or(false)
                                    {
                                        let _ = services::start_service(sid, &profile, &mut running);
                                    }
                                }
                            }
                            tray::refresh_tray(app);
                        }
                        "stop_all" => {
                            let state = app.state::<AppState>();
                            let profile = state.config.lock().unwrap().active_profile().clone();
                            {
                                let mut running = state.services.lock().unwrap();
                                for (sid, _) in services::SERVICE_ORDER {
                                    if running.contains_key(*sid) {
                                        let _ = services::stop_service(sid, &profile, &mut running);
                                    }
                                }
                            }
                            tray::refresh_tray(app);
                        }
                        "reload_web" => {
                            let state = app.state::<AppState>();
                            let profile = state.config.lock().unwrap().active_profile().clone();
                            {
                                let mut running = state.services.lock().unwrap();
                                if running.contains_key("apache") {
                                    let _ = services::reload_service("apache", &profile, &mut running);
                                } else if running.contains_key("nginx") {
                                    let _ = services::reload_service("nginx", &profile, &mut running);
                                }
                            }
                            tray::refresh_tray(app);
                        }
                        "check_updates" => {
                            if let Some(w) = app.get_webview_window("main") {
                                let _ = w.show();
                                let _ = w.set_focus();
                            }
                            let _ = app.emit("open-updates-modal", ());
                        }
                        "quit" => {
                            let state = app.state::<AppState>();
                            let profile = state.config.lock().unwrap().active_profile().clone();
                            let mut running = state.services.lock().unwrap();
                            let ids: Vec<String> = running.keys().cloned().collect();
                            for sid in ids {
                                let _ = services::stop_service(&sid, &profile, &mut running);
                            }
                            tunnel::stop_all_tunnels(&state.tunnels);
                            app.exit(0);
                        }
                        _ => {}
                    }
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        if let Some(w) = tray.app_handle().get_webview_window("main") {
                            let _ = w.show();
                            let _ = w.set_focus();
                        }
                    }
                })
                .build(app)?;

            spawn_site_watcher(app.handle().clone());

            // Auto-start enabled & installed services on app launch so localhost & sites are ready immediately.
            let auto_start = state.config.lock().unwrap().start_all_on_launch;
            if auto_start {
                let handle = app.handle().clone();
                tauri::async_runtime::spawn(async move {
                    tokio::time::sleep(std::time::Duration::from_millis(350)).await;
                    let state = handle.state::<AppState>();
                    let profile = state.config.lock().unwrap().active_profile().clone();
                    let mut started_any = false;
                    {
                        let mut running = state.services.lock().unwrap();
                        let statuses = services::collect_statuses(&profile, &mut running);
                        for st in statuses {
                            if !st.enabled || !st.installed || st.running {
                                continue;
                            }
                            if services::start_service(&st.id, &profile, &mut running).is_ok() {
                                started_any = true;
                            }
                        }
                    }
                    if started_any {
                        tray::refresh_tray(&handle);
                        let _ = handle.emit("services-auto-started", ());
                    }
                });
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                let minimize = window
                    .state::<AppState>()
                    .config
                    .lock()
                    .unwrap()
                    .minimize_to_tray;
                if minimize {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            get_app_version,
            acknowledge_version,
            check_for_updates,
            get_changelog,
            download_and_install_update,
            get_config,
            save_config,
            set_theme,
            switch_profile,
            create_standalone_profile,
            delete_profile,
            set_active_version,
            link_laragon_folder,
            discover_runtimes,
            get_system_recommendations,
            get_runtime_catalog,
            install_runtime_zip,
            install_runtime_folder,
            import_stack_from_laragon,
            cancel_runtime_install,
            apply_php_recommended,
            regenerate_default_index_php,
            toggle_phpmyadmin,
            set_active_phpmyadmin,
            configure_phpmyadmin_now,
            mark_setup_wizard_done,
            download_runtime,
            get_services_status,
            start_service,
            stop_service,
            reload_service,
            start_all_services,
            stop_all_services,
            open_terminal,
            open_path_in_explorer,
            launch_tool,
            list_sites,
            list_apache_configs,
            read_text_file,
            save_apache_config,
            reset_auto_vhosts,
            update_site_override,
            create_quick_app,
            delete_site,
            sync_sites_hosts_and_ssl,
            get_ssl_status,
            trust_root_ca,
            regenerate_ssl_certs,
            get_hosts_info,
            sync_hosts,
            save_raw_hosts,
            open_hosts_editor,
            get_system_metrics,
            get_active_ports,
            kill_process,
            list_log_sources,
            read_logs,
            clear_log,
            get_php_ini,
            toggle_php_extension,
            save_php_settings,
            save_xdebug_config,
            run_diagnostics,
            scan_php_compat,
            list_bugs,
            create_bug,
            update_bug,
            delete_bug,
            export_bugs_md,
            list_databases,
            list_databases_full,
            create_database,
            drop_database,
            backup_database,
            list_db_backups,
            restore_database,
            open_database_in_client,
            get_tunnel_status,
            install_cloudflared,
            start_tunnel,
            stop_tunnel,
            detect_migration_sources,
            inspect_migration_source,
            execute_migration,
        ])
        .run(tauri::generate_context!())
        .expect("error while running NeoLocalServer");
}
