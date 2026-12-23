use crate::core::bugs::{self, BugTicket, CreateBugInput};
use crate::core::config::AppConfig;
use crate::core::database::{self, BackupFile, DatabaseOverview};
use crate::core::debug::{
    self, CompatReport, DiagnosticCheck, LogEntry, LogSource, PhpIniState,
};
use crate::core::discovery::{self, DiscoveryResult, SystemRecommendations};
use crate::core::hosts::{self, HostsInfo};
use crate::core::mcp;
use crate::core::migration::{
    self, DbTransferReport, MigrationInventory, MigrationProgress, MigrationRequest,
    MigrationSource, MigrationSummary,
};
use crate::core::monitor::{self, ActivePort, SystemMetrics};
use crate::core::runtime_installer::{self, CatalogItem, InstallProgress};
use crate::core::services::{self, ServiceStatus};
use crate::core::sites::{self, ApacheConfigFile, SiteInfo};
use crate::core::ssl::{self, SslStatus};
use crate::core::tray::TrayController;
use crate::core::tunnel::{self, TunnelProgress, TunnelStatus};
use crate::core::updater::{self, ReleaseEntry, UpdateCheckResult, UpdateProgress};
use crate::core::{open_in_explorer, open_url, runtime, CoreState};
use crate::ui::modals;
use crate::ui::pages;
use crate::ui::text_input::{TextInput, TextInputEvent};
use crate::ui::theme::{palette, Palette};
use crate::ui::widgets::{
    animated_icon, brand_icon, btn_accent_soft, icon, icon_btn, indeterminate_bar,
    set_icon_hovered, spinner_canvas, status_dot,
};
use gpui::{
    div, prelude::*, px, rgba, ClipboardItem, Context, Entity, ExternalPaths, FontWeight,
    MouseButton, SharedString, Window,
};
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tray_icon::menu::MenuEvent;
use tray_icon::{MouseButton as TrayMouseButton, MouseButtonState, TrayIconEvent};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page {
    Dashboard,
    Sites,
    Runtimes,
    Databases,
    Monitor,
    Debug,
    Migration,
    Settings,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DebugTab {
    Logs,
    Bugs,
    Diagnostics,
    Compat,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SettingsTab {
    General,
    Appearance,
    Services,
    SslHosts,
    Apache,
    Profiles,
    Mcp,
    About,
}

#[derive(Clone, PartialEq, Debug)]
pub enum TopDropdown {
    Profile { x: f32, y: f32 },
    Php { x: f32, y: f32 },
    ServiceVersion { service_id: String, x: f32, y: f32 },
    SitePhp { site_name: String, x: f32, y: f32 },
}

#[derive(Clone, Debug)]
pub enum ActiveModal {
    StackWizard,
    AddRuntime,
    NewSite,
    Tunnel { site_name: String, domain: String },
    Qr { site_name: String, domain: String, url_http: String, url_https: String },
    Hosts,
    Vhost,
    Updates,
    ConfirmDeleteSite(String),
    ConfirmDeleteDb(String),
    ConfirmDeleteRuntime { category: String, folder_name: String, path: String },
    ConfirmDeleteProfile { id: String, name: String, root_dir: String },
    NewProfile,
    RenameProfile { id: String },
    NewBug,
    TransferDatabases,
    ConfirmShutdown,
}

#[derive(Clone, Debug)]
pub struct ToastItem {
    pub id: u64,
    pub kind: ToastKind,
    pub message: String,
    pub created_at: Instant,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ToastKind {
    Success,
    Error,
    Info,
}

pub struct WorkspaceSnapshot {
    pub config: AppConfig,
    pub discovery: DiscoveryResult,
    pub recs: SystemRecommendations,
    pub services: Vec<ServiceStatus>,
    pub sites: Vec<SiteInfo>,
    pub ssl_status: SslStatus,
    pub tunnel_status: TunnelStatus,
    pub bugs: Vec<BugTicket>,
    pub log_sources: Vec<LogSource>,
    pub migration_sources: Option<Vec<MigrationSource>>,
    pub php_ini: Option<(String, PhpIniState)>,
    pub metrics: Option<SystemMetrics>,
    pub is_initial: bool,
}

#[derive(Clone, Debug)]
pub enum PickTarget {
    MigrationSource,
    SettingsRoot,
    SettingsWww,
    SettingsData,
    NewProfileRoot,
    LocalZip,
    LocalFolder,
}

pub enum BgMsg {
    Toast(ToastKind, String),
    RefreshAll,
    WorkspaceSnapshot(Box<WorkspaceSnapshot>),
    TelemetryTick {
        services: Vec<ServiceStatus>,
        metrics: SystemMetrics,
        tunnel_status: TunnelStatus,
        sites_updated: Option<Vec<SiteInfo>>,
        auto_notice: Option<String>,
    },
    InstallProgress(InstallProgress),
    InstallFinished(Result<String, String>),
    TunnelProgress(TunnelProgress),
    TunnelFinished(Result<String, String>),
    MigrationProgress(MigrationProgress),
    MigrationFinished(Result<MigrationSummary, String>),
    DbTransferProgress(MigrationProgress),
    DbTransferFinished(Result<DbTransferReport, String>),
    UpdateChecked(UpdateCheckResult),
    UpdateProgress(UpdateProgress),
    UpdateDownloadFailed(String),
    DbLoaded(DatabaseOverview, Vec<BackupFile>),
    DiagnosticsLoaded(Vec<DiagnosticCheck>),
    CompatLoaded(Result<CompatReport, String>),
    PortsLoaded(Vec<ActivePort>),
    HostsLoaded(Result<HostsInfo, String>),
    ApacheFilesLoaded(Vec<ApacheConfigFile>, Option<(String, String)>),
    MigrationInventoryLoaded(Result<MigrationInventory, String>),
    LiveCatalogLoaded(Result<(Vec<CatalogItem>, usize), String>),
    McpTestResult(Result<String, String>),
    ActionDone(String),
    ServiceBusyDone(String),
    PathPicked(PickTarget, std::path::PathBuf),
    LogsLoaded(String, Vec<LogEntry>),
    VhostSyntaxTested(Result<String, String>),
    VhostSaved(Result<String, String>),
    ConfigUpdated(AppConfig),
    ModalClose,
    ClearBusy,
    ShutdownReady,
}

pub struct NeoApp {
    pub core: Arc<CoreState>,
    pub bg_queue: Arc<Mutex<Vec<BgMsg>>>,
    pub shared_discovery: Arc<Mutex<DiscoveryResult>>,
    pub refresh_in_flight: Arc<AtomicBool>,
    pub tray: Option<TrayController>,

    // Core snapshots
    pub config: AppConfig,
    pub services: Vec<ServiceStatus>,
    pub discovery: DiscoveryResult,
    pub recs: SystemRecommendations,
    pub catalog: Vec<CatalogItem>,
    pub sites: Vec<SiteInfo>,
    pub ssl_status: SslStatus,
    pub tunnel_status: TunnelStatus,
    pub metrics: Option<SystemMetrics>,
    pub cpu_history: Vec<f32>,
    pub ram_history: Vec<f32>,
    pub active_ports: Vec<ActivePort>,
    pub db_overview: Option<DatabaseOverview>,
    pub db_backups: Vec<BackupFile>,
    pub log_sources: Vec<LogSource>,
    pub log_entries: Vec<LogEntry>,
    pub selected_log_source: String,
    pub log_level_filter: String,
    pub diagnostics: Vec<DiagnosticCheck>,
    pub compat_report: Option<CompatReport>,
    pub compat_site: String,
    pub compat_php: String,
    pub bugs: Vec<BugTicket>,
    pub bug_status_filter: String,
    pub migration_sources: Vec<MigrationSource>,
    pub migration_selected_path: String,
    pub migration_mode: String, // "link" | "copy"
    pub migration_db_mode: String, // "sql_dump" | "raw_copy"
    pub migration_include_runtimes: bool,
    pub migration_include_sites: bool,
    pub migration_include_databases: bool,
    pub migration_include_vhosts: bool,
    pub migration_inventory: Option<MigrationInventory>,
    pub migration_summary: Option<MigrationSummary>,
    pub hosts_info: Option<HostsInfo>,
    pub apache_files: Vec<ApacheConfigFile>,
    pub vhost_selected_path: Option<String>,
    pub vhost_syntax_view: bool,
    pub vhost_syntax_status: Option<(bool, String)>,
    pub update_info: Option<UpdateCheckResult>,
    pub changelog: Vec<ReleaseEntry>,
    pub laragon_detected: Option<String>,
    pub mcp_test_status: Option<(bool, String)>,

    // Live viewport dimensions updated every render for true resize responsiveness
    pub viewport_w: f32,
    pub viewport_h: f32,

    // Navigation & UI toggles
    pub active_page: Page,
    pub sites_view_grid: bool,
    pub runtime_category: String,
    pub php_subtab: String, // "versions" | "config"
    pub selected_php_dir: String,
    pub php_ini: Option<PhpIniState>,
    pub debug_tab: DebugTab,
    pub settings_tab: SettingsTab,
    pub show_optional_services: bool,
    pub open_dropdown: Option<TopDropdown>,
    pub context_menu: Option<(f32, f32)>,
    pub active_modal: Option<ActiveModal>,

    // Wizard / Add Runtime multi-select state
    pub wizard_tab: String, // "laragon" | "online"
    pub wizard_laragon_cats: HashSet<String>,
    pub selected_catalog_ids: HashSet<String>,
    pub catalog_filter: String, // "all" | "php" | "web" | "db" | "tools"
    pub catalog_fetching: bool,
    pub catalog_live_sources: Option<usize>,
    pub add_runtime_tab: String, // "catalog" | "local"
    pub local_install_category: String,

    // New site / bug state
    pub new_site_template: String,
    pub new_bug_severity: String,
    pub new_bug_site: String,

    // Live progress & toasts
    pub anim_phase: f32,
    pub animating_flag: Arc<AtomicBool>,
    pub busy_label: Option<String>,
    pub busy_actions: HashSet<String>,
    pub busy_services: HashSet<String>,
    pub install_progress: Option<InstallProgress>,
    pub tunnel_progress: Option<TunnelProgress>,
    pub migration_progress: Option<MigrationProgress>,
    pub update_progress: Option<UpdateProgress>,
    pub db_transfer_src: String,
    pub db_transfer_dst: String,
    pub db_transfer_running: bool,
    pub db_transfer_progress: Option<MigrationProgress>,
    pub db_transfer_report: Option<Result<DbTransferReport, String>>,
    pub toasts: Vec<ToastItem>,
    next_toast_id: u64,

    // Native GPUI text inputs
    pub site_search_input: Entity<TextInput>,
    pub new_site_name_input: Entity<TextInput>,
    pub ext_search_input: Entity<TextInput>,
    pub new_db_input: Entity<TextInput>,
    pub hosts_editor_input: Entity<TextInput>,
    pub vhost_editor_input: Entity<TextInput>,
    pub vhost_search_input: Entity<TextInput>,
    pub bug_title_input: Entity<TextInput>,
    pub bug_desc_input: Entity<TextInput>,
    pub mig_dest_input: Entity<TextInput>,
    pub mig_name_input: Entity<TextInput>,
    pub set_root_input: Entity<TextInput>,
    pub set_www_input: Entity<TextInput>,
    pub set_data_input: Entity<TextInput>,
    pub set_tpl_input: Entity<TextInput>,
    pub set_dbpass_input: Entity<TextInput>,
    pub new_profile_name_input: Entity<TextInput>,
    pub new_profile_root_input: Entity<TextInput>,
    pub php_mem_input: Entity<TextInput>,
    pub php_upload_input: Entity<TextInput>,
    pub php_post_input: Entity<TextInput>,
    pub php_exec_input: Entity<TextInput>,
    pub local_folder_name_input: Entity<TextInput>,
}

impl NeoApp {
    pub fn new(core: Arc<CoreState>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        // Instant Frame 1 startup (< 25ms): zero filesystem walks, zero subprocess spawns,
        // zero process scans on the main GPUI thread. Live data hydrates asynchronously below.
        let config = core.get_config();
        let p = palette(&config.theme);
        let profile = config.active_profile().clone();

        let discovery = DiscoveryResult::default();
        let recs = SystemRecommendations::default();
        let catalog = runtime_installer::get_runtime_catalog();
        let services = services::placeholder_statuses(&profile);
        let sites: Vec<SiteInfo> = Vec::new();
        let ssl_status = SslStatus {
            ca_trusted: true, // Avoid warning banner flash until background cert check completes
            ..SslStatus::default()
        };
        let tunnel_status = TunnelStatus::default();
        let bugs_list: Vec<BugTicket> = Vec::new();
        let log_sources: Vec<LogSource> = Vec::new();
        let selected_log_source = String::new();
        let log_entries: Vec<LogEntry> = Vec::new();
        let migration_sources: Vec<MigrationSource> = Vec::new();
        let laragon_detected: Option<String> = None;
        let migration_selected_path = String::new();
        let changelog = updater::get_embedded_changelog();
        let selected_php_dir = String::new();
        let php_ini: Option<PhpIniState> = None;
        let tray: Option<TrayController> = None;

        let site_search_input = cx.new(|cx| TextInput::new(cx, "Search projects…", "", p));
        let new_site_name_input = cx.new(|cx| TextInput::new(cx, "e.g. my-store", "", p));
        let ext_search_input = cx.new(|cx| TextInput::new(cx, "Filter PHP extensions…", "", p));
        let new_db_input = cx.new(|cx| TextInput::new(cx, "new_database_name", "", p).monospace());
        let hosts_editor_input =
            cx.new(|cx| TextInput::new(cx, "Windows hosts content…", "", p).multiline(340.));
        let vhost_editor_input =
            cx.new(|cx| TextInput::new(cx, "Apache config content…", "", p).multiline(430.));
        let vhost_search_input = cx.new(|cx| TextInput::new(cx, "Filter vhosts…", "", p));
        let bug_title_input = cx.new(|cx| TextInput::new(cx, "Short bug title…", "", p));
        let bug_desc_input =
            cx.new(|cx| TextInput::new(cx, "Reproduction steps / notes…", "", p).multiline(110.));
        let mig_dest_input =
            cx.new(|cx| TextInput::new(cx, r"C:\NeoLocalServer", r"C:\NeoLocalServer", p).monospace());
        let mig_name_input =
            cx.new(|cx| TextInput::new(cx, "Profile name", "Migrated Stack", p));
        let set_root_input =
            cx.new(|cx| TextInput::new(cx, r"C:\NeoLocalServer", profile.root_dir.clone(), p).monospace());
        let set_www_input = cx.new(|cx| {
            TextInput::new(cx, r"C:\NeoLocalServer\www", profile.document_root.clone(), p)
                .monospace()
        });
        let set_data_input = cx.new(|cx| {
            TextInput::new(cx, r"C:\NeoLocalServer\data", profile.data_dir.clone(), p).monospace()
        });
        let set_tpl_input = cx.new(|cx| {
            TextInput::new(cx, "{name}.test", profile.hostname_template.clone(), p).monospace()
        });
        let set_dbpass_input = cx.new(|cx| {
            TextInput::new(cx, "(empty by default)", profile.db_root_password.clone(), p).password()
        });
        let new_profile_name_input =
            cx.new(|cx| TextInput::new(cx, "e.g. Client Workspace", "", p));
        let new_profile_root_input =
            cx.new(|cx| TextInput::new(cx, r"C:\NeoLocalServer-Client", "", p).monospace());
        let local_folder_name_input =
            cx.new(|cx| TextInput::new(cx, "e.g. php-8.4.5-nts", "", p).monospace());

        let php_mem_input = cx.new(|cx| TextInput::new(cx, "512M", "512M", p).monospace());
        let php_upload_input = cx.new(|cx| TextInput::new(cx, "256M", "256M", p).monospace());
        let php_post_input = cx.new(|cx| TextInput::new(cx, "256M", "256M", p).monospace());
        let php_exec_input = cx.new(|cx| TextInput::new(cx, "300", "300", p).monospace());

        // Subscribe to search inputs so typing filters live immediately
        cx.subscribe(&site_search_input, |_this, _ent, _ev: &TextInputEvent, cx| {
            cx.notify();
        })
        .detach();
        cx.subscribe(&ext_search_input, |_this, _ent, _ev: &TextInputEvent, cx| {
            cx.notify();
        })
        .detach();
        cx.subscribe(&vhost_search_input, |_this, _ent, _ev: &TextInputEvent, cx| {
            cx.notify();
        })
        .detach();

        let initial_modal = None;

        let mut wizard_laragon_cats = HashSet::new();
        for c in ["apache", "php", "mysql", "phpmyadmin", "mailpit", "memcached"] {
            wizard_laragon_cats.insert(c.to_string());
        }
        let mut selected_catalog_ids = HashSet::new();
        for item in &catalog {
            if item.recommended
                && matches!(item.category.as_str(), "apache" | "php" | "mysql" | "phpmyadmin")
            {
                selected_catalog_ids.insert(item.id.clone());
            }
        }

        let wizard_tab = "online".into();
        let compat_site = String::new();
        let compat_php = String::new();
        let new_bug_site = "general".into();

        // Hide-to-tray behavior on window close (removes from Windows Taskbar while keeping tray active)
        let core_close = Arc::clone(&core);
        window.on_window_should_close(cx, move |_window, _cx| {
            let minimize = core_close.config.lock().unwrap().minimize_to_tray;
            if minimize {
                crate::ui::theme::hide_main_window_to_tray();
                false
            } else {
                core_close.shutdown_everything();
                true
            }
        });

        let bg_queue = Arc::new(Mutex::new(Vec::new()));
        let shared_discovery = Arc::new(Mutex::new(DiscoveryResult::default()));
        let refresh_in_flight = Arc::new(AtomicBool::new(false));

        let mut app = Self {
            core,
            bg_queue,
            shared_discovery,
            refresh_in_flight,
            tray,
            config,
            services,
            discovery,
            recs,
            catalog,
            sites,
            ssl_status,
            tunnel_status,
            metrics: None,
            cpu_history: Vec::new(),
            ram_history: Vec::new(),
            active_ports: Vec::new(),
            db_overview: None,
            db_backups: Vec::new(),
            log_sources,
            log_entries,
            selected_log_source,
            log_level_filter: "all".into(),
            diagnostics: Vec::new(),
            compat_report: None,
            compat_site,
            compat_php,
            bugs: bugs_list,
            bug_status_filter: "all".into(),
            migration_sources,
            migration_selected_path,
            migration_mode: "link".into(),
            migration_db_mode: "sql_dump".into(),
            migration_include_runtimes: true,
            migration_include_sites: true,
            migration_include_databases: true,
            migration_include_vhosts: true,
            migration_inventory: None,
            migration_summary: None,
            hosts_info: None,
            apache_files: Vec::new(),
            vhost_selected_path: None,
            vhost_syntax_view: false,
            vhost_syntax_status: None,
            update_info: None,
            changelog,
            laragon_detected,
            mcp_test_status: None,
            viewport_w: 1260.0,
            viewport_h: 800.0,
            active_page: Page::Dashboard,
            sites_view_grid: false,
            runtime_category: "apache".into(),
            php_subtab: "versions".into(),
            selected_php_dir,
            php_ini,
            debug_tab: DebugTab::Logs,
            settings_tab: SettingsTab::General,
            show_optional_services: false,
            open_dropdown: None,
            context_menu: None,
            active_modal: initial_modal,
            wizard_tab,
            wizard_laragon_cats,
            selected_catalog_ids,
            catalog_filter: "all".into(),
            catalog_fetching: false,
            catalog_live_sources: None,
            add_runtime_tab: "catalog".into(),
            local_install_category: "php".into(),
            new_site_template: "php".into(),
            new_bug_severity: "medium".into(),
            new_bug_site,
            anim_phase: 0.0,
            animating_flag: Arc::new(AtomicBool::new(false)),
            busy_label: None,
            busy_actions: HashSet::new(),
            busy_services: HashSet::new(),
            install_progress: None,
            tunnel_progress: None,
            migration_progress: None,
            update_progress: None,
            db_transfer_src: String::new(),
            db_transfer_dst: String::new(),
            db_transfer_running: false,
            db_transfer_progress: None,
            db_transfer_report: None,
            toasts: Vec::new(),
            next_toast_id: 1,
            site_search_input,
            new_site_name_input,
            ext_search_input,
            new_db_input,
            hosts_editor_input,
            vhost_editor_input,
            vhost_search_input,
            bug_title_input,
            bug_desc_input,
            mig_dest_input,
            mig_name_input,
            set_root_input,
            set_www_input,
            set_data_input,
            set_tpl_input,
            set_dbpass_input,
            new_profile_name_input,
            new_profile_root_input,
            php_mem_input,
            php_upload_input,
            php_post_input,
            php_exec_input,
            local_folder_name_input,
        };

        // Kick off non-blocking workspace hydration immediately after Frame 1
        app.spawn_workspace_snapshot(true);

        // Trigger initial background update check (if enabled)
        if app.config.auto_check_updates {
            app.check_updates_async(false);
        }

        // Start 100ms UI queue/tray poller and fully off-main-thread 2s telemetry worker
        app.start_timers(window, cx);
        app
    }

    pub fn palette(&self) -> Palette {
        palette(&self.config.theme)
    }

    pub fn sync_input_palettes(&self, cx: &mut Context<Self>) {
        let p = self.palette();
        let inputs = [
            &self.site_search_input,
            &self.new_site_name_input,
            &self.ext_search_input,
            &self.new_db_input,
            &self.hosts_editor_input,
            &self.vhost_editor_input,
            &self.vhost_search_input,
            &self.bug_title_input,
            &self.bug_desc_input,
            &self.mig_dest_input,
            &self.mig_name_input,
            &self.set_root_input,
            &self.set_www_input,
            &self.set_data_input,
            &self.set_tpl_input,
            &self.set_dbpass_input,
            &self.new_profile_name_input,
            &self.new_profile_root_input,
            &self.php_mem_input,
            &self.php_upload_input,
            &self.php_post_input,
            &self.php_exec_input,
            &self.local_folder_name_input,
        ];
        for inp in inputs {
            inp.update(cx, |i, cx| {
                i.set_palette(p);
                cx.notify();
            });
        }
    }

    pub fn push_toast(&mut self, kind: ToastKind, message: impl Into<String>, cx: &mut Context<Self>) {
        let id = self.next_toast_id;
        self.next_toast_id += 1;
        self.toasts.push(ToastItem {
            id,
            kind,
            message: message.into(),
            created_at: Instant::now(),
        });
        if self.toasts.len() > 4 {
            self.toasts.remove(0);
        }
        cx.notify();
    }

    pub fn copy_text(&mut self, text: String, label: &str, cx: &mut Context<Self>) {
        cx.write_to_clipboard(ClipboardItem::new_string(text));
        self.push_toast(ToastKind::Info, format!("Copied {label}"), cx);
    }

    pub fn sidebar_width(&self) -> f32 {
        if self.viewport_w < 1040.0 {
            188.0
        } else {
            220.0
        }
    }

    pub fn content_width(&self) -> f32 {
        let pad = if self.viewport_w < 1020.0 { 28.0 } else { 44.0 };
        (self.viewport_w - self.sidebar_width() - pad).max(320.0)
    }

    pub fn is_animating(&self) -> bool {
        self.busy_label.is_some()
            || !self.busy_actions.is_empty()
            || !self.busy_services.is_empty()
            || self.migration_progress.is_some()
            || self.install_progress.is_some()
            || self.tunnel_progress.is_some()
            || self.update_progress.is_some()
            || self.db_transfer_running
            || self.catalog_fetching
    }

    pub fn test_mcp_async(&mut self, cx: &mut Context<Self>) {
        self.busy_actions.insert("mcp_test".into());
        self.mcp_test_status = Some((true, "Running live stdio MCP handshake…".into()));
        cx.notify();
        let q = Arc::clone(&self.bg_queue);
        std::thread::spawn(move || {
            let res = mcp::run_mcp_self_test();
            let mut lock = q.lock().unwrap();
            lock.push(BgMsg::ActionDone("mcp_test".into()));
            lock.push(BgMsg::McpTestResult(res));
        });
    }

    /// Non-blocking workspace refresh: updates config & palettes immediately on UI thread,
    /// then runs filesystem discovery, TCP/process status, site scanning, and SSL checks on a worker thread.
    pub fn refresh_all(&mut self, cx: &mut Context<Self>) {
        self.config = self.core.get_config();
        let profile = self.config.active_profile().clone();
        self.set_root_input.update(cx, |i, cx| i.set_value(profile.root_dir.clone(), cx));
        self.set_www_input.update(cx, |i, cx| i.set_value(profile.document_root.clone(), cx));
        self.set_data_input.update(cx, |i, cx| i.set_value(profile.data_dir.clone(), cx));
        self.set_tpl_input.update(cx, |i, cx| i.set_value(profile.hostname_template.clone(), cx));
        self.set_dbpass_input.update(cx, |i, cx| i.set_value(profile.db_root_password.clone(), cx));
        self.sync_input_palettes(cx);
        cx.notify();
        self.spawn_workspace_snapshot(false);
    }

    fn spawn_workspace_snapshot(&self, is_initial: bool) {
        if !is_initial
            && self
                .refresh_in_flight
                .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
                .is_err()
        {
            return;
        }
        let core = Arc::clone(&self.core);
        let q = Arc::clone(&self.bg_queue);
        let shared_disc = Arc::clone(&self.shared_discovery);
        let in_flight = Arc::clone(&self.refresh_in_flight);
        let prev_php_dir = self.selected_php_dir.clone();

        std::thread::spawn(move || {
            if is_initial {
                core.finish_background_init();
            }
            let config = core.get_config();
            let profile = config.active_profile().clone();
            let discovery = discovery::discover_all_with_pma(
                Path::new(&profile.root_dir),
                &profile.active_versions,
                &profile.active_phpmyadmin,
            );
            *shared_disc.lock().unwrap() = discovery.clone();

            let recs = discovery::get_system_recommendations(&profile);
            let services = {
                let mut running = core.services.lock().unwrap();
                let mut sys = core.sys.lock().unwrap();
                services::collect_statuses_fast(&profile, &mut running, &discovery, &mut sys)
            };
            let tracked: Vec<(String, Option<u32>, u64)> = services
                .iter()
                .map(|s| (s.id.clone(), s.pid, s.uptime_secs))
                .collect();
            let metrics = Some({
                let mut sys = core.sys.lock().unwrap();
                monitor::collect_system_metrics(&mut sys, &profile, &tracked)
            });
            let sites = sites::scan_sites(&profile);
            let ssl_status = ssl::get_ssl_status(&profile.resolved_ssl_dir());
            let tunnel_status =
                tunnel::collect_tunnel_status(Path::new(&profile.root_dir), &core.tunnels);
            let bugs = bugs::load_bugs_from(&bugs::bugs_file_path());
            let log_sources = debug::list_log_sources(&profile);
            let migration_sources = if is_initial {
                Some(migration::detect_migration_sources())
            } else {
                None
            };

            let target_php = if !prev_php_dir.is_empty()
                && discovery.php.iter().any(|r| r.path == prev_php_dir)
            {
                prev_php_dir
            } else {
                discovery
                    .php
                    .iter()
                    .find(|r| r.is_active)
                    .or_else(|| discovery.php.last())
                    .map(|r| r.path.clone())
                    .unwrap_or_default()
            };
            let php_ini = if !target_php.is_empty() {
                debug::read_php_ini_state(Path::new(&target_php))
                    .ok()
                    .map(|ini| (target_php, ini))
            } else {
                None
            };

            in_flight.store(false, Ordering::SeqCst);
            q.lock().unwrap().push(BgMsg::WorkspaceSnapshot(Box::new(
                WorkspaceSnapshot {
                    config,
                    discovery,
                    recs,
                    services,
                    sites,
                    ssl_status,
                    tunnel_status,
                    bugs,
                    log_sources,
                    migration_sources,
                    php_ini,
                    metrics,
                    is_initial,
                },
            )));
        });
    }

    fn apply_workspace_snapshot(&mut self, snap: WorkspaceSnapshot, cx: &mut Context<Self>) {
        self.config = snap.config;
        let profile = self.config.active_profile().clone();
        self.discovery = snap.discovery;
        let disc_ref = &self.discovery;
        let catalog_ref = &self.catalog;
        self.selected_catalog_ids.retain(|id| {
            catalog_ref
                .iter()
                .find(|c| &c.id == id)
                .map(|c| !Self::catalog_item_installed_in(disc_ref, c))
                .unwrap_or(false)
        });
        self.recs = snap.recs;
        self.services = snap.services;
        self.sites = snap.sites;
        self.ssl_status = snap.ssl_status;
        self.tunnel_status = snap.tunnel_status;
        self.bugs = snap.bugs;
        self.log_sources = snap.log_sources;
        if self.selected_log_source.is_empty() {
            self.selected_log_source = self
                .log_sources
                .iter()
                .find(|s| s.exists)
                .or_else(|| self.log_sources.first())
                .map(|s| s.id.clone())
                .unwrap_or_default();
        }
        if let Some(m) = snap.metrics {
            self.cpu_history.push(m.cpu_percent);
            if self.cpu_history.len() > 48 {
                self.cpu_history.remove(0);
            }
            self.ram_history.push(m.memory_percent);
            if self.ram_history.len() > 48 {
                self.ram_history.remove(0);
            }
            self.metrics = Some(m);
        }
        if let Some(ms) = snap.migration_sources {
            self.laragon_detected = ms
                .iter()
                .find(|s| s.kind == "laragon")
                .map(|s| s.path.clone());
            if self.migration_selected_path.is_empty() {
                self.migration_selected_path =
                    ms.first().map(|s| s.path.clone()).unwrap_or_default();
            }
            if self.laragon_detected.is_some() {
                self.wizard_tab = "laragon".into();
            }
            self.migration_sources = ms;
        }
        if let Some((php_dir, ini)) = snap.php_ini {
            self.selected_php_dir = php_dir;
            let get = |k: &str, d: &str| ini.settings.get(k).cloned().unwrap_or_else(|| d.into());
            let m = get("memory_limit", "512M");
            let u = get("upload_max_filesize", "256M");
            let po = get("post_max_size", "256M");
            let ex = get("max_execution_time", "300");
            self.php_mem_input.update(cx, |i, cx| i.set_value(m, cx));
            self.php_upload_input.update(cx, |i, cx| i.set_value(u, cx));
            self.php_post_input.update(cx, |i, cx| i.set_value(po, cx));
            self.php_exec_input.update(cx, |i, cx| i.set_value(ex, cx));
            self.php_ini = Some(ini);
        }
        if self.compat_site.is_empty() {
            self.compat_site = self.sites.first().map(|s| s.name.clone()).unwrap_or_default();
        }
        if self.compat_php.is_empty() {
            self.compat_php = self
                .discovery
                .php
                .last()
                .map(|r| r.folder_name.clone())
                .unwrap_or_default();
        }
        if self.new_bug_site == "general" {
            if let Some(first) = self.sites.first() {
                self.new_bug_site = first.name.clone();
            }
        }
        if snap.is_initial {
            let has_core_stack = !self.discovery.php.is_empty()
                && !self.discovery.mysql.is_empty()
                && (!self.discovery.apache.is_empty() || !self.discovery.nginx.is_empty());
            if !self.config.setup_wizard_completed && !has_core_stack && self.active_modal.is_none()
            {
                self.active_modal = Some(ActiveModal::StackWizard);
            }
            if self.tray.is_none() {
                self.tray = TrayController::create(
                    &profile,
                    &self.services,
                    &self.sites,
                    &self.discovery.php,
                )
                .ok();
            }
        }
        if let Some(ref mut tray) = self.tray {
            tray.refresh_if_changed(
                &profile,
                &self.services,
                &self.sites,
                &self.discovery.php,
                false,
            );
        }
        self.set_root_input.update(cx, |i, cx| i.set_value(profile.root_dir.clone(), cx));
        self.set_www_input.update(cx, |i, cx| i.set_value(profile.document_root.clone(), cx));
        self.set_data_input.update(cx, |i, cx| i.set_value(profile.data_dir.clone(), cx));
        self.set_tpl_input.update(cx, |i, cx| i.set_value(profile.hostname_template.clone(), cx));
        self.set_dbpass_input.update(cx, |i, cx| i.set_value(profile.db_root_password.clone(), cx));
        self.sync_input_palettes(cx);
        cx.notify();
    }

    pub fn reload_php_ini(&mut self, cx: &mut Context<Self>) {
        if self.selected_php_dir.is_empty() {
            self.php_ini = None;
            return;
        }
        self.php_ini = debug::read_php_ini_state(Path::new(&self.selected_php_dir)).ok();
        if let Some(ref ini) = self.php_ini {
            let get = |k: &str, d: &str| ini.settings.get(k).cloned().unwrap_or_else(|| d.into());
            let m = get("memory_limit", "512M");
            let u = get("upload_max_filesize", "256M");
            let po = get("post_max_size", "256M");
            let ex = get("max_execution_time", "300");
            self.php_mem_input.update(cx, |i, cx| i.set_value(m, cx));
            self.php_upload_input.update(cx, |i, cx| i.set_value(u, cx));
            self.php_post_input.update(cx, |i, cx| i.set_value(po, cx));
            self.php_exec_input.update(cx, |i, cx| i.set_value(ex, cx));
        }
    }

    pub fn install_ioncube_async(
        &mut self,
        php_dir: String,
        version: String,
        thread_safe: bool,
        cx: &mut Context<Self>,
    ) {
        if self.busy_actions.contains("ioncube") {
            return;
        }
        self.busy_actions.insert("ioncube".into());
        self.busy_label = Some(format!("Installing ionCube for PHP {version}…"));
        self.animating_flag.store(true, Ordering::Relaxed);
        cx.notify();
        let core = Arc::clone(&self.core);
        let q = Arc::clone(&self.bg_queue);
        runtime().spawn(async move {
            let res =
                runtime_installer::install_ioncube_for_php(Path::new(&php_dir), &version, thread_safe)
                    .await;
            let mut lock = q.lock().unwrap();
            lock.push(BgMsg::ActionDone("ioncube".into()));
            lock.push(BgMsg::ClearBusy);
            match res {
                Ok(msg) => {
                    let _ = core.reload_running_web_server();
                    lock.push(BgMsg::Toast(ToastKind::Success, msg));
                    lock.push(BgMsg::RefreshAll);
                }
                Err(e) => lock.push(BgMsg::Toast(ToastKind::Error, e)),
            }
        });
    }

    pub fn install_xdebug_async(
        &mut self,
        php_dir: String,
        version: String,
        thread_safe: bool,
        cx: &mut Context<Self>,
    ) {
        if self.busy_actions.contains("xdebug") {
            return;
        }
        self.busy_actions.insert("xdebug".into());
        self.busy_label = Some(format!("Installing Xdebug for PHP {version}…"));
        self.animating_flag.store(true, Ordering::Relaxed);
        cx.notify();
        let core = Arc::clone(&self.core);
        let q = Arc::clone(&self.bg_queue);
        runtime().spawn(async move {
            let res =
                runtime_installer::install_xdebug_for_php(Path::new(&php_dir), &version, thread_safe)
                    .await;
            let mut lock = q.lock().unwrap();
            lock.push(BgMsg::ActionDone("xdebug".into()));
            lock.push(BgMsg::ClearBusy);
            match res {
                Ok(msg) => {
                    let _ = core.reload_running_web_server();
                    lock.push(BgMsg::Toast(ToastKind::Success, msg));
                    lock.push(BgMsg::RefreshAll);
                }
                Err(e) => lock.push(BgMsg::Toast(ToastKind::Error, e)),
            }
        });
    }

    pub fn navigate(&mut self, page: Page, cx: &mut Context<Self>) {
        self.active_page = page;
        self.open_dropdown = None;
        self.context_menu = None;
        match page {
            Page::Databases => self.load_databases_async(),
            Page::Monitor => self.load_ports_async(),
            Page::Debug => {
                self.reload_logs(cx);
                if self.diagnostics.is_empty() {
                    self.run_diagnostics_async();
                }
            }
            Page::Migration => {
                self.migration_sources = migration::detect_migration_sources();
                if self.migration_inventory.is_none() && !self.migration_selected_path.is_empty() {
                    let p = self.migration_selected_path.clone();
                    self.inspect_migration_async(p);
                }
            }
            Page::Settings => {
                if self.hosts_info.is_none() {
                    self.load_hosts_async();
                }
                if self.apache_files.is_empty() {
                    self.load_apache_files_async(None);
                }
            }
            _ => {}
        }
        cx.notify();
    }

    fn start_timers(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // Fast 120ms poller for background messages, toasts expiry, and system tray events.
        // Never break on transient `update_in` re-entrancy errors (e.g. while a native Windows
        // FileDialog is open); only exit once the `NeoApp` entity is actually dropped.
        cx.spawn_in(window, async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(120))
                    .await;
                if this.upgrade().is_none() {
                    break;
                }
                let _ = this.update_in(cx, |app, window, cx| {
                    if app.config.hide_on_minimize {
                        crate::ui::theme::hide_if_minimized_to_tray();
                    }
                    app.drain_bg_messages(cx);
                    app.poll_tray_events(window, cx);
                    // Expire toasts after 5.5s
                    let before = app.toasts.len();
                    app.toasts
                        .retain(|t| t.created_at.elapsed() < Duration::from_millis(5500));
                    if app.toasts.len() != before {
                        cx.notify();
                    }
                });
            }
        })
        .detach();

        // Apply theme colors to the native Windows titlebar once the HWND is registered.
        let init_theme = self.config.theme.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(120));
            crate::ui::theme::apply_windows_titlebar_theme(&init_theme);
        });

        // Zero-idle-CPU animation ticker: uses a lock-free AtomicBool (NEVER `read_with`!)
        // so it can never panic with `RefCell already mutably borrowed` during Win32/COM calls.
        let anim_flag = Arc::clone(&self.animating_flag);
        cx.spawn_in(window, async move |this, cx| {
            loop {
                let active = anim_flag.load(Ordering::Relaxed);
                cx.background_executor()
                    .timer(Duration::from_millis(if active { 33 } else { 180 }))
                    .await;
                if this.upgrade().is_none() {
                    break;
                }
                if active {
                    let _ = this.update_in(cx, |app, _window, cx| {
                        let still = app.is_animating();
                        app.animating_flag.store(still, Ordering::Relaxed);
                        if still {
                            app.anim_phase = (app.anim_phase + 0.045) % 1.0;
                            cx.notify();
                        }
                    });
                }
            }
        })
        .detach();

        // Fully off-main-thread 2.0s telemetry & service heartbeat worker:
        // zero syscalls, TCP queries, or process scans ever touch the GPUI UI thread!
        let core_hb = Arc::clone(&self.core);
        let q_hb = Arc::clone(&self.bg_queue);
        let disc_hb = Arc::clone(&self.shared_discovery);
        std::thread::spawn(move || loop {
            std::thread::sleep(Duration::from_millis(2000));
            let profile = core_hb.active_profile();
            let disc_snap = disc_hb.lock().unwrap().clone();
            let statuses = {
                let Ok(mut running) = core_hb.services.try_lock() else {
                    continue;
                };
                let Ok(mut sys) = core_hb.sys.try_lock() else {
                    continue;
                };
                services::collect_statuses_fast(&profile, &mut running, &disc_snap, &mut sys)
            };
            let tracked: Vec<(String, Option<u32>, u64)> = statuses
                .iter()
                .map(|s| (s.id.clone(), s.pid, s.uptime_secs))
                .collect();
            let metrics = {
                let mut sys = core_hb.sys.lock().unwrap();
                monitor::collect_system_metrics(&mut sys, &profile, &tracked)
            };
            let tunnel_status =
                tunnel::collect_tunnel_status(Path::new(&profile.root_dir), &core_hb.tunnels);
            let auto_notice = core_hb.auto_sync_notice.lock().unwrap().take();
            let sites_updated = if auto_notice.is_some() {
                Some(sites::scan_sites(&profile))
            } else {
                None
            };
            q_hb.lock().unwrap().push(BgMsg::TelemetryTick {
                services: statuses,
                metrics,
                tunnel_status,
                sites_updated,
                auto_notice,
            });
        });
    }

    fn drain_bg_messages(&mut self, cx: &mut Context<Self>) {
        let msgs: Vec<BgMsg> = {
            let mut q = self.bg_queue.lock().unwrap();
            std::mem::take(&mut *q)
        };
        if msgs.is_empty() {
            return;
        }
        for msg in msgs {
            match msg {
                BgMsg::Toast(k, m) => self.push_toast(k, m, cx),
                BgMsg::RefreshAll => self.refresh_all(cx),
                BgMsg::WorkspaceSnapshot(snap) => self.apply_workspace_snapshot(*snap, cx),
                BgMsg::TelemetryTick {
                    services,
                    metrics,
                    tunnel_status,
                    sites_updated,
                    auto_notice,
                } => {
                    self.services = services;
                    self.cpu_history.push(metrics.cpu_percent);
                    if self.cpu_history.len() > 48 {
                        self.cpu_history.remove(0);
                    }
                    self.ram_history.push(metrics.memory_percent);
                    if self.ram_history.len() > 48 {
                        self.ram_history.remove(0);
                    }
                    self.metrics = Some(metrics);
                    self.tunnel_status = tunnel_status;
                    if let Some(new_sites) = sites_updated {
                        self.sites = new_sites;
                    }
                    if let Some(notice) = auto_notice {
                        self.push_toast(ToastKind::Info, notice, cx);
                    }
                    if let Some(ref mut tray) = self.tray {
                        let profile = self.config.active_profile();
                        tray.refresh_if_changed(
                            profile,
                            &self.services,
                            &self.sites,
                            &self.discovery.php,
                            false,
                        );
                    }
                    cx.notify();
                }
                BgMsg::InstallProgress(p) => {
                    self.install_progress = Some(p);
                    cx.notify();
                }
                BgMsg::InstallFinished(res) => {
                    self.busy_label = None;
                    self.install_progress = None;
                    match res {
                        Ok(m) => {
                            self.push_toast(ToastKind::Success, m, cx);
                            if matches!(
                                self.active_modal,
                                Some(ActiveModal::StackWizard) | Some(ActiveModal::AddRuntime)
                            ) {
                                self.active_modal = None;
                            }
                        }
                        Err(e) => self.push_toast(ToastKind::Error, e, cx),
                    }
                    self.refresh_all(cx);
                }
                BgMsg::TunnelProgress(p) => {
                    self.tunnel_progress = Some(p);
                    cx.notify();
                }
                BgMsg::TunnelFinished(res) => {
                    self.busy_label = None;
                    self.tunnel_progress = None;
                    // Refresh tunnel_status synchronously (fast in-memory map + cached cloudflared path)
                    // so an open Public Tunnel modal flips to the live URL & QR code immediately.
                    let root = self.config.active_profile().root_dir.clone();
                    self.tunnel_status =
                        tunnel::collect_tunnel_status(Path::new(&root), &self.core.tunnels);
                    match res {
                        Ok(m) => self.push_toast(ToastKind::Success, m, cx),
                        Err(e) => self.push_toast(ToastKind::Error, e, cx),
                    }
                    self.refresh_all(cx);
                }
                BgMsg::MigrationProgress(p) => {
                    self.migration_progress = Some(p);
                    cx.notify();
                }
                BgMsg::MigrationFinished(res) => {
                    self.busy_label = None;
                    self.busy_actions.remove("migrate");
                    self.migration_progress = None;
                    match res {
                        Ok(s) => {
                            self.migration_summary = Some(s);
                            self.push_toast(
                                ToastKind::Success,
                                "Migration complete — new workspace activated & services refreshed.",
                                cx,
                            );
                            self.refresh_all(cx);
                        }
                        Err(e) => self.push_toast(ToastKind::Error, e, cx),
                    }
                }
                BgMsg::DbTransferProgress(p) => {
                    self.db_transfer_progress = Some(p);
                    cx.notify();
                }
                BgMsg::DbTransferFinished(res) => {
                    self.db_transfer_running = false;
                    self.busy_label = None;
                    match &res {
                        Ok(rep) => {
                            self.push_toast(
                                ToastKind::Success,
                                format!(
                                    "Transferred {}/{} DB(s) to {} & activated.",
                                    rep.imported_count, rep.total_count, rep.dst_folder
                                ),
                                cx,
                            );
                            self.refresh_all(cx);
                        }
                        Err(e) => self.push_toast(ToastKind::Error, e.clone(), cx),
                    }
                    self.db_transfer_report = Some(res);
                    cx.notify();
                }
                BgMsg::UpdateChecked(info) => {
                    self.busy_label = None;
                    self.busy_actions.remove("check_updates");
                    self.update_info = Some(info);
                    cx.notify();
                }
                BgMsg::UpdateProgress(p) => {
                    self.update_progress = Some(p);
                    cx.notify();
                }
                BgMsg::UpdateDownloadFailed(e) => {
                    self.busy_label = None;
                    self.update_progress = None;
                    self.push_toast(ToastKind::Error, e, cx);
                }
                BgMsg::DbLoaded(ov, backups) => {
                    self.busy_label = None;
                    self.busy_actions.remove("load_dbs");
                    self.db_overview = Some(ov);
                    self.db_backups = backups;
                    cx.notify();
                }
                BgMsg::DiagnosticsLoaded(list) => {
                    self.busy_label = None;
                    self.diagnostics = list;
                    cx.notify();
                }
                BgMsg::CompatLoaded(res) => {
                    self.busy_label = None;
                    match res {
                        Ok(rep) => self.compat_report = Some(rep),
                        Err(e) => self.push_toast(ToastKind::Error, e, cx),
                    }
                    cx.notify();
                }
                BgMsg::PortsLoaded(ports) => {
                    self.active_ports = ports;
                    cx.notify();
                }
                BgMsg::HostsLoaded(res) => match res {
                    Ok(info) => {
                        let raw = info.raw_content.clone();
                        self.hosts_info = Some(info);
                        self.hosts_editor_input.update(cx, |i, cx| i.set_value(raw, cx));
                        cx.notify();
                    }
                    Err(e) => self.push_toast(ToastKind::Error, e, cx),
                },
                BgMsg::ApacheFilesLoaded(files, selected) => {
                    self.apache_files = files;
                    if let Some((path, content)) = selected {
                        self.vhost_selected_path = Some(path);
                        self.vhost_editor_input
                            .update(cx, |i, cx| i.set_value(content, cx));
                    }
                    cx.notify();
                }
                BgMsg::MigrationInventoryLoaded(res) => {
                    self.busy_label = None;
                    self.busy_actions.remove("inspect_mig");
                    match res {
                        Ok(inv) => self.migration_inventory = Some(inv),
                        Err(e) => self.push_toast(ToastKind::Error, e, cx),
                    }
                    cx.notify();
                }
                BgMsg::LiveCatalogLoaded(res) => {
                    self.catalog_fetching = false;
                    match res {
                        Ok((items, sources)) => {
                            let count = items.len();
                            self.catalog = items;
                            self.catalog_live_sources = Some(sources);
                            // Keep only selections that still exist & aren't already installed
                            let disc_ref = &self.discovery;
                            let cat_ref = &self.catalog;
                            self.selected_catalog_ids.retain(|id| {
                                cat_ref
                                    .iter()
                                    .find(|c| &c.id == id)
                                    .map(|c| !Self::catalog_item_installed_in(disc_ref, c))
                                    .unwrap_or(false)
                            });
                            self.push_toast(
                                ToastKind::Success,
                                format!("Loaded {count} latest builds from {sources} official server(s)."),
                                cx,
                            );
                        }
                        Err(e) => self.push_toast(ToastKind::Error, e, cx),
                    }
                    cx.notify();
                }
                BgMsg::McpTestResult(res) => {
                    match res {
                        Ok(msg) => {
                            self.mcp_test_status = Some((true, msg.clone()));
                            self.push_toast(ToastKind::Success, msg, cx);
                        }
                        Err(e) => {
                            self.mcp_test_status = Some((false, e.clone()));
                            self.push_toast(ToastKind::Error, e, cx);
                        }
                    }
                    cx.notify();
                }
                BgMsg::ActionDone(key) => {
                    self.busy_actions.remove(&key);
                    cx.notify();
                }
                BgMsg::ServiceBusyDone(sid) => {
                    self.busy_services.remove(&sid);
                    cx.notify();
                }
                BgMsg::PathPicked(target, path) => {
                    match target {
                        PickTarget::MigrationSource => {
                            let s = path.to_string_lossy().into_owned();
                            self.migration_selected_path = s.clone();
                            self.busy_actions.insert("inspect_mig".into());
                            self.inspect_migration_async(s);
                            cx.notify();
                        }
                        PickTarget::SettingsRoot => {
                            let s = path.to_string_lossy().into_owned();
                            self.set_root_input.update(cx, |i, cx| i.set_value(s, cx));
                        }
                        PickTarget::SettingsWww => {
                            let s = path.to_string_lossy().into_owned();
                            self.set_www_input.update(cx, |i, cx| i.set_value(s, cx));
                        }
                        PickTarget::SettingsData => {
                            let s = path.to_string_lossy().into_owned();
                            self.set_data_input.update(cx, |i, cx| i.set_value(s, cx));
                        }
                        PickTarget::NewProfileRoot => {
                            let s = path.to_string_lossy().into_owned();
                            self.new_profile_root_input.update(cx, |i, cx| i.set_value(s, cx));
                        }
                        PickTarget::LocalZip => {
                            let custom = self
                                .local_folder_name_input
                                .read(cx)
                                .value()
                                .trim()
                                .to_string();
                            let folder_opt = if custom.is_empty() { None } else { Some(custom) };
                            let cat = self.local_install_category.clone();
                            self.install_zip_async(path, Some(cat), folder_opt, cx);
                        }
                        PickTarget::LocalFolder => {
                            let custom = self
                                .local_folder_name_input
                                .read(cx)
                                .value()
                                .trim()
                                .to_string();
                            let folder_opt = if custom.is_empty() { None } else { Some(custom) };
                            let cat = self.local_install_category.clone();
                            self.install_folder_async(path, cat, folder_opt, cx);
                        }
                    }
                }
                BgMsg::LogsLoaded(src, entries) => {
                    self.busy_actions.remove("logs_load");
                    if self.selected_log_source == src {
                        self.log_entries = entries;
                    }
                    cx.notify();
                }
                BgMsg::VhostSyntaxTested(res) => {
                    self.busy_actions.remove("vhost_test");
                    match res {
                        Ok(out) => {
                            self.vhost_syntax_status = Some((true, out));
                            self.push_toast(
                                ToastKind::Success,
                                "Apache config syntax OK (httpd -t).",
                                cx,
                            );
                        }
                        Err(err) => {
                            self.vhost_syntax_status = Some((false, err.clone()));
                            self.push_toast(ToastKind::Error, err, cx);
                        }
                    }
                    cx.notify();
                }
                BgMsg::VhostSaved(res) => {
                    self.busy_actions.remove("vhost_save");
                    match res {
                        Ok(m) => {
                            self.vhost_syntax_status = Some((true, "Syntax OK".into()));
                            self.push_toast(ToastKind::Success, m, cx);
                            self.reload_web_async(cx);
                        }
                        Err(e) => {
                            self.vhost_syntax_status = Some((false, e.clone()));
                            self.push_toast(ToastKind::Error, e, cx);
                        }
                    }
                    cx.notify();
                }
                BgMsg::ConfigUpdated(cfg) => {
                    self.config = cfg;
                    cx.notify();
                }
                BgMsg::ModalClose => {
                    self.active_modal = None;
                    cx.notify();
                }
                BgMsg::ClearBusy => {
                    self.busy_label = None;
                    cx.notify();
                }
                BgMsg::ShutdownReady => {
                    self.tray = None;
                    cx.quit();
                }
            }
        }
        self.animating_flag.store(self.is_animating(), Ordering::Relaxed);
    }

    fn poll_tray_events(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        while let Ok(ev) = TrayIconEvent::receiver().try_recv() {
            if let TrayIconEvent::Click {
                button: TrayMouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = ev
            {
                crate::ui::theme::show_main_window_from_tray();
                window.activate_window();
            }
        }
        while let Ok(ev) = MenuEvent::receiver().try_recv() {
            let id = ev.id.0.as_str();
            if let Some(url) = id.strip_prefix("site::") {
                open_url(url);
                continue;
            }
            if let Some(svc_id) = id.strip_prefix("svc::") {
                self.toggle_service_async(svc_id.to_string(), cx);
                continue;
            }
            if let Some(php_folder) = id.strip_prefix("php::") {
                self.switch_runtime_version_async("php".into(), php_folder.to_string(), cx);
                continue;
            }
            if let Some(tool) = id.strip_prefix("tool::") {
                let profile = self.core.active_profile();
                match tool {
                    "localhost" => open_url(&self.core.localhost_url()),
                    "terminal" => {
                        let _ = services::open_terminal_with_env(&profile, None);
                    }
                    "www" => {
                        let _ = open_in_explorer(&profile.document_root);
                    }
                    "root" => {
                        let _ = open_in_explorer(&profile.root_dir);
                    }
                    "hosts" => {
                        let _ = hosts::open_hosts_in_editor(Path::new(&profile.root_dir));
                    }
                    "phpmyadmin" => {
                        if !self.is_phpmyadmin_ready() {
                            crate::ui::theme::show_main_window_from_tray();
                            window.activate_window();
                        }
                        self.open_or_prompt_phpmyadmin(None, cx);
                    }
                    "mailpit" => {
                        let ui = profile
                            .services
                            .get("mailpit")
                            .and_then(|s| s.ui_port)
                            .unwrap_or(8025);
                        open_url(&format!("http://localhost:{ui}"));
                    }
                    "sync" => self.sync_sites_ssl_hosts_async(cx),
                    _ => {}
                }
                continue;
            }
            match id {
                "open" => {
                    crate::ui::theme::show_main_window_from_tray();
                    window.activate_window();
                }
                "start_all" => self.start_all_async(cx),
                "stop_all" => self.stop_all_async(cx),
                "reload_web" => self.reload_web_async(cx),
                "check_updates" => {
                    crate::ui::theme::show_main_window_from_tray();
                    window.activate_window();
                    self.active_modal = Some(ActiveModal::Updates);
                    self.check_updates_async(true);
                    cx.notify();
                }
                "quit" => {
                    self.tray = None;
                    self.core.shutdown_everything();
                    cx.quit();
                }
                _ => {}
            }
        }
    }

    // --- Async Core Action Dispatchers ---

    pub fn shutdown_and_quit_async(&mut self, cx: &mut Context<Self>) {
        if self.busy_actions.contains("shutdown") {
            return;
        }
        self.busy_actions.insert("shutdown".into());
        self.busy_label = Some("Shutting down local server…".into());
        cx.notify();
        let core = Arc::clone(&self.core);
        let q = Arc::clone(&self.bg_queue);
        std::thread::spawn(move || {
            core.shutdown_everything();
            q.lock().unwrap().push(BgMsg::ShutdownReady);
        });
    }

    pub fn switch_profile_async(&mut self, profile_id: String, cx: &mut Context<Self>) {
        if self.busy_actions.contains("switch_profile") {
            return;
        }
        self.busy_actions.insert("switch_profile".into());
        self.busy_label = Some("Switching workspace & services…".into());
        cx.notify();
        let core = Arc::clone(&self.core);
        let q = Arc::clone(&self.bg_queue);
        std::thread::spawn(move || {
            let res = core.switch_profile_and_restart_services(&profile_id);
            let mut lock = q.lock().unwrap();
            lock.push(BgMsg::ActionDone("switch_profile".into()));
            lock.push(BgMsg::ClearBusy);
            match res {
                Ok(m) => lock.push(BgMsg::Toast(ToastKind::Success, m)),
                Err(e) => lock.push(BgMsg::Toast(ToastKind::Error, e)),
            }
            lock.push(BgMsg::RefreshAll);
        });
    }

    pub fn start_all_async(&mut self, cx: &mut Context<Self>) {
        if self.busy_actions.contains("start_all") {
            return;
        }
        self.busy_actions.insert("start_all".into());
        self.busy_label = Some("Starting services…".into());
        cx.notify();
        let core = Arc::clone(&self.core);
        let q = Arc::clone(&self.bg_queue);
        runtime().spawn_blocking(move || {
            let res = core.start_all_services();
            let mut lock = q.lock().unwrap();
            lock.push(BgMsg::ActionDone("start_all".into()));
            lock.push(BgMsg::ClearBusy);
            if !res.started.is_empty() {
                lock.push(BgMsg::Toast(ToastKind::Success, res.started.join(" • ")));
            }
            if !res.errors.is_empty() {
                lock.push(BgMsg::Toast(ToastKind::Error, res.errors.join(" • ")));
            } else if res.started.is_empty() && !res.skipped.is_empty() {
                lock.push(BgMsg::Toast(ToastKind::Info, res.skipped.join(" • ")));
            }
            lock.push(BgMsg::RefreshAll);
        });
    }

    pub fn stop_all_async(&mut self, cx: &mut Context<Self>) {
        if self.busy_actions.contains("stop_all") {
            return;
        }
        self.busy_actions.insert("stop_all".into());
        self.busy_label = Some("Stopping services…".into());
        cx.notify();
        let core = Arc::clone(&self.core);
        let q = Arc::clone(&self.bg_queue);
        runtime().spawn_blocking(move || {
            let msgs = core.stop_all_services();
            let mut lock = q.lock().unwrap();
            lock.push(BgMsg::ActionDone("stop_all".into()));
            lock.push(BgMsg::ClearBusy);
            lock.push(BgMsg::Toast(
                ToastKind::Info,
                if msgs.is_empty() {
                    "No managed services were running.".into()
                } else {
                    msgs.join(" • ")
                },
            ));
            lock.push(BgMsg::RefreshAll);
        });
    }

    pub fn reload_web_async(&mut self, cx: &mut Context<Self>) {
        if self.busy_actions.contains("reload_web") {
            return;
        }
        self.busy_actions.insert("reload_web".into());
        self.busy_label = Some("Reloading web server…".into());
        cx.notify();
        let core = Arc::clone(&self.core);
        let q = Arc::clone(&self.bg_queue);
        std::thread::spawn(move || {
            let profile = core.active_profile();
            let mut running = core.services.lock().unwrap();
            // Check live port/external statuses too so External Apache/Nginx also reloads cleanly
            // when switching phpMyAdmin, PHP versions, or SSL/VHosts!
            let statuses = services::collect_statuses(&profile, &mut running);
            let ap_up = statuses.iter().any(|s| s.id == "apache" && s.running);
            let ng_up = statuses.iter().any(|s| s.id == "nginx" && s.running);
            let res = if ap_up {
                services::reload_service("apache", &profile, &mut running)
            } else if ng_up {
                services::reload_service("nginx", &profile, &mut running)
            } else {
                Err("No web server is currently running.".into())
            };
            drop(running);
            let mut lock = q.lock().unwrap();
            lock.push(BgMsg::ActionDone("reload_web".into()));
            lock.push(BgMsg::ClearBusy);
            match res {
                Ok(m) => lock.push(BgMsg::Toast(ToastKind::Success, m)),
                Err(e) => lock.push(BgMsg::Toast(ToastKind::Error, e)),
            }
            lock.push(BgMsg::RefreshAll);
        });
    }

    pub fn toggle_service_async(&mut self, service_id: String, cx: &mut Context<Self>) {
        if self.busy_services.contains(&service_id) {
            return;
        }
        let is_running = self
            .services
            .iter()
            .find(|s| s.id == service_id)
            .map(|s| s.running)
            .unwrap_or(false);
        self.busy_services.insert(service_id.clone());
        self.busy_label = Some(format!(
            "{} {}…",
            if is_running { "Stopping" } else { "Starting" },
            service_id
        ));
        cx.notify();
        let core = Arc::clone(&self.core);
        let q = Arc::clone(&self.bg_queue);
        runtime().spawn_blocking(move || {
            let profile = core.active_profile();
            let res = {
                let mut running = core.services.lock().unwrap();
                if is_running {
                    services::stop_service(&service_id, &profile, &mut running)
                } else {
                    services::start_service(&service_id, &profile, &mut running)
                }
            };
            let updated_cfg = if res.is_ok() {
                let mut cfg = core.get_config();
                let entry = cfg
                    .active_profile_mut()
                    .services
                    .entry(service_id.clone())
                    .or_insert(crate::core::config::ServicePortConfig {
                        enabled: !is_running,
                        port: match service_id.as_str() {
                            "apache" => 80,
                            "nginx" => 8080,
                            "mysql" => 3306,
                            "redis" => 6379,
                            "memcached" => 11211,
                            "mailpit" => 1025,
                            "postgresql" => 5432,
                            "mongodb" => 27017,
                            _ => 80,
                        },
                        ssl_port: None,
                        ssl_enabled: false,
                        ui_port: None,
                    });
                entry.enabled = !is_running;
                core.save_config(cfg).ok()
            } else {
                None
            };
            let mut lock = q.lock().unwrap();
            if let Some(new_cfg) = updated_cfg {
                lock.push(BgMsg::ConfigUpdated(new_cfg));
            }
            lock.push(BgMsg::ServiceBusyDone(service_id));
            lock.push(BgMsg::ClearBusy);
            match res {
                Ok(m) => lock.push(BgMsg::Toast(ToastKind::Success, m)),
                Err(e) => lock.push(BgMsg::Toast(ToastKind::Error, e)),
            }
            lock.push(BgMsg::RefreshAll);
        });
    }

    pub fn reload_service_async(&mut self, service_id: String, cx: &mut Context<Self>) {
        if self.busy_services.contains(&service_id) {
            return;
        }
        self.busy_services.insert(service_id.clone());
        self.busy_label = Some(format!("Reloading {service_id}…"));
        let core = Arc::clone(&self.core);
        let q = Arc::clone(&self.bg_queue);
        cx.notify();
        runtime().spawn_blocking(move || {
            let profile = core.active_profile();
            let res = {
                let mut running = core.services.lock().unwrap();
                services::reload_service(&service_id, &profile, &mut running)
            };
            let mut lock = q.lock().unwrap();
            lock.push(BgMsg::ServiceBusyDone(service_id));
            lock.push(BgMsg::ClearBusy);
            match res {
                Ok(m) => lock.push(BgMsg::Toast(ToastKind::Success, m)),
                Err(e) => lock.push(BgMsg::Toast(ToastKind::Error, e)),
            }
            lock.push(BgMsg::RefreshAll);
        });
    }

    pub fn trust_root_ca_async(&mut self, cx: &mut Context<Self>) {
        if self.busy_actions.contains("trust_ca") {
            return;
        }
        self.busy_actions.insert("trust_ca".into());
        self.busy_label = Some("Trusting Root CA & reloading HTTPS…".into());
        cx.notify();
        let core = Arc::clone(&self.core);
        let q = Arc::clone(&self.bg_queue);
        runtime().spawn_blocking(move || {
            let res = core.trust_root_ca_and_reload();
            let mut lock = q.lock().unwrap();
            lock.push(BgMsg::ActionDone("trust_ca".into()));
            lock.push(BgMsg::ClearBusy);
            match res {
                Ok(m) => lock.push(BgMsg::Toast(ToastKind::Success, m)),
                Err(e) => lock.push(BgMsg::Toast(ToastKind::Error, e)),
            }
            lock.push(BgMsg::RefreshAll);
        });
    }

    pub fn sync_sites_ssl_hosts_async(&mut self, cx: &mut Context<Self>) {
        if self.busy_actions.contains("sync_sites") {
            return;
        }
        self.busy_actions.insert("sync_sites".into());
        self.busy_label = Some("Syncing vhosts, SSL & Windows hosts…".into());
        cx.notify();
        let core = Arc::clone(&self.core);
        let q = Arc::clone(&self.bg_queue);
        runtime().spawn_blocking(move || {
            let res = core.sync_sites_hosts_and_ssl();
            let mut lock = q.lock().unwrap();
            lock.push(BgMsg::ActionDone("sync_sites".into()));
            lock.push(BgMsg::ClearBusy);
            match res {
                Ok(m) => lock.push(BgMsg::Toast(ToastKind::Success, m)),
                Err(e) => lock.push(BgMsg::Toast(ToastKind::Error, e)),
            }
            lock.push(BgMsg::RefreshAll);
        });
    }

    pub fn load_databases_async(&self) {
        let core = Arc::clone(&self.core);
        let q = Arc::clone(&self.bg_queue);
        runtime().spawn_blocking(move || {
            let profile = core.active_profile();
            let ov = database::list_databases_full(&profile);
            let backups = database::list_backups(&profile);
            q.lock().unwrap().push(BgMsg::DbLoaded(ov, backups));
        });
    }

    pub fn load_ports_async(&mut self) {
        self.busy_actions.insert("ports_load".into());
        self.animating_flag.store(true, Ordering::Relaxed);
        let core = Arc::clone(&self.core);
        let q = Arc::clone(&self.bg_queue);
        runtime().spawn_blocking(move || {
            let profile = core.active_profile();
            let ports = {
                let mut sys = core.sys.lock().unwrap();
                monitor::get_active_ports(&mut sys, &profile)
            };
            let mut lock = q.lock().unwrap();
            lock.push(BgMsg::PortsLoaded(ports));
            lock.push(BgMsg::ActionDone("ports_load".into()));
        });
    }

    pub fn run_diagnostics_async(&mut self) {
        self.busy_actions.insert("diag_run".into());
        self.animating_flag.store(true, Ordering::Relaxed);
        let core = Arc::clone(&self.core);
        let q = Arc::clone(&self.bg_queue);
        runtime().spawn_blocking(move || {
            let profile = core.active_profile();
            let checks = debug::run_health_diagnostics(&profile);
            let mut lock = q.lock().unwrap();
            lock.push(BgMsg::DiagnosticsLoaded(checks));
            lock.push(BgMsg::ActionDone("diag_run".into()));
        });
    }

    pub fn scan_compat_async(&mut self, site: String, php_folder: String, cx: &mut Context<Self>) {
        if self.busy_actions.contains("compat_scan") {
            return;
        }
        self.busy_actions.insert("compat_scan".into());
        self.busy_label = Some(format!("Scanning {site} with {php_folder}…"));
        cx.notify();
        let core = Arc::clone(&self.core);
        let q = Arc::clone(&self.bg_queue);
        runtime().spawn_blocking(move || {
            let profile = core.active_profile();
            let res = debug::scan_php_compatibility(&profile, &site, &php_folder);
            let mut lock = q.lock().unwrap();
            lock.push(BgMsg::ActionDone("compat_scan".into()));
            lock.push(BgMsg::CompatLoaded(res));
        });
    }

    pub fn pick_path_async(&mut self, target: PickTarget, zip_only: bool, cx: &mut Context<Self>) {
        let q = Arc::clone(&self.bg_queue);
        std::thread::spawn(move || {
            let picked = if zip_only {
                rfd::FileDialog::new()
                    .add_filter("ZIP Archive", &["zip"])
                    .pick_file()
            } else {
                rfd::FileDialog::new().pick_folder()
            };
            if let Some(p) = picked {
                q.lock().unwrap().push(BgMsg::PathPicked(target, p));
            }
        });
        cx.notify();
    }

    pub fn install_folder_async(
        &mut self,
        dir: std::path::PathBuf,
        cat: String,
        folder_opt: Option<String>,
        cx: &mut Context<Self>,
    ) {
        let fname = folder_opt.unwrap_or_else(|| {
            dir.file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("runtime")
                .to_string()
        });
        self.busy_label = Some(format!("Installing {cat}/{fname}…"));
        cx.notify();
        let core = Arc::clone(&self.core);
        let q = Arc::clone(&self.bg_queue);
        runtime().spawn_blocking(move || {
            let mut prof = core.active_profile();
            let dpath = dir.to_string_lossy().into_owned();
            let res = match runtime_installer::install_runtime_folder(&prof, &cat, &dpath, &fname) {
                Ok(msg) => {
                    let _ = runtime_installer::auto_configure_after_install(&mut prof, &cat, &fname);
                    {
                        let mut cfg = core.config.lock().unwrap();
                        *cfg.active_profile_mut() = prof;
                        let _ = cfg.save();
                    }
                    Ok(msg)
                }
                Err(e) => Err(e),
            };
            q.lock().unwrap().push(BgMsg::InstallFinished(res));
        });
    }

    pub fn switch_runtime_version_async(
        &mut self,
        category: String,
        version: String,
        cx: &mut Context<Self>,
    ) {
        let key = format!("sw_{category}");
        if self.busy_actions.contains(&key) {
            return;
        }
        self.busy_actions.insert(key.clone());
        self.busy_label = Some(format!("Switching {category}…"));
        cx.notify();
        let core = Arc::clone(&self.core);
        let q = Arc::clone(&self.bg_queue);
        runtime().spawn_blocking(move || {
            let res = if category == "phpmyadmin" {
                core.set_active_phpmyadmin(&version)
            } else {
                core.set_active_version(&category, &version)
            };
            let mut lock = q.lock().unwrap();
            match res {
                Ok(new_cfg) => {
                    lock.push(BgMsg::ConfigUpdated(new_cfg));
                    let mut reload_note = String::new();
                    if matches!(category.as_str(), "php" | "apache" | "nginx" | "phpmyadmin") {
                        if let Some(Ok(_)) = core.reload_running_web_server() {
                            reload_note = " Web server reloaded.".into();
                        }
                    } else if matches!(
                        category.as_str(),
                        "mysql" | "redis" | "memcached" | "mailpit" | "postgresql" | "mongodb"
                    ) {
                        let profile = core.active_profile();
                        let mut running = core.services.lock().unwrap();
                        let is_up = services::collect_statuses(&profile, &mut running)
                            .iter()
                            .any(|s| s.id == category && s.running);
                        if is_up && services::reload_service(&category, &profile, &mut running).is_ok() {
                            reload_note = format!(" Restarted {category}.");
                        }
                    }
                    lock.push(BgMsg::Toast(
                        ToastKind::Success,
                        format!("Activated {category} → {version}.{reload_note}"),
                    ));
                }
                Err(e) => lock.push(BgMsg::Toast(ToastKind::Error, e)),
            }
            lock.push(BgMsg::ActionDone(key));
            lock.push(BgMsg::ClearBusy);
            lock.push(BgMsg::RefreshAll);
        });
    }

    pub fn create_database_async(&mut self, name: String, cx: &mut Context<Self>) {
        if self.busy_actions.contains("db_create") {
            return;
        }
        self.busy_actions.insert("db_create".into());
        cx.notify();
        let core = Arc::clone(&self.core);
        let q = Arc::clone(&self.bg_queue);
        runtime().spawn_blocking(move || {
            let prof = core.active_profile();
            let res = database::create_database(&prof, &name);
            let mut lock = q.lock().unwrap();
            lock.push(BgMsg::ActionDone("db_create".into()));
            match res {
                Ok(m) => {
                    lock.push(BgMsg::Toast(ToastKind::Success, m));
                    let ov = database::list_databases_full(&prof);
                    let backups = database::list_backups(&prof);
                    lock.push(BgMsg::DbLoaded(ov, backups));
                }
                Err(e) => lock.push(BgMsg::Toast(ToastKind::Error, e)),
            }
        });
    }

    pub fn backup_database_async(&mut self, db_name: String, cx: &mut Context<Self>) {
        let key = format!("db_bak_{db_name}");
        if self.busy_actions.contains(&key) {
            return;
        }
        self.busy_actions.insert(key.clone());
        self.busy_label = Some(format!("Backing up {db_name}…"));
        cx.notify();
        let core = Arc::clone(&self.core);
        let q = Arc::clone(&self.bg_queue);
        runtime().spawn_blocking(move || {
            let prof = core.active_profile();
            let res = database::backup_database(&prof, &db_name);
            let mut lock = q.lock().unwrap();
            lock.push(BgMsg::ActionDone(key));
            lock.push(BgMsg::ClearBusy);
            match res {
                Ok(f) => {
                    lock.push(BgMsg::Toast(
                        ToastKind::Success,
                        format!("Saved snapshot {}", f.file_name),
                    ));
                    let ov = database::list_databases_full(&prof);
                    let backups = database::list_backups(&prof);
                    lock.push(BgMsg::DbLoaded(ov, backups));
                }
                Err(e) => lock.push(BgMsg::Toast(ToastKind::Error, e)),
            }
        });
    }

    pub fn restore_database_async(
        &mut self,
        db_name: String,
        sql_path: String,
        cx: &mut Context<Self>,
    ) {
        if self.busy_actions.contains("db_restore") {
            return;
        }
        self.busy_actions.insert("db_restore".into());
        self.busy_label = Some(format!("Restoring {db_name}…"));
        cx.notify();
        let core = Arc::clone(&self.core);
        let q = Arc::clone(&self.bg_queue);
        runtime().spawn_blocking(move || {
            let prof = core.active_profile();
            let res = database::restore_database(&prof, &db_name, &sql_path);
            let mut lock = q.lock().unwrap();
            lock.push(BgMsg::ActionDone("db_restore".into()));
            lock.push(BgMsg::ClearBusy);
            match res {
                Ok(m) => {
                    lock.push(BgMsg::Toast(ToastKind::Success, m));
                    let ov = database::list_databases_full(&prof);
                    let backups = database::list_backups(&prof);
                    lock.push(BgMsg::DbLoaded(ov, backups));
                }
                Err(e) => lock.push(BgMsg::Toast(ToastKind::Error, e)),
            }
        });
    }

    pub fn drop_database_async(&mut self, db_name: String, cx: &mut Context<Self>) {
        if self.busy_actions.contains("db_drop") {
            return;
        }
        self.busy_actions.insert("db_drop".into());
        cx.notify();
        let core = Arc::clone(&self.core);
        let q = Arc::clone(&self.bg_queue);
        runtime().spawn_blocking(move || {
            let prof = core.active_profile();
            let res = database::drop_database(&prof, &db_name);
            let mut lock = q.lock().unwrap();
            lock.push(BgMsg::ActionDone("db_drop".into()));
            match res {
                Ok(m) => {
                    lock.push(BgMsg::ModalClose);
                    lock.push(BgMsg::Toast(ToastKind::Info, m));
                    let ov = database::list_databases_full(&prof);
                    let backups = database::list_backups(&prof);
                    lock.push(BgMsg::DbLoaded(ov, backups));
                }
                Err(e) => lock.push(BgMsg::Toast(ToastKind::Error, e)),
            }
        });
    }

    pub fn save_hosts_async(&mut self, content: String, cx: &mut Context<Self>) {
        if self.busy_actions.contains("save_hosts") {
            return;
        }
        self.busy_actions.insert("save_hosts".into());
        self.busy_label = Some("Saving Windows hosts file…".into());
        cx.notify();
        let q = Arc::clone(&self.bg_queue);
        std::thread::spawn(move || {
            let res = hosts::save_raw_hosts_content(&hosts::default_hosts_path(), &content);
            let mut lock = q.lock().unwrap();
            lock.push(BgMsg::ActionDone("save_hosts".into()));
            lock.push(BgMsg::ClearBusy);
            match res {
                Ok(m) => {
                    lock.push(BgMsg::Toast(ToastKind::Success, m));
                    let info = hosts::read_hosts_file(&hosts::default_hosts_path());
                    lock.push(BgMsg::HostsLoaded(info));
                }
                Err(e) => lock.push(BgMsg::Toast(ToastKind::Error, e)),
            }
        });
    }

    pub fn reset_auto_vhosts_async(&mut self, cx: &mut Context<Self>) {
        if self.busy_actions.contains("reset_vhosts") {
            return;
        }
        self.busy_actions.insert("reset_vhosts".into());
        self.busy_label = Some("Regenerating virtual hosts…".into());
        cx.notify();
        let core = Arc::clone(&self.core);
        let q = Arc::clone(&self.bg_queue);
        runtime().spawn_blocking(move || {
            let prof = core.active_profile();
            let res = sites::reset_all_auto_vhosts(&prof);
            let mut lock = q.lock().unwrap();
            lock.push(BgMsg::ActionDone("reset_vhosts".into()));
            lock.push(BgMsg::ClearBusy);
            match res {
                Ok(n) => {
                    let rel = match core.reload_running_web_server() {
                        Some(Ok(_)) => " Web server reloaded.",
                        _ => "",
                    };
                    lock.push(BgMsg::Toast(
                        ToastKind::Success,
                        format!("Reset {n} auto virtual host(s).{rel}"),
                    ));
                    let files = sites::list_apache_configs(&prof);
                    let selected = files.first().and_then(|f| {
                        std::fs::read_to_string(&f.path)
                            .ok()
                            .map(|c| (f.path.clone(), c))
                    });
                    lock.push(BgMsg::ApacheFilesLoaded(files, selected));
                }
                Err(e) => lock.push(BgMsg::Toast(ToastKind::Error, e)),
            }
        });
    }

    pub fn test_apache_syntax_async(&mut self, cx: &mut Context<Self>) {
        if self.busy_actions.contains("vhost_test") {
            return;
        }
        self.busy_actions.insert("vhost_test".into());
        cx.notify();
        let core = Arc::clone(&self.core);
        let q = Arc::clone(&self.bg_queue);
        runtime().spawn_blocking(move || {
            let prof = core.active_profile();
            let disc = crate::discovery::discover_all(
                Path::new(&prof.root_dir),
                &prof.active_versions,
            );
            let res = if let Some(ap) =
                services::find_active_runtime(&disc.apache, &prof.active_versions.apache)
            {
                let conf = prof.resolved_etc_dir().join("apache2/httpd.conf");
                services::test_apache_config(&ap.executable, &conf)
            } else {
                Err("Apache binary not found to run httpd -t.".into())
            };
            q.lock().unwrap().push(BgMsg::VhostSyntaxTested(res));
        });
    }

    pub fn save_vhost_async(&mut self, path: String, content: String, cx: &mut Context<Self>) {
        if self.busy_actions.contains("vhost_save") {
            return;
        }
        self.busy_actions.insert("vhost_save".into());
        cx.notify();
        let core = Arc::clone(&self.core);
        let q = Arc::clone(&self.bg_queue);
        runtime().spawn_blocking(move || {
            let prof = core.active_profile();
            let res = sites::save_apache_config_file(&prof, &path, &content);
            q.lock().unwrap().push(BgMsg::VhostSaved(res));
        });
    }

    pub fn delete_site_async(&mut self, site_name: String, cx: &mut Context<Self>) {
        if self.busy_actions.contains("delete_site") {
            return;
        }
        self.busy_actions.insert("delete_site".into());
        cx.notify();
        let core = Arc::clone(&self.core);
        let q = Arc::clone(&self.bg_queue);
        runtime().spawn_blocking(move || {
            let prof = core.active_profile();
            let res = sites::delete_site(&prof, &site_name);
            let mut lock = q.lock().unwrap();
            lock.push(BgMsg::ActionDone("delete_site".into()));
            match res {
                Ok(m) => {
                    let _ = core.reload_running_web_server();
                    lock.push(BgMsg::ModalClose);
                    lock.push(BgMsg::Toast(ToastKind::Info, m));
                    lock.push(BgMsg::RefreshAll);
                }
                Err(e) => lock.push(BgMsg::Toast(ToastKind::Error, e)),
            }
        });
    }

    pub fn delete_runtime_async(
        &mut self,
        category: String,
        path: String,
        cx: &mut Context<Self>,
    ) {
        if self.busy_actions.contains("delete_runtime") {
            return;
        }
        self.busy_actions.insert("delete_runtime".into());
        cx.notify();
        let core = Arc::clone(&self.core);
        let q = Arc::clone(&self.bg_queue);
        runtime().spawn_blocking(move || {
            let res = core.delete_runtime_version(&category, &path);
            let mut lock = q.lock().unwrap();
            lock.push(BgMsg::ActionDone("delete_runtime".into()));
            match res {
                Ok(m) => {
                    lock.push(BgMsg::ModalClose);
                    lock.push(BgMsg::Toast(ToastKind::Info, m));
                    lock.push(BgMsg::RefreshAll);
                }
                Err(e) => lock.push(BgMsg::Toast(ToastKind::Error, e)),
            }
        });
    }

    pub fn kill_pid_async(&mut self, pid: u32, cx: &mut Context<Self>) {
        if self.busy_actions.contains("kill_pid") {
            return;
        }
        self.busy_actions.insert("kill_pid".into());
        cx.notify();
        let core = Arc::clone(&self.core);
        let q = Arc::clone(&self.bg_queue);
        runtime().spawn_blocking(move || {
            let res = monitor::kill_pid_safely(pid);
            let mut lock = q.lock().unwrap();
            lock.push(BgMsg::ActionDone("kill_pid".into()));
            match res {
                Ok(msg) => {
                    lock.push(BgMsg::Toast(ToastKind::Success, msg));
                    let profile = core.active_profile();
                    let ports = {
                        let mut sys = core.sys.lock().unwrap();
                        monitor::get_active_ports(&mut sys, &profile)
                    };
                    lock.push(BgMsg::PortsLoaded(ports));
                }
                Err(e) => lock.push(BgMsg::Toast(ToastKind::Error, e)),
            }
        });
    }

    pub fn reload_logs_async(&mut self, cx: &mut Context<Self>) {
        let src = self.selected_log_source.clone();
        if src.is_empty() {
            return;
        }
        self.busy_actions.insert("logs_load".into());
        cx.notify();
        let core = Arc::clone(&self.core);
        let q = Arc::clone(&self.bg_queue);
        runtime().spawn_blocking(move || {
            let profile = core.active_profile();
            let entries = debug::read_parsed_logs(&profile, &src, 250).unwrap_or_default();
            q.lock().unwrap().push(BgMsg::LogsLoaded(src, entries));
        });
    }

    pub fn clear_log_async(&mut self, src: String, cx: &mut Context<Self>) {
        let core = Arc::clone(&self.core);
        let q = Arc::clone(&self.bg_queue);
        runtime().spawn_blocking(move || {
            let profile = core.active_profile();
            let res = debug::clear_log_file(&profile, &src);
            let mut lock = q.lock().unwrap();
            match res {
                Ok(m) => {
                    lock.push(BgMsg::Toast(ToastKind::Info, m));
                    lock.push(BgMsg::LogsLoaded(src, Vec::new()));
                }
                Err(e) => lock.push(BgMsg::Toast(ToastKind::Error, e)),
            }
        });
        cx.notify();
    }

    pub fn load_hosts_async(&self) {
        let q = Arc::clone(&self.bg_queue);
        std::thread::spawn(move || {
            let res = hosts::read_hosts_file(&hosts::default_hosts_path());
            q.lock().unwrap().push(BgMsg::HostsLoaded(res));
        });
    }

    pub fn load_apache_files_async(&self, select_site_name: Option<String>) {
        let core = Arc::clone(&self.core);
        let q = Arc::clone(&self.bg_queue);
        runtime().spawn_blocking(move || {
            let profile = core.active_profile();
            let files = sites::list_apache_configs(&profile);
            let picked = if let Some(ref site) = select_site_name {
                files
                    .iter()
                    .find(|f| f.name.to_ascii_lowercase().contains(&site.to_ascii_lowercase()))
                    .or_else(|| files.first())
            } else {
                files.first()
            };
            let selected = picked.and_then(|f| {
                std::fs::read_to_string(&f.path)
                    .ok()
                    .map(|c| (f.path.clone(), c))
            });
            q.lock()
                .unwrap()
                .push(BgMsg::ApacheFilesLoaded(files, selected));
        });
    }

    pub fn inspect_migration_async(&self, path: String) {
        let q = Arc::clone(&self.bg_queue);
        runtime().spawn_blocking(move || {
            let res = migration::inspect_migration_source(&path);
            q.lock()
                .unwrap()
                .push(BgMsg::MigrationInventoryLoaded(res));
        });
    }

    pub fn run_migration_async(&mut self, cx: &mut Context<Self>) {
        if self.busy_actions.contains("migrate") {
            return;
        }
        let req = MigrationRequest {
            source_path: self.migration_selected_path.clone(),
            mode: self.migration_mode.clone(),
            destination_root: Some(self.mig_dest_input.read(cx).value().trim().to_string())
                .filter(|s| !s.is_empty()),
            profile_name: self.mig_name_input.read(cx).value().trim().to_string(),
            include_runtimes: self.migration_include_runtimes,
            include_sites: self.migration_include_sites,
            include_databases: self.migration_include_databases,
            include_vhosts: self.migration_include_vhosts,
            db_transfer_mode: self.migration_db_mode.clone(),
        };
        let is_link = req.mode == "link";
        self.busy_actions.insert("migrate".into());
        self.busy_label = Some(if is_link {
            "Linking workspace…".into()
        } else {
            "Migrating workspace…".into()
        });
        self.migration_progress = Some(MigrationProgress {
            step: "preparing".into(),
            percent: 4,
            message: if is_link {
                "Preparing zero-copy link…".into()
            } else {
                "Scanning & preparing migration…".into()
            },
            files_copied: 0,
            bytes_copied: 0,
            current_item: String::new(),
        });
        self.migration_summary = None;
        cx.notify();
        let core = Arc::clone(&self.core);
        let q = Arc::clone(&self.bg_queue);
        std::thread::spawn(move || {
            let q_prog = Arc::clone(&q);
            let res = migration::execute_migration(req, move |prog| {
                q_prog.lock().unwrap().push(BgMsg::MigrationProgress(prog));
            });
            let final_res = match res {
                Ok(mut summary) => {
                    q.lock().unwrap().push(BgMsg::MigrationProgress(MigrationProgress {
                        step: "switching".into(),
                        percent: 96,
                        message: "Stopping previous stack & activating migrated workspace…".into(),
                        files_copied: summary.items_copied,
                        bytes_copied: summary.bytes_copied,
                        current_item: summary.profile.name.clone(),
                    }));
                    let _ = core.stop_all_services();
                    let active_prof = core.upsert_migrated_profile(summary.profile.clone());
                    summary.profile = active_prof;
                    let prof = core.active_profile();
                    if prof.linked_from.is_none() {
                        core.stop_external_web_and_db_for_profile_switch();
                    }
                    if prof.auto_vhosts {
                        let site_list = sites::scan_sites(&prof);
                        if !site_list.is_empty() {
                            let domains: Vec<String> =
                                site_list.iter().map(|s| s.domain.clone()).collect();
                            let _ = ssl::generate_site_bundle_cert(
                                &prof.resolved_ssl_dir(),
                                &domains,
                            );
                            let _ = sites::regenerate_vhosts(&prof, &site_list);
                            let _ = hosts::try_sync_hosts_silent(
                                &hosts::default_hosts_path(),
                                &domains,
                            );
                        }
                    }
                    let _ = core.start_all_services();
                    Ok(summary)
                }
                Err(e) => Err(e),
            };
            q.lock().unwrap().push(BgMsg::MigrationFinished(final_res));
        });
    }

    pub fn fetch_live_catalog_async(&mut self, cx: &mut Context<Self>) {
        if self.catalog_fetching {
            return;
        }
        self.catalog_fetching = true;
        cx.notify();
        let q = Arc::clone(&self.bg_queue);
        runtime().spawn(async move {
            let res = runtime_installer::fetch_live_online_catalog().await;
            q.lock().unwrap().push(BgMsg::LiveCatalogLoaded(res));
        });
    }

    pub fn open_db_transfer_modal(&mut self, preselect_dst: Option<String>, cx: &mut Context<Self>) {
        let entries = &self.discovery.mysql;
        let src = entries
            .iter()
            .find(|r| r.is_active)
            .or_else(|| entries.first())
            .map(|r| r.folder_name.clone())
            .unwrap_or_default();
        let dst = preselect_dst
            .filter(|d| !d.eq_ignore_ascii_case(&src))
            .or_else(|| {
                entries
                    .iter()
                    .find(|r| !r.folder_name.eq_ignore_ascii_case(&src))
                    .map(|r| r.folder_name.clone())
            })
            .unwrap_or_default();
        self.db_transfer_src = src;
        self.db_transfer_dst = dst;
        self.db_transfer_running = false;
        self.db_transfer_progress = None;
        self.db_transfer_report = None;
        self.active_modal = Some(ActiveModal::TransferDatabases);
        cx.notify();
    }

    pub fn start_db_transfer_async(&mut self, cx: &mut Context<Self>) {
        if self.db_transfer_running {
            return;
        }
        let src = self.db_transfer_src.clone();
        let dst = self.db_transfer_dst.clone();
        if src.is_empty() || dst.is_empty() || src.eq_ignore_ascii_case(&dst) {
            self.push_toast(ToastKind::Error, "Select two different database versions.", cx);
            return;
        }
        self.db_transfer_running = true;
        self.db_transfer_report = None;
        self.db_transfer_progress = Some(MigrationProgress {
            step: "dumping".into(),
            percent: 2,
            message: format!("Preparing safe SQL transfer from {src} to {dst}…"),
            files_copied: 0,
            bytes_copied: 0,
            current_item: String::new(),
        });
        self.busy_label = Some(format!("Transferring databases to {dst}…"));
        cx.notify();

        let core = Arc::clone(&self.core);
        let q = Arc::clone(&self.bg_queue);
        runtime().spawn_blocking(move || {
            let profile = core.active_profile();
            let q_prog = Arc::clone(&q);
            let res = migration::transfer_databases_between_runtimes(&profile, &src, &dst, move |prog| {
                q_prog.lock().unwrap().push(BgMsg::DbTransferProgress(prog));
            });
            match res {
                Ok(report) => {
                    if let Ok(new_cfg) = core.set_active_version("mysql", &dst) {
                        q.lock().unwrap().push(BgMsg::ConfigUpdated(new_cfg));
                    }
                    let updated_profile = core.active_profile();
                    {
                        let mut running = core.services.lock().unwrap();
                        let _ = services::start_service("mysql", &updated_profile, &mut running);
                    }
                    q.lock().unwrap().push(BgMsg::DbTransferFinished(Ok(report)));
                }
                Err(e) => {
                    q.lock().unwrap().push(BgMsg::DbTransferFinished(Err(e)));
                }
            }
        });
    }

    pub fn download_selected_catalog_async(&mut self, items: Vec<CatalogItem>, mark_wizard: bool, cx: &mut Context<Self>) {
        if items.is_empty() {
            self.push_toast(ToastKind::Info, "Select at least one runtime to install.", cx);
            return;
        }
        self.core.reset_cancel();
        self.busy_label = Some(format!("Installing {} module(s)…", items.len()));
        cx.notify();
        let core = Arc::clone(&self.core);
        let q = Arc::clone(&self.bg_queue);
        runtime().spawn(async move {
            let mut installed_count = 0usize;
            let mut last_err: Option<String> = None;
            let total_items = items.len();
            for (idx, item) in items.into_iter().enumerate() {
                if core.cancel_install.load(std::sync::atomic::Ordering::SeqCst) {
                    last_err = Some("Installation cancelled.".into());
                    break;
                }
                let display_task = if total_items > 1 {
                    format!("[{}/{}] {}", idx + 1, total_items, item.label)
                } else {
                    item.label.clone()
                };
                let mut profile = core.active_profile();
                let q_prog = Arc::clone(&q);
                let task_lbl = display_task.clone();
                match runtime_installer::download_and_install_runtime(
                    &profile,
                    &item.id,
                    &item.category,
                    &item.url,
                    &item.folder_name,
                    &core.cancel_install,
                    move |mut prog| {
                        prog.task = task_lbl.clone();
                        q_prog.lock().unwrap().push(BgMsg::InstallProgress(prog));
                    },
                )
                .await
                {
                    Ok(_) => {
                        let _ = runtime_installer::auto_configure_after_install(
                            &mut profile,
                            &item.category,
                            &item.folder_name,
                        );
                        {
                            let mut cfg = core.config.lock().unwrap();
                            *cfg.active_profile_mut() = profile;
                            let _ = cfg.save();
                        }
                        installed_count += 1;
                    }
                    Err(e) => {
                        last_err = Some(format!("{}: {e}", item.label));
                        if e.contains("cancelled") {
                            break;
                        }
                    }
                }
            }
            if mark_wizard && installed_count > 0 {
                let mut cfg = core.config.lock().unwrap();
                cfg.setup_wizard_completed = true;
                let _ = cfg.save();
            }
            let res = if installed_count > 0 && last_err.is_none() {
                Ok(format!(
                    "Installed & auto-configured {installed_count} module(s) ready to use."
                ))
            } else if installed_count > 0 {
                Ok(format!(
                    "Installed {installed_count} module(s) ({}).",
                    last_err.unwrap_or_default()
                ))
            } else {
                Err(last_err.unwrap_or_else(|| "Nothing installed.".into()))
            };
            q.lock().unwrap().push(BgMsg::InstallFinished(res));
        });
    }

    pub fn import_laragon_stack_async(&mut self, cx: &mut Context<Self>) {
        let Some(laragon_path) = self.laragon_detected.clone() else {
            return;
        };
        let cats: Vec<String> = self.wizard_laragon_cats.iter().cloned().collect();
        if cats.is_empty() {
            self.push_toast(ToastKind::Info, "Select at least one component.", cx);
            return;
        }
        self.core.reset_cancel();
        self.busy_label = Some("Importing stack from Laragon…".into());
        cx.notify();
        let core = Arc::clone(&self.core);
        let q = Arc::clone(&self.bg_queue);
        runtime().spawn_blocking(move || {
            let mut profile = core.active_profile();
            let q_prog = Arc::clone(&q);
            let res = runtime_installer::import_stack_from_laragon(
                &mut profile,
                &laragon_path,
                &cats,
                &core.cancel_install,
                move |prog| {
                    q_prog.lock().unwrap().push(BgMsg::InstallProgress(prog));
                },
            );
            let out = match res {
                Ok(list) => {
                    let mut cfg = core.config.lock().unwrap();
                    *cfg.active_profile_mut() = profile;
                    cfg.setup_wizard_completed = true;
                    let _ = cfg.save();
                    Ok(format!(
                        "Imported & configured {} component(s) from Laragon.",
                        list.len()
                    ))
                }
                Err(e) => Err(e),
            };
            q.lock().unwrap().push(BgMsg::InstallFinished(out));
        });
    }

    pub fn install_cloudflared_async(&mut self, cx: &mut Context<Self>) {
        self.busy_label = Some("Downloading Cloudflare Tunnel…".into());
        cx.notify();
        let core = Arc::clone(&self.core);
        let q = Arc::clone(&self.bg_queue);
        runtime().spawn(async move {
            let root = core.active_profile().root_dir;
            let q_prog = Arc::clone(&q);
            let res = tunnel::install_cloudflared(Path::new(&root), move |prog| {
                q_prog.lock().unwrap().push(BgMsg::TunnelProgress(prog));
            })
            .await;
            let mapped = res.map(|_| "Cloudflare Tunnel installed & ready.".to_string());
            q.lock().unwrap().push(BgMsg::TunnelFinished(mapped));
        });
    }

    pub fn start_tunnel_async(&mut self, site_name: String, domain: String, cx: &mut Context<Self>) {
        self.busy_label = Some(format!("Opening public tunnel for {domain}…"));
        cx.notify();
        let core = Arc::clone(&self.core);
        let q = Arc::clone(&self.bg_queue);
        std::thread::spawn(move || {
            let profile = core.active_profile();
            let ap_on = profile.services.get("apache").map(|s| s.enabled).unwrap_or(false);
            let port = if ap_on {
                profile.services.get("apache").map(|s| s.port).unwrap_or(80)
            } else {
                profile.services.get("nginx").map(|s| s.port).unwrap_or(80)
            };
            let res = tunnel::start_tunnel(
                Path::new(&profile.root_dir),
                &site_name,
                &domain,
                port,
                &core.tunnels,
            )
            .map(|info| format!("Live public URL: {}", info.public_url));
            q.lock().unwrap().push(BgMsg::TunnelFinished(res));
        });
    }

    /// Installs a `.zip` runtime archive off the UI thread (used by both OS drag-and-drop and Local Archive picker).
    pub fn install_zip_async(
        &mut self,
        zip_path: std::path::PathBuf,
        category_override: Option<String>,
        folder_override: Option<String>,
        cx: &mut Context<Self>,
    ) {
        let (cat, fname) = match category_override {
            Some(c) => {
                let f = folder_override.unwrap_or_else(|| {
                    zip_path
                        .file_stem()
                        .and_then(|s| s.to_str())
                        .unwrap_or("runtime")
                        .to_string()
                });
                (c, f)
            }
            None => match runtime_installer::detect_runtime_from_zip(&zip_path) {
                Ok((c, detected)) => (c, folder_override.unwrap_or(detected)),
                Err(e) => {
                    self.push_toast(ToastKind::Error, e, cx);
                    return;
                }
            },
        };
        self.busy_label = Some(format!("Installing {cat}/{fname}…"));
        self.install_progress = Some(InstallProgress {
            item_id: fname.clone(),
            task: format!("{cat}/{fname}"),
            stage: "extracting".into(),
            percent: 15,
            message: format!("Extracting {fname}…"),
        });
        cx.notify();

        let core = Arc::clone(&self.core);
        let q = Arc::clone(&self.bg_queue);
        let zstr = zip_path.to_string_lossy().into_owned();
        std::thread::spawn(move || {
            let mut prof = core.active_profile();
            let q_prog = Arc::clone(&q);
            let res = runtime_installer::install_runtime_from_zip(
                &prof,
                &cat,
                &zstr,
                &fname,
                move |prog| {
                    q_prog.lock().unwrap().push(BgMsg::InstallProgress(prog));
                },
            );
            let final_res = match res {
                Ok(msg) => {
                    let _ = runtime_installer::auto_configure_after_install(&mut prof, &cat, &fname);
                    {
                        let mut cfg = core.config.lock().unwrap();
                        *cfg.active_profile_mut() = prof.clone();
                        let _ = cfg.save();
                    }
                    // Reload running web server if php/apache/nginx/phpmyadmin was installed
                    if matches!(cat.as_str(), "php" | "apache" | "nginx" | "phpmyadmin") {
                        let mut running = core.services.lock().unwrap();
                        let statuses = services::collect_statuses(&prof, &mut running);
                        if statuses.iter().any(|s| s.id == "apache" && s.running) {
                            let _ = services::reload_service("apache", &prof, &mut running);
                        } else if statuses.iter().any(|s| s.id == "nginx" && s.running) {
                            let _ = services::reload_service("nginx", &prof, &mut running);
                        }
                    }
                    Ok(format!("{msg} Ready to use."))
                }
                Err(e) => Err(e),
            };
            q.lock().unwrap().push(BgMsg::InstallFinished(final_res));
        });
    }

    pub fn handle_dropped_paths(
        &mut self,
        paths: &[std::path::PathBuf],
        use_modal_category: bool,
        cx: &mut Context<Self>,
    ) {
        let Some(zip_path) = paths.iter().find(|p| {
            p.extension()
                .and_then(|e| e.to_str())
                .map(|e| e.eq_ignore_ascii_case("zip"))
                .unwrap_or(false)
        }) else {
            self.push_toast(
                ToastKind::Info,
                "Drop a .zip runtime archive (PHP, Apache, Nginx, MariaDB, phpMyAdmin, Redis, etc.) to install.",
                cx,
            );
            return;
        };
        let (cat_opt, folder_opt) = if use_modal_category {
            let custom = self
                .local_folder_name_input
                .read(cx)
                .value()
                .trim()
                .to_string();
            let auto_cat = runtime_installer::detect_runtime_from_zip(zip_path)
                .map(|(c, _)| c)
                .unwrap_or_else(|_| self.local_install_category.clone());
            (
                Some(auto_cat),
                if custom.is_empty() { None } else { Some(custom) },
            )
        } else {
            (None, None)
        };
        self.install_zip_async(zip_path.clone(), cat_opt, folder_opt, cx);
    }

    pub fn stop_tunnel_action(&mut self, site_name: &str, cx: &mut Context<Self>) {
        match tunnel::stop_tunnel(site_name, &self.core.tunnels) {
            Ok(m) => self.push_toast(ToastKind::Info, m, cx),
            Err(e) => self.push_toast(ToastKind::Error, e, cx),
        }
        self.refresh_all(cx);
    }

    pub fn check_updates_async(&mut self, show_busy: bool) {
        if show_busy {
            self.busy_actions.insert("check_updates".into());
            self.busy_label = Some("Checking GitHub Releases…".into());
        }
        let q = Arc::clone(&self.bg_queue);
        runtime().spawn(async move {
            let res = updater::check_for_updates().await;
            q.lock().unwrap().push(BgMsg::UpdateChecked(res));
        });
    }

    pub fn download_update_async(&mut self, url: String, cx: &mut Context<Self>) {
        self.busy_label = Some("Downloading update installer…".into());
        cx.notify();
        let core = Arc::clone(&self.core);
        let q = Arc::clone(&self.bg_queue);
        runtime().spawn(async move {
            let q_prog = Arc::clone(&q);
            match updater::download_update_installer(&url, move |prog| {
                q_prog.lock().unwrap().push(BgMsg::UpdateProgress(prog));
            })
            .await
            {
                Ok(exe_path) => {
                    core.shutdown_everything();
                    let _ = std::process::Command::new(&exe_path).spawn();
                    tokio::time::sleep(Duration::from_millis(500)).await;
                    std::process::exit(0);
                }
                Err(e) => {
                    q.lock().unwrap().push(BgMsg::UpdateDownloadFailed(e));
                }
            }
        });
    }

    pub fn reload_logs(&mut self, cx: &mut Context<Self>) {
        let profile = self.core.active_profile();
        if !self.selected_log_source.is_empty() {
            self.log_entries =
                debug::read_parsed_logs(&profile, &self.selected_log_source, 250).unwrap_or_default();
        }
        cx.notify();
    }

    pub fn create_bug_from_log(&mut self, entry: &LogEntry, cx: &mut Context<Self>) {
        let input = CreateBugInput {
            site_name: entry.source.clone(),
            title: entry.message.chars().take(90).collect(),
            description: format!("Captured from {} log", entry.source),
            severity: if entry.level == "fatal" {
                "critical".into()
            } else if entry.level == "error" {
                "high".into()
            } else {
                "medium".into()
            },
            tags: vec![entry.level.clone(), entry.source.clone()],
            file_path: entry.file.clone(),
            line_number: entry.line,
            log_excerpt: Some(entry.stack_trace.join("\n")),
            php_version: self.config.active_profile().active_versions.php.clone(),
        };
        match bugs::create_bug_in(&bugs::bugs_file_path(), input) {
            Ok(_) => {
                self.bugs = bugs::load_bugs_from(&bugs::bugs_file_path());
                self.push_toast(ToastKind::Success, "Bug ticket created from log entry.", cx);
            }
            Err(e) => self.push_toast(ToastKind::Error, e, cx),
        }
    }

    pub fn save_php_ini_settings(&mut self, cx: &mut Context<Self>) {
        if self.selected_php_dir.is_empty() {
            return;
        }
        let mut map = HashMap::new();
        map.insert(
            "memory_limit".into(),
            self.php_mem_input.read(cx).value().trim().to_string(),
        );
        map.insert(
            "upload_max_filesize".into(),
            self.php_upload_input.read(cx).value().trim().to_string(),
        );
        map.insert(
            "post_max_size".into(),
            self.php_post_input.read(cx).value().trim().to_string(),
        );
        map.insert(
            "max_execution_time".into(),
            self.php_exec_input.read(cx).value().trim().to_string(),
        );
        match debug::update_php_settings(Path::new(&self.selected_php_dir), &map) {
            Ok(_) => {
                self.reload_php_ini(cx);
                let web_up = self
                    .services
                    .iter()
                    .any(|s| (s.id == "apache" || s.id == "nginx") && s.running);
                if web_up {
                    self.reload_web_async(cx);
                    self.push_toast(
                        ToastKind::Success,
                        "Saved php.ini settings & reloading web server.",
                        cx,
                    );
                } else {
                    self.push_toast(ToastKind::Success, "Saved php.ini settings.", cx);
                }
            }
            Err(e) => self.push_toast(ToastKind::Error, e, cx),
        }
    }

    pub fn catalog_item_installed_in(discovery: &DiscoveryResult, item: &CatalogItem) -> bool {
        let list = match item.category.as_str() {
            "apache" => &discovery.apache,
            "nginx" => &discovery.nginx,
            "php" => &discovery.php,
            "mysql" => &discovery.mysql,
            "redis" => &discovery.redis,
            "memcached" => &discovery.memcached,
            "mailpit" => &discovery.mailpit,
            "postgresql" => &discovery.postgresql,
            "mongodb" => &discovery.mongodb,
            "nodejs" => &discovery.nodejs,
            "python" => &discovery.python,
            "phpmyadmin" => &discovery.phpmyadmin,
            _ => return false,
        };
        runtime_installer::catalog_item_matches_list(list, item)
    }

    pub fn is_phpmyadmin_installed(&self) -> bool {
        !self.discovery.phpmyadmin.is_empty()
    }

    pub fn is_phpmyadmin_ready(&self) -> bool {
        self.is_phpmyadmin_installed() && self.config.active_profile().phpmyadmin_enabled
    }

    pub fn open_or_prompt_phpmyadmin(&mut self, db_name: Option<&str>, cx: &mut Context<Self>) {
        if !self.is_phpmyadmin_installed() {
            self.runtime_category = "phpmyadmin".into();
            self.navigate(Page::Runtimes, cx);
            self.push_toast(
                ToastKind::Error,
                "phpMyAdmin is not installed in this profile. Click '+ Add Runtime / Module' to install it.",
                cx,
            );
            return;
        }
        if !self.config.active_profile().phpmyadmin_enabled {
            self.runtime_category = "phpmyadmin".into();
            self.navigate(Page::Runtimes, cx);
            self.push_toast(
                ToastKind::Info,
                "phpMyAdmin is disabled in this profile. Enable it in Runtimes → phpMyAdmin.",
                cx,
            );
            return;
        }
        open_url(&self.core.phpmyadmin_url(db_name));
    }

    pub fn is_catalog_item_installed(&self, item: &CatalogItem) -> bool {
        Self::catalog_item_installed_in(&self.discovery, item)
    }

    // --- Shell Layout Renderers ---

    fn render_sidebar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette();
        let running_count = self.services.iter().filter(|s| s.running).count();
        let open_bugs = self
            .bugs
            .iter()
            .filter(|b| b.status == "open" || b.status == "in_progress")
            .count();
        let active_tunnels = self.tunnel_status.active_tunnels.len();
        let app_ram = self
            .metrics
            .as_ref()
            .map(|m| format!("{:.1} MB", m.app_memory_mb))
            .unwrap_or_else(|| "—".into());
        let root_dir = self.config.active_profile().root_dir.clone();

        let nav_items: &[(Page, &str, &str, Option<String>)] = &[
            (Page::Dashboard, "layout-dashboard", "Dashboard", None),
            (
                Page::Sites,
                "globe",
                "Sites",
                if !self.sites.is_empty() {
                    Some(if active_tunnels > 0 {
                        format!("{} • {} LIVE", self.sites.len(), active_tunnels)
                    } else {
                        self.sites.len().to_string()
                    })
                } else {
                    None
                },
            ),
            (Page::Runtimes, "layers", "Runtimes", None),
            (Page::Databases, "database", "Databases", None),
            (Page::Monitor, "activity", "Monitoring", None),
            (
                Page::Debug,
                "bug",
                "Debug & Bugs",
                if open_bugs > 0 {
                    Some(open_bugs.to_string())
                } else {
                    None
                },
            ),
            (Page::Migration, "arrow-left-right", "Migration", None),
            (Page::Settings, "settings", "Settings", None),
        ];

        let sb_w = self.sidebar_width();
        div()
            .w(px(sb_w))
            .h_full()
            .flex_shrink_0()
            .bg(p.sidebar)
            .border_r_1()
            .border_color(p.border)
            .flex()
            .flex_col()
            .justify_between()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .child(
                        // Brand header
                        div()
                            .px(px(16.))
                            .py(px(16.))
                            .flex()
                            .items_center()
                            .gap(px(11.))
                            .child(brand_icon("neolocalserver", None, 34., p))
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .child(
                                        div()
                                            .text_size(px(14.5))
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(p.text)
                                            .child("NeoLocalServer"),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap(px(5.))
                                            .mt(px(2.))
                                            .child(status_dot(
                                                if running_count > 0 { p.success } else { p.muted },
                                                6.5,
                                            ))
                                            .child(
                                                div()
                                                    .text_size(px(11.))
                                                    .text_color(p.muted)
                                                    .child(SharedString::from(format!(
                                                        "v{} • {} active",
                                                        env!("CARGO_PKG_VERSION"),
                                                        running_count
                                                    ))),
                                            ),
                                    ),
                            ),
                    )
                    .child(
                        // Nav items
                        div()
                            .px(px(10.))
                            .mt(px(4.))
                            .flex()
                            .flex_col()
                            .gap(px(3.))
                            .children(nav_items.iter().map(|(page, glyph, label, badge)| {
                                let active = self.active_page == *page;
                                let page_val = *page;
                                let nav_key = format!("nav-{label}");
                                let nav_key_cb = nav_key.clone();
                                let mut item = div()
                                    .id(SharedString::from(nav_key.clone()))
                                    .on_hover(move |hovered, window, _cx| {
                                        if set_icon_hovered(&nav_key_cb, *hovered) {
                                            window.refresh();
                                        }
                                    })
                                    .px(px(11.))
                                    .py(px(8.5))
                                    .rounded(px(9.))
                                    .cursor_pointer()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .bg(if active { p.accent } else { rgba(0x00000000).into() })
                                    .text_color(if active { p.accent_text } else { p.text_secondary })
                                    .hover(move |s| {
                                        if active {
                                            s.bg(p.accent_hover)
                                        } else {
                                            s.bg(p.hover)
                                        }
                                    })
                                    .on_click(cx.listener(move |this, _ev, _w, cx| {
                                        this.navigate(page_val, cx);
                                    }))
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap(px(10.))
                                            .child(animated_icon(
                                                &nav_key,
                                                glyph,
                                                15.5,
                                                if active { p.accent_text } else { p.muted },
                                            ))
                                            .child(
                                                div()
                                                    .text_size(px(13.))
                                                    .font_weight(if active {
                                                        FontWeight::SEMIBOLD
                                                    } else {
                                                        FontWeight::MEDIUM
                                                    })
                                                    .child(*label),
                                            ),
                                    );
                                if let Some(b) = badge {
                                    item = item.child(
                                        div()
                                            .px(px(6.5))
                                            .py(px(1.5))
                                            .rounded(px(6.))
                                            .bg(if active {
                                                rgba(0xffffff2c).into()
                                            } else {
                                                p.elevated
                                            })
                                            .text_size(px(10.5))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(if active { p.accent_text } else { p.muted })
                                            .child(SharedString::from(b.clone())),
                                    );
                                }
                                item
                            })),
                    ),
            )
            .child(
                // Footer metrics + non-overlapping live busy indicator
                div()
                    .px(px(14.))
                    .py(px(12.))
                    .border_t_1()
                    .border_color(p.border)
                    .flex()
                    .flex_col()
                    .gap(px(5.))
                    .when_some(self.busy_label.clone(), |el, msg| {
                        el.child(
                            div()
                                .w_full()
                                .px(px(8.))
                                .py(px(5.))
                                .mb(px(2.))
                                .rounded(px(7.))
                                .bg(p.accent_soft)
                                .border_1()
                                .border_color(p.accent)
                                .flex()
                                .items_center()
                                .gap(px(6.))
                                .overflow_hidden()
                                .child(spinner_canvas(self.anim_phase, 12.5, p.accent))
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w(px(0.))
                                        .text_size(px(11.))
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(p.accent)
                                        .overflow_hidden()
                                        .whitespace_nowrap()
                                        .child(SharedString::from(msg)),
                                ),
                        )
                    })
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .text_color(p.muted)
                                    .child("App RAM (Native)"),
                            )
                            .child(
                                div()
                                    .font_family("JetBrains Mono")
                                    .text_size(px(11.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(p.success)
                                    .child(SharedString::from(app_ram)),
                            ),
                    )
                    .child({
                        let lan_ip = self
                            .metrics
                            .as_ref()
                            .map(|m| m.lan_ip.clone())
                            .unwrap_or_else(|| "127.0.0.1".into());
                        let ip_copy = lan_ip.clone();
                        div()
                            .id("sidebar-lan-ip")
                            .flex()
                            .items_center()
                            .justify_between()
                            .cursor_pointer()
                            .rounded(px(5.))
                            .py(px(1.))
                            .hover(move |s| s.bg(p.hover))
                            .on_click(cx.listener(move |this, _ev, _w, cx| {
                                this.copy_text(ip_copy.clone(), "LAN IP", cx);
                            }))
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .text_color(p.muted)
                                    .child("LAN IP"),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(4.))
                                    .child(
                                        div()
                                            .font_family("JetBrains Mono")
                                            .text_size(px(11.))
                                            .text_color(p.text_secondary)
                                            .child(SharedString::from(lan_ip)),
                                    )
                                    .child(icon("copy", 10.5, p.muted)),
                            )
                    })
                    .child(
                        div()
                            .font_family("JetBrains Mono")
                            .text_size(px(10.5))
                            .text_color(p.muted)
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .child(SharedString::from(root_dir)),
                    ),
            )
    }

    fn render_topbar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette();
        let profile = self.config.active_profile();
        let php_label = self
            .discovery
            .php
            .iter()
            .find(|r| r.is_active)
            .or_else(|| self.discovery.php.last())
            .map(|r| {
                let ts = match r.thread_safe {
                    Some(true) => " (TS)",
                    Some(false) => " (NTS)",
                    None => "",
                };
                format!("PHP {}{}", r.version, ts)
            })
            .unwrap_or_else(|| "No PHP".into());
        let has_update = self
            .update_info
            .as_ref()
            .map(|u| u.has_update)
            .unwrap_or(false);
        let latest_ver = self
            .update_info
            .as_ref()
            .map(|u| u.latest_version.clone())
            .unwrap_or_default();

        let compact_top = self.viewport_w < 1140.0;
        let pma_installed = self.is_phpmyadmin_installed();
        let pma_ready = self.is_phpmyadmin_ready();

        let mut right = div().flex().items_center().gap(px(6.)).flex_shrink_0();

        // Show Updates button ONLY when a newer GitHub release is available
        if has_update {
            right = right.child(
                btn_accent_soft(
                    "top-update-pill",
                    "circle-arrow-up",
                    SharedString::from(format!("Update v{latest_ver}")),
                    p,
                )
                .on_click(cx.listener(|this, _ev, _w, cx| {
                    this.active_modal = Some(ActiveModal::Updates);
                    cx.notify();
                })),
            );
        }

        // 1-click Localhost + phpMyAdmin shortcuts right beside each other, plus responsive quick actions
        right = right
            .child(
                btn_accent_soft("top-localhost", "external-link", "localhost", p).on_click(
                    cx.listener(|this, _ev, _w, _cx| {
                        open_url(&this.core.localhost_url());
                    }),
                ),
            )
            .child(
                div()
                    .id("top-phpmyadmin")
                    .px(px(9.5))
                    .py(px(5.))
                    .rounded(px(7.))
                    .cursor_pointer()
                    .bg(if pma_ready { p.elevated } else { p.warning_soft })
                    .border_1()
                    .border_color(if pma_ready { p.border } else { p.warning })
                    .text_color(if pma_ready { p.text } else { p.warning })
                    .text_size(px(12.))
                    .font_weight(FontWeight::MEDIUM)
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .hover(move |s| {
                        if pma_ready {
                            s.bg(p.hover).border_color(p.border_strong)
                        } else {
                            s.bg(p.warning_soft)
                        }
                    })
                    .on_click(cx.listener(|this, _ev, _w, cx| {
                        this.open_or_prompt_phpmyadmin(None, cx);
                    }))
                    .child(brand_icon("phpmyadmin", None, 16., p))
                    .child(if pma_installed { "phpMyAdmin" } else { "Install pMA" }),
            );

        // Icon-only Hosts, Terminal, and WWW quick triggers (LAN IP moved under App RAM in sidebar)
        right = right
            .child(icon_btn("top-hosts", "file-text", p).on_click(cx.listener(
                |this, _ev, _w, cx| {
                    this.active_modal = Some(ActiveModal::Hosts);
                    this.load_hosts_async();
                    cx.notify();
                },
            )))
            .child(icon_btn("top-term", "terminal", p).on_click(cx.listener(
                |this, _ev, _w, cx| {
                    let prof = this.core.active_profile();
                    if let Err(e) = services::open_terminal_with_env(&prof, None) {
                        this.push_toast(ToastKind::Error, e, cx);
                    }
                },
            )))
            .child(icon_btn("top-www", "folder-open", p).on_click(cx.listener(
                |this, _ev, _w, cx| {
                    let prof = this.core.active_profile();
                    if let Err(e) = open_in_explorer(&prof.document_root) {
                        this.push_toast(ToastKind::Error, e, cx);
                    }
                },
            )))
            .child(div().w(px(1.)).h(px(18.)).mx(px(2.)).bg(p.border))
            .child(
                div()
                    .id("top-shutdown")
                    .on_hover(move |hovered, window, _cx| {
                        if set_icon_hovered("top-shutdown", *hovered) {
                            window.refresh();
                        }
                    })
                    .w(px(30.))
                    .h(px(30.))
                    .rounded(px(8.))
                    .bg(p.elevated)
                    .border_1()
                    .border_color(p.border)
                    .cursor_pointer()
                    .flex()
                    .items_center()
                    .justify_center()
                    .hover(move |s| s.bg(p.danger_soft).border_color(p.danger))
                    .active(|s| s.opacity(0.82))
                    .on_click(cx.listener(|this, _ev, _w, cx| {
                        this.active_modal = Some(ActiveModal::ConfirmShutdown);
                        cx.notify();
                    }))
                    .child(animated_icon("top-shutdown", "power", 14.5, p.danger)),
            );

        div()
            .h(px(54.))
            .w_full()
            .flex_shrink_0()
            .px(px(if compact_top { 14. } else { 20. }))
            .bg(p.sidebar)
            .border_b_1()
            .border_color(p.border)
            .flex()
            .items_center()
            .justify_between()
            .gap(px(8.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(7.))
                    .flex_1()
                    .min_w(px(0.))
                    .overflow_hidden()
                    .child(
                        // Profile dropdown trigger (captures click position for exact anchoring)
                        div()
                            .id("dd-profile-btn")
                            .px(px(10.))
                            .py(px(5.5))
                            .rounded(px(8.))
                            .bg(p.elevated)
                            .border_1()
                            .border_color(p.border)
                            .text_color(p.text)
                            .text_size(px(12.5))
                            .font_weight(FontWeight::MEDIUM)
                            .cursor_pointer()
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .hover(move |s| s.bg(p.hover).border_color(p.border_strong))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, ev: &gpui::MouseDownEvent, _w, cx| {
                                    cx.stop_propagation();
                                    let x: f32 = ev.position.x.into();
                                    let y: f32 = ev.position.y.into();
                                    this.open_dropdown = if matches!(
                                        this.open_dropdown,
                                        Some(TopDropdown::Profile { .. })
                                    ) {
                                        None
                                    } else {
                                        Some(TopDropdown::Profile { x, y })
                                    };
                                    cx.notify();
                                }),
                            )
                            .child(
                                div()
                                    .max_w(px(if compact_top { 120. } else { 180. }))
                                    .overflow_hidden()
                                    .whitespace_nowrap()
                                    .child(SharedString::from(profile.name.clone())),
                            )
                            .child(icon("chevron-down", 13., p.muted)),
                    )
                    .child(
                        // PHP quick switcher trigger
                        div()
                            .id("dd-php-btn")
                            .px(px(9.5))
                            .py(px(5.5))
                            .rounded(px(8.))
                            .bg(p.elevated)
                            .border_1()
                            .border_color(p.border)
                            .text_color(p.text)
                            .text_size(px(12.))
                            .font_weight(FontWeight::MEDIUM)
                            .cursor_pointer()
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .hover(move |s| s.bg(p.hover).border_color(p.border_strong))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, ev: &gpui::MouseDownEvent, _w, cx| {
                                    cx.stop_propagation();
                                    let x: f32 = ev.position.x.into();
                                    let y: f32 = ev.position.y.into();
                                    this.open_dropdown = if matches!(
                                        this.open_dropdown,
                                        Some(TopDropdown::Php { .. })
                                    ) {
                                        None
                                    } else {
                                        Some(TopDropdown::Php { x, y })
                                    };
                                    cx.notify();
                                }),
                            )
                            .child(brand_icon("php", None, 19., p))
                            .child(SharedString::from(php_label))
                            .child(icon("chevron-down", 13., p.muted)),
                    ),
            )
            .child(right)
    }

    fn render_dropdown_overlay(&self, cx: &mut Context<Self>) -> Option<impl IntoElement> {
        let dd = self.open_dropdown.clone()?;
        let p = self.palette();
        let sb_w = self.sidebar_width();

        let (raw_x, raw_y, anchor_below_topbar, items): (
            f32,
            f32,
            bool,
            Vec<(String, bool, Box<dyn Fn(&mut NeoApp, &mut Context<NeoApp>)>)>,
        ) = match dd {
            TopDropdown::Profile { x, y } => {
                let cur = self.config.active_profile_id.clone();
                let list = self
                    .config
                    .profiles
                    .iter()
                    .map(|pr| {
                        let id = pr.id.clone();
                        let active = id == cur;
                        let label = format!("{}  ({})", pr.name, pr.root_dir);
                        let cb: Box<dyn Fn(&mut NeoApp, &mut Context<NeoApp>)> =
                            Box::new(move |app, cx| {
                                if !active {
                                    app.switch_profile_async(id.clone(), cx);
                                }
                            });
                        (label, active, cb)
                    })
                    .collect();
                (x, y, true, list)
            }
            TopDropdown::Php { x, y } => {
                let list = self
                    .discovery
                    .php
                    .iter()
                    .map(|r| {
                        let fname = r.folder_name.clone();
                        let ts = match r.thread_safe {
                            Some(true) => " [TS]",
                            Some(false) => " [NTS]",
                            None => "",
                        };
                        let label = format!("PHP {}{ts} — {}", r.version, r.folder_name);
                        let active = r.is_active;
                        let cb: Box<dyn Fn(&mut NeoApp, &mut Context<NeoApp>)> =
                            Box::new(move |app, cx| {
                                app.switch_runtime_version_async("php".into(), fname.clone(), cx);
                            });
                        (label, active, cb)
                    })
                    .collect();
                (x, y, true, list)
            }
            TopDropdown::ServiceVersion { ref service_id, x, y } => {
                let entries = match service_id.as_str() {
                    "apache" => &self.discovery.apache,
                    "nginx" => &self.discovery.nginx,
                    "mysql" => &self.discovery.mysql,
                    "redis" => &self.discovery.redis,
                    "memcached" => &self.discovery.memcached,
                    "mailpit" => &self.discovery.mailpit,
                    "postgresql" => &self.discovery.postgresql,
                    "mongodb" => &self.discovery.mongodb,
                    _ => return None,
                };
                let sid = service_id.clone();
                let list = entries
                    .iter()
                    .map(|r| {
                        let fname = r.folder_name.clone();
                        let s_clone = sid.clone();
                        let active = r.is_active;
                        let cb: Box<dyn Fn(&mut NeoApp, &mut Context<NeoApp>)> =
                            Box::new(move |app, cx| {
                                app.switch_runtime_version_async(
                                    s_clone.clone(),
                                    fname.clone(),
                                    cx,
                                );
                            });
                        (r.folder_name.clone(), active, cb)
                    })
                    .collect();
                (x, y, false, list)
            }
            TopDropdown::SitePhp { ref site_name, x, y } => {
                let current = self
                    .sites
                    .iter()
                    .find(|s| s.name == *site_name)
                    .and_then(|s| s.php_version.clone());
                let ssl_on = self
                    .sites
                    .iter()
                    .find(|s| s.name == *site_name)
                    .map(|s| s.ssl_enabled)
                    .unwrap_or(true);
                let mut list: Vec<(
                    String,
                    bool,
                    Box<dyn Fn(&mut NeoApp, &mut Context<NeoApp>)>,
                )> = Vec::new();
                let sn0 = site_name.clone();
                list.push((
                    "Default PHP (Workspace)".into(),
                    current.is_none(),
                    Box::new(move |app, cx| {
                        app.update_site_php_override(&sn0, None, ssl_on, cx);
                    }),
                ));
                for r in &self.discovery.php {
                    let sn = site_name.clone();
                    let fname = r.folder_name.clone();
                    let active = current.as_deref() == Some(fname.as_str());
                    list.push((
                        format!("PHP {} ({})", r.version, r.folder_name),
                        active,
                        Box::new(move |app, cx| {
                            app.update_site_php_override(&sn, Some(fname.clone()), ssl_on, cx);
                        }),
                    ));
                }
                (x, y, false, list)
            }
        };

        // Compute anchored viewport-safe coordinates directly under the clicked box
        let menu_w: f32 = 280.0_f32.min((self.viewport_w - 24.0).max(200.0));
        let est_h: f32 = ((items.len() as f32) * 34.0 + 16.0).min(300.0);
        let max_left = (self.viewport_w - menu_w - 14.0).max(12.0);
        let left_px = if anchor_below_topbar {
            (raw_x - 42.0).clamp(sb_w + 10.0, max_left)
        } else {
            (raw_x - menu_w * 0.5).clamp(sb_w + 10.0, max_left)
        };
        let top_px = if anchor_below_topbar {
            50.0
        } else {
            let below = raw_y + 18.0;
            if below + est_h <= self.viewport_h - 14.0 {
                below.max(56.0)
            } else {
                (raw_y - est_h - 14.0).clamp(56.0, (self.viewport_h - est_h - 12.0).max(56.0))
            }
        };

        Some(
            div()
                .id("dropdown-backdrop")
                .absolute()
                .inset_0()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _ev, _w, cx| {
                        this.open_dropdown = None;
                        cx.notify();
                    }),
                )
                .child(
                    div()
                        .id("dropdown-menu-scroll")
                        .absolute()
                        .left(px(left_px))
                        .top(px(top_px))
                        .w(px(menu_w))
                        .max_h(px(300.))
                        .overflow_y_scroll()
                        .p(px(6.))
                        .rounded(px(10.))
                        .bg(p.card)
                        .border_1()
                        .border_color(p.border_strong)
                        .shadow_lg()
                        .flex()
                        .flex_col()
                        .gap(px(2.))
                        .on_mouse_down(MouseButton::Left, |_ev, _w, cx| {
                            cx.stop_propagation();
                        })
                        .children(items.into_iter().enumerate().map(|(idx, (label, active, cb))| {
                            div()
                                .id(SharedString::from(format!("dd-item-{idx}")))
                                .px(px(10.))
                                .py(px(7.))
                                .rounded(px(7.))
                                .cursor_pointer()
                                .bg(if active { p.accent_soft } else { rgba(0x00000000).into() })
                                .text_color(if active { p.accent } else { p.text })
                                .text_size(px(12.5))
                                .font_weight(if active {
                                    FontWeight::SEMIBOLD
                                } else {
                                    FontWeight::NORMAL
                                })
                                .hover(move |s| s.bg(p.hover))
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |this, _ev, _w, cx| {
                                        this.open_dropdown = None;
                                        cb(this, cx);
                                        cx.notify();
                                    }),
                                )
                                .flex()
                                .items_center()
                                .gap(px(7.))
                                .when(active, |el| el.child(icon("check", 13., p.accent)))
                                .child(SharedString::from(label))
                        })),
                ),
        )
    }

    pub fn update_site_php_override(
        &mut self,
        site_name: &str,
        php_version: Option<String>,
        ssl_enabled: bool,
        cx: &mut Context<Self>,
    ) {
        let sn = site_name.to_string();
        let core = Arc::clone(&self.core);
        let q = Arc::clone(&self.bg_queue);
        self.busy_label = Some(format!("Updating PHP for {sn}…"));
        cx.notify();
        runtime().spawn_blocking(move || {
            let (new_cfg, prof_clone) = {
                let mut cfg = core.config.lock().unwrap();
                let prof = cfg.active_profile_mut();
                let entry = prof.site_overrides.entry(sn.clone()).or_default();
                entry.php_version = php_version;
                entry.ssl_enabled = ssl_enabled;
                let cl = prof.clone();
                let _ = cfg.save();
                (cfg.clone(), cl)
            };
            let list = sites::scan_sites(&prof_clone);
            let _ = sites::regenerate_vhosts(&prof_clone, &list);
            let rel = match core.reload_running_web_server() {
                Some(Ok(_)) => " Web server reloaded.",
                _ => "",
            };
            let mut lock = q.lock().unwrap();
            lock.push(BgMsg::ConfigUpdated(new_cfg));
            lock.push(BgMsg::ClearBusy);
            lock.push(BgMsg::Toast(
                ToastKind::Success,
                format!("Updated PHP binding for {sn}.{rel}"),
            ));
            lock.push(BgMsg::RefreshAll);
        });
    }

    fn render_context_menu(&self, cx: &mut Context<Self>) -> Option<impl IntoElement> {
        let (x, y) = self.context_menu?;
        let p = self.palette();
        let actions: &[(&str, &str, &str)] = &[
            ("localhost", "globe", "Open localhost"),
            ("pma", "database", "Open phpMyAdmin"),
            ("refresh", "refresh-cw", "Refresh Workspace"),
            ("sync", "shield-check", "Sync Sites, Hosts & HTTPS"),
            ("hosts", "file-text", "Edit Windows Hosts"),
            ("term", "terminal", "Open Terminal (Active PATH)"),
            ("www", "folder-open", "Open WWW Folder"),
        ];

        Some(
            div()
                .id("ctx-menu-backdrop")
                .absolute()
                .inset_0()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _ev, _w, cx| {
                        this.context_menu = None;
                        cx.notify();
                    }),
                )
                .child(
                    div()
                        .absolute()
                        .left(px(x.clamp(8.0, (self.viewport_w - 246.0).max(8.0))))
                        .top(px(y.clamp(8.0, (self.viewport_h - 250.0).max(8.0))))
                        .w(px(236.))
                        .p(px(5.))
                        .rounded(px(10.))
                        .bg(p.card)
                        .border_1()
                        .border_color(p.border_strong)
                        .flex()
                        .flex_col()
                        .gap(px(2.))
                        .children(actions.iter().map(|(id, ico, label)| {
                            let act = (*id).to_string();
                            div()
                                .id(SharedString::from(format!("ctx-{id}")))
                                .px(px(10.))
                                .py(px(6.5))
                                .rounded(px(7.))
                                .text_size(px(12.5))
                                .text_color(p.text)
                                .cursor_pointer()
                                .flex()
                                .items_center()
                                .gap(px(9.))
                                .hover(move |s| s.bg(p.hover))
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |this, _ev, _w, cx| {
                                        this.context_menu = None;
                                        let prof = this.core.active_profile();
                                        match act.as_str() {
                                            "localhost" => open_url(&this.core.localhost_url()),
                                            "pma" => open_url(&this.core.phpmyadmin_url(None)),
                                            "refresh" => this.refresh_all(cx),
                                            "sync" => this.sync_sites_ssl_hosts_async(cx),
                                            "hosts" => {
                                                this.active_modal = Some(ActiveModal::Hosts);
                                                this.load_hosts_async();
                                            }
                                            "term" => {
                                                let _ = services::open_terminal_with_env(&prof, None);
                                            }
                                            "www" => {
                                                let _ = open_in_explorer(&prof.document_root);
                                            }
                                            _ => {}
                                        }
                                        cx.notify();
                                    }),
                                )
                                .child(icon(ico, 14., p.text_secondary))
                                .child(*label)
                        })),
                ),
        )
    }

    fn render_toasts(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette();
        div()
            .absolute()
            .right(px(18.))
            .bottom(px(18.))
            .flex()
            .flex_col()
            .gap(px(8.))
            .w(px(400.))
            .children(self.toasts.iter().map(|t| {
                let (border, fg, ico) = match t.kind {
                    ToastKind::Success => (p.success, p.success, "circle-check"),
                    ToastKind::Error => (p.danger, p.danger, "triangle-alert"),
                    ToastKind::Info => (p.accent, p.accent, "info"),
                };
                let tid = t.id;
                div()
                    .w_full()
                    .px(px(13.))
                    .py(px(10.))
                    .rounded(px(10.))
                    .bg(p.card)
                    .border_1()
                    .border_color(border)
                    .overflow_hidden()
                    .flex()
                    .items_start()
                    .justify_between()
                    .gap(px(10.))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .flex()
                            .items_start()
                            .gap(px(9.))
                            .child(div().pt(px(1.5)).flex_shrink_0().child(icon(ico, 15., fg)))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(px(0.))
                                    .text_size(px(12.))
                                    .line_height(px(17.))
                                    .text_color(p.text)
                                    .child(SharedString::from(t.message.clone())),
                            ),
                    )
                    .child(
                        div()
                            .id(SharedString::from(format!("toast-x-{tid}")))
                            .p(px(3.))
                            .rounded(px(5.))
                            .flex_shrink_0()
                            .cursor_pointer()
                            .hover(move |s| s.bg(p.hover))
                            .on_click(cx.listener(move |this, _ev, _w, cx| {
                                this.toasts.retain(|x| x.id != tid);
                                cx.notify();
                            }))
                            .child(icon("x", 13., p.muted)),
                    )
            }))
    }
}

impl Render for NeoApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let vp = window.viewport_size();
        self.viewport_w = f32::from(vp.width).max(320.0);
        self.viewport_h = f32::from(vp.height).max(320.0);
        self.animating_flag
            .store(self.is_animating(), Ordering::Relaxed);
        let p = self.palette();
        let pad_px = if self.viewport_w < 1020.0 { 14. } else { 22. };

        let content = match self.active_page {
            Page::Dashboard => pages::dashboard::render(self, cx).into_any_element(),
            Page::Sites => pages::sites::render(self, cx).into_any_element(),
            Page::Runtimes => pages::runtimes::render(self, cx).into_any_element(),
            Page::Databases => pages::databases::render(self, cx).into_any_element(),
            Page::Monitor => pages::monitor::render(self, cx).into_any_element(),
            Page::Debug => pages::debug_bugs::render(self, cx).into_any_element(),
            Page::Migration => pages::migration::render(self, cx).into_any_element(),
            Page::Settings => pages::settings::render(self, cx).into_any_element(),
        };

        div()
            .id("neo-root")
            .size_full()
            .bg(p.canvas)
            .text_color(p.text)
            .font_family("Inter")
            .relative()
            .flex()
            .drag_over::<ExternalPaths>(move |s, _, _, _| s.border_2().border_color(p.accent))
            .on_drop(cx.listener(|this, paths: &ExternalPaths, _w, cx| {
                this.handle_dropped_paths(paths.paths(), false, cx);
            }))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(|this, ev: &gpui::MouseDownEvent, _w, cx| {
                    let x: f32 = ev.position.x.into();
                    let y: f32 = ev.position.y.into();
                    this.open_dropdown = None;
                    this.context_menu = Some((x, y));
                    cx.notify();
                }),
            )
            .child(self.render_sidebar(cx))
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .h_full()
                    .flex()
                    .flex_col()
                    .child(self.render_topbar(cx))
                    .when(self.is_animating(), |el| {
                        el.child(indeterminate_bar(self.anim_phase, p.accent, 2.5, p))
                    })
                    .child(
                        div()
                            .id("neo-main-scroll")
                            .flex_1()
                            .min_h(px(0.))
                            .w_full()
                            .overflow_y_scroll()
                            .p(px(pad_px))
                            .child(content),
                    ),
            )
            .children(self.render_dropdown_overlay(cx))
            .children(modals::render_active_modal(self, cx))
            .children(self.render_context_menu(cx))
            .child(self.render_toasts(cx))
    }
}
