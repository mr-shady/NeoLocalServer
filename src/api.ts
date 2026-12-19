import { invoke } from "@tauri-apps/api/core";
import type {
  ActivePort,
  ActiveTunnelInfo,
  ApacheConfigFile,
  AppConfig,
  BackupFile,
  BatchServiceResult,
  BugTicket,
  CatalogItem,
  CompatReport,
  CreateBugInput,
  DatabaseOverview,
  DiagnosticCheck,
  DiscoveryResult,
  HostsInfo,
  LogEntry,
  LogSource,
  MigrationInventory,
  MigrationRequest,
  MigrationSource,
  MigrationSummary,
  PhpIniState,
  ReleaseEntry,
  ServiceStatus,
  SiteInfo,
  SslStatus,
  SystemMetrics,
  SystemRecommendations,
  ThemeMode,
  TunnelStatus,
  UpdateCheckResult,
  XdebugConfig,
} from "./types";

export const api = {
  getAppVersion: () => invoke<string>("get_app_version"),
  acknowledgeVersion: () => invoke<void>("acknowledge_version"),
  checkForUpdates: () => invoke<UpdateCheckResult>("check_for_updates"),
  getChangelog: () => invoke<ReleaseEntry[]>("get_changelog"),
  downloadAndInstallUpdate: (downloadUrl: string) =>
    invoke<string>("download_and_install_update", { downloadUrl }),
  getConfig: () => invoke<AppConfig>("get_config"),
  saveConfig: (config: AppConfig) => invoke<AppConfig>("save_config", { config }),
  setTheme: (theme: ThemeMode) => invoke<void>("set_theme", { theme }),
  switchProfile: (profileId: string) => invoke<AppConfig>("switch_profile", { profileId }),
  createStandaloneProfile: (name: string, rootDir: string) =>
    invoke<AppConfig>("create_standalone_profile", { name, rootDir }),
  deleteProfile: (profileId: string) => invoke<AppConfig>("delete_profile", { profileId }),
  setActiveVersion: (category: string, folderName: string) =>
    invoke<AppConfig>("set_active_version", { category, folderName }),
  linkLaragonFolder: (path: string) => invoke<AppConfig>("link_laragon_folder", { path }),

  discoverRuntimes: () => invoke<DiscoveryResult>("discover_runtimes"),
  getSystemRecommendations: () => invoke<SystemRecommendations>("get_system_recommendations"),
  getRuntimeCatalog: () => invoke<CatalogItem[]>("get_runtime_catalog"),
  installRuntimeZip: (category: string, zipPath: string, folderName: string) =>
    invoke<string>("install_runtime_zip", { category, zipPath, folderName }),
  installRuntimeFolder: (category: string, sourceFolder: string, folderName: string) =>
    invoke<string>("install_runtime_folder", { category, sourceFolder, folderName }),
  importStackFromLaragon: (laragonPath: string, categories: string[]) =>
    invoke<string[]>("import_stack_from_laragon", { laragonPath, categories }),
  cancelRuntimeInstall: () => invoke<void>("cancel_runtime_install"),
  applyPhpRecommended: (phpDir: string) =>
    invoke<string>("apply_php_recommended", { phpDir }),
  regenerateDefaultIndexPhp: () => invoke<string>("regenerate_default_index_php"),
  togglePhpmyadmin: (enabled: boolean) =>
    invoke<AppConfig>("toggle_phpmyadmin", { enabled }),
  setActivePhpmyadmin: (folderName: string) =>
    invoke<AppConfig>("set_active_phpmyadmin", { folderName }),
  configurePhpmyadminNow: () => invoke<string>("configure_phpmyadmin_now"),
  markSetupWizardDone: () => invoke<void>("mark_setup_wizard_done"),
  downloadRuntime: (category: string, url: string, folderName: string, itemId?: string) =>
    invoke<string>("download_runtime", {
      itemId: itemId ?? folderName,
      category,
      url,
      folderName,
    }),

  getServicesStatus: () => invoke<ServiceStatus[]>("get_services_status"),
  startService: (serviceId: string) => invoke<string>("start_service", { serviceId }),
  stopService: (serviceId: string) => invoke<string>("stop_service", { serviceId }),
  reloadService: (serviceId: string) => invoke<string>("reload_service", { serviceId }),
  startAllServices: () => invoke<BatchServiceResult>("start_all_services"),
  stopAllServices: () => invoke<string[]>("stop_all_services"),
  openTerminal: (workingDir?: string) => invoke<string>("open_terminal", { workingDir: workingDir ?? null }),
  openPathInExplorer: (path: string) => invoke<void>("open_path_in_explorer", { path }),
  launchTool: (exePath: string) => invoke<void>("launch_tool", { exePath }),

  listSites: () => invoke<SiteInfo[]>("list_sites"),
  listApacheConfigs: () => invoke<ApacheConfigFile[]>("list_apache_configs"),
  readTextFile: (path: string) => invoke<string>("read_text_file", { path }),
  saveApacheConfig: (path: string, content: string) =>
    invoke<string>("save_apache_config", { path, content }),
  resetAutoVhosts: () => invoke<string>("reset_auto_vhosts"),
  updateSiteOverride: (
    siteName: string,
    customDomain: string | null,
    phpVersion: string | null,
    sslEnabled: boolean
  ) =>
    invoke<string>("update_site_override", {
      siteName,
      customDomain,
      phpVersion,
      sslEnabled,
    }),
  createQuickApp: (name: string, template: string) =>
    invoke<SiteInfo>("create_quick_app", { name, template }),
  deleteSite: (name: string) => invoke<string>("delete_site", { name }),
  syncSitesHostsAndSsl: () => invoke<string>("sync_sites_hosts_and_ssl"),

  getSslStatus: () => invoke<SslStatus>("get_ssl_status"),
  trustRootCa: () => invoke<string>("trust_root_ca"),
  regenerateSslCerts: () => invoke<string>("regenerate_ssl_certs"),
  getHostsInfo: () => invoke<HostsInfo>("get_hosts_info"),
  syncHosts: () => invoke<string>("sync_hosts"),
  saveRawHosts: (content: string) => invoke<string>("save_raw_hosts", { content }),
  openHostsEditor: () => invoke<string>("open_hosts_editor"),

  getSystemMetrics: () => invoke<SystemMetrics>("get_system_metrics"),
  getActivePorts: () => invoke<ActivePort[]>("get_active_ports"),
  killProcess: (pid: number) => invoke<string>("kill_process", { pid }),

  listLogSources: () => invoke<LogSource[]>("list_log_sources"),
  readLogs: (sourceId: string, tailLines = 300) =>
    invoke<LogEntry[]>("read_logs", { sourceId, tailLines }),
  clearLog: (sourceId: string) => invoke<string>("clear_log", { sourceId }),
  getPhpIni: (phpDir: string) => invoke<PhpIniState>("get_php_ini", { phpDir }),
  togglePhpExtension: (phpDir: string, extName: string, enabled: boolean) =>
    invoke<void>("toggle_php_extension", { phpDir, extName, enabled }),
  savePhpSettings: (phpDir: string, settings: Record<string, string>) =>
    invoke<void>("save_php_settings", { phpDir, settings }),
  saveXdebugConfig: (phpDir: string, config: XdebugConfig) =>
    invoke<void>("save_xdebug_config", { phpDir, config }),
  runDiagnostics: () => invoke<DiagnosticCheck[]>("run_diagnostics"),
  scanPhpCompat: (siteName: string, phpFolder: string) =>
    invoke<CompatReport>("scan_php_compat", { siteName, phpFolder }),

  listBugs: () => invoke<BugTicket[]>("list_bugs"),
  createBug: (input: CreateBugInput) => invoke<BugTicket>("create_bug", { input }),
  updateBug: (input: {
    id: string;
    title?: string;
    description?: string;
    severity?: string;
    status?: string;
    tags?: string[];
    site_name?: string;
  }) => invoke<BugTicket>("update_bug", { input }),
  deleteBug: (id: string) => invoke<void>("delete_bug", { id }),
  exportBugsMd: () => invoke<string>("export_bugs_md"),

  listDatabases: () => invoke<string[]>("list_databases"),
  listDatabasesFull: () => invoke<DatabaseOverview>("list_databases_full"),
  createDatabase: (dbName: string) => invoke<string>("create_database", { dbName }),
  dropDatabase: (dbName: string) => invoke<string>("drop_database", { dbName }),
  backupDatabase: (dbName: string) => invoke<BackupFile>("backup_database", { dbName }),
  listDbBackups: () => invoke<BackupFile[]>("list_db_backups"),
  restoreDatabase: (dbName: string, sqlPath: string) =>
    invoke<string>("restore_database", { dbName, sqlPath }),
  openDatabaseInClient: (dbName: string) =>
    invoke<string>("open_database_in_client", { dbName }),

  getTunnelStatus: () => invoke<TunnelStatus>("get_tunnel_status"),
  installCloudflared: () => invoke<string>("install_cloudflared"),
  startTunnel: (siteName: string, domain: string, localPort?: number) =>
    invoke<ActiveTunnelInfo>("start_tunnel", {
      siteName,
      domain,
      localPort: localPort ?? null,
    }),
  stopTunnel: (siteName: string) => invoke<string>("stop_tunnel", { siteName }),

  detectMigrationSources: () => invoke<MigrationSource[]>("detect_migration_sources"),
  inspectMigrationSource: (path: string) =>
    invoke<MigrationInventory>("inspect_migration_source", { path }),
  executeMigration: (request: MigrationRequest) =>
    invoke<MigrationSummary>("execute_migration", { request }),
};

export function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1_048_576) return `${(bytes / 1024).toFixed(1)} KB`;
  if (bytes < 1_073_741_824) return `${(bytes / 1_048_576).toFixed(1)} MB`;
  return `${(bytes / 1_073_741_824).toFixed(2)} GB`;
}

export function formatUptime(secs: number): string {
  if (secs <= 0) return "—";
  const h = Math.floor(secs / 3600);
  const m = Math.floor((secs % 3600) / 60);
  const s = secs % 60;
  if (h > 0) return `${h}h ${m}m`;
  if (m > 0) return `${m}m ${s}s`;
  return `${s}s`;
}
