export type ThemeMode = "cobalt" | "titanium" | "nord" | "tokyo" | "light" | "paper" | "system";

export interface ServicePortConfig {
  enabled: boolean;
  port: number;
  ssl_port?: number | null;
  ssl_enabled: boolean;
  ui_port?: number | null;
}

export interface ActiveVersions {
  apache?: string | null;
  nginx?: string | null;
  php?: string | null;
  mysql?: string | null;
  redis?: string | null;
  memcached?: string | null;
  mailpit?: string | null;
  nodejs?: string | null;
  python?: string | null;
  postgresql?: string | null;
  mongodb?: string | null;
}

export interface SiteOverride {
  custom_domain?: string | null;
  php_version?: string | null;
  ssl_enabled: boolean;
  doc_root_override?: string | null;
}

export interface Profile {
  id: string;
  name: string;
  root_dir: string;
  document_root: string;
  data_dir: string;
  ssl_dir?: string | null;
  etc_dir?: string | null;
  hostname_template: string;
  auto_vhosts: boolean;
  auto_sync_sites?: boolean;
  db_root_password?: string;
  phpmyadmin_enabled?: boolean;
  active_phpmyadmin?: string | null;
  linked_from?: string | null;
  services: Record<string, ServicePortConfig>;
  active_versions: ActiveVersions;
  site_overrides: Record<string, SiteOverride>;
}

export interface AppConfig {
  active_profile_id: string;
  profiles: Profile[];
  theme: ThemeMode;
  run_at_startup: boolean;
  minimize_to_tray: boolean;
  start_all_on_launch: boolean;
  auto_backup_hours: number;
  auto_check_updates?: boolean;
  last_seen_version?: string | null;
  setup_wizard_completed?: boolean;
  config_version?: number;
}

export interface RuntimeEntry {
  category: string;
  folder_name: string;
  version: string;
  path: string;
  executable: string;
  thread_safe?: boolean | null;
  engine?: string | null;
  has_ini: boolean;
  has_xdebug: boolean;
  is_active: boolean;
}

export interface DiscoveredTool {
  id: string;
  name: string;
  path: string;
  kind: string;
  url_path?: string | null;
}

export interface DiscoveryResult {
  root_dir: string;
  bin_dir: string;
  apache: RuntimeEntry[];
  nginx: RuntimeEntry[];
  php: RuntimeEntry[];
  mysql: RuntimeEntry[];
  redis: RuntimeEntry[];
  memcached: RuntimeEntry[];
  mailpit: RuntimeEntry[];
  postgresql: RuntimeEntry[];
  mongodb: RuntimeEntry[];
  nodejs: RuntimeEntry[];
  python: RuntimeEntry[];
  phpmyadmin: RuntimeEntry[];
  tools: DiscoveredTool[];
}

export interface BatchServiceResult {
  started: string[];
  skipped: string[];
  errors: string[];
  missing_services: string[];
}

export interface ServiceStatus {
  id: string;
  name: string;
  enabled: boolean;
  installed: boolean;
  running: boolean;
  external: boolean;
  pid?: number | null;
  uptime_secs: number;
  port: number;
  ssl_port?: number | null;
  ssl_enabled: boolean;
  ui_port?: number | null;
  active_version?: string | null;
  engine?: string | null;
  executable?: string | null;
  php_mode?: string | null;
}

export interface SiteInfo {
  name: string;
  domain: string;
  path: string;
  doc_root: string;
  framework: string;
  git_branch?: string | null;
  ssl_enabled: boolean;
  php_version?: string | null;
  url_http: string;
  url_https: string;
}

export interface SslStatus {
  ssl_dir: string;
  ca_exists: boolean;
  ca_trusted: boolean;
  site_cert_exists: boolean;
  ca_cert_path: string;
  site_cert_path: string;
  site_key_path: string;
}

export interface HostsInfo {
  path: string;
  managed_domains: string[];
  other_entries_count: number;
  raw_content: string;
}

export interface ServiceMetric {
  id: string;
  pid?: number | null;
  cpu_percent: number;
  memory_mb: number;
  uptime_secs: number;
}

export interface SystemMetrics {
  cpu_percent: number;
  cpu_count: number;
  memory_used_mb: number;
  memory_total_mb: number;
  memory_percent: number;
  disk_used_gb: number;
  disk_total_gb: number;
  disk_label: string;
  lan_ip: string;
  hostname: string;
  service_metrics: ServiceMetric[];
  app_memory_mb: number;
}

export interface ActivePort {
  protocol: string;
  local_address: string;
  port: number;
  pid: number;
  process_name: string;
  state: string;
  conflict_service?: string | null;
}

export interface LogSource {
  id: string;
  label: string;
  path: string;
  exists: boolean;
  size_bytes: number;
}

export interface LogEntry {
  id: string;
  timestamp?: string | null;
  level: string;
  source: string;
  message: string;
  file?: string | null;
  line?: number | null;
  stack_trace: string[];
}

export interface PhpExtension {
  name: string;
  dll: string;
  enabled: boolean;
}

export interface XdebugConfig {
  installed: boolean;
  enabled: boolean;
  mode: string;
  client_port: number;
  start_with_request: string;
  output_dir: string;
}

export interface PhpIniState {
  php_dir: string;
  ini_path: string;
  ini_exists: boolean;
  settings: Record<string, string>;
  extensions: PhpExtension[];
  xdebug: XdebugConfig;
}

export interface DiagnosticCheck {
  id: string;
  label: string;
  status: "ok" | "warning" | "error";
  detail: string;
}

export interface CompatIssue {
  file: string;
  message: string;
}

export interface CompatReport {
  site_name: string;
  php_version: string;
  files_scanned: number;
  issues: CompatIssue[];
}

export interface BugTicket {
  id: string;
  site_name: string;
  title: string;
  description: string;
  severity: "critical" | "high" | "medium" | "low";
  status: "open" | "in_progress" | "resolved" | "closed";
  tags: string[];
  file_path?: string | null;
  line_number?: number | null;
  log_excerpt?: string | null;
  php_version?: string | null;
  created_at: string;
  updated_at: string;
}

export interface CreateBugInput {
  site_name: string;
  title: string;
  description: string;
  severity: string;
  tags: string[];
  file_path?: string | null;
  line_number?: number | null;
  log_excerpt?: string | null;
  php_version?: string | null;
}

export interface BackupFile {
  file_name: string;
  path: string;
  db_name: string;
  size_bytes: number;
  created_at: string;
}

export interface CatalogItem {
  id: string;
  category: string;
  label: string;
  version: string;
  folder_name: string;
  url: string;
  note: string;
  recommended?: boolean;
  size_hint?: string;
}

export interface InstallProgress {
  item_id?: string;
  task: string;
  stage?: "downloading" | "extracting" | "configuring" | "done" | "error" | "cancelled";
  percent: number;
  message: string;
}

export interface MigrationSource {
  kind: string;
  path: string;
  label: string;
}

export interface MigrationInventory {
  kind: string;
  source_path: string;
  php_versions: string[];
  mysql_versions: string[];
  apache_versions: string[];
  nginx_versions: string[];
  extra_runtimes: string[];
  sites: string[];
  sites_bytes: number;
  db_dirs: string[];
  db_bytes: number;
  databases_found?: string[];
  db_engine_running?: boolean;
  vhosts_count: number;
  has_ssl: boolean;
}

export interface MigrationRequest {
  source_path: string;
  mode: "link" | "copy";
  destination_root?: string | null;
  profile_name: string;
  include_runtimes: boolean;
  include_sites: boolean;
  include_databases: boolean;
  include_vhosts: boolean;
}

export interface MigrationProgress {
  step: string;
  percent: number;
  message: string;
}

export interface MigrationSummary {
  mode: string;
  profile: Profile;
  items_copied: number;
  bytes_copied: number;
  skipped: number;
  warning?: string | null;
}

export interface RuntimeGuidance {
  category: string;
  recommended_build: string;
  reason: string;
  official_url: string;
  official_label: string;
}

export interface SystemRecommendations {
  os_arch: string;
  vc_runtime: string;
  web_server_mode: string;
  guidance: RuntimeGuidance[];
}

export interface ApacheConfigFile {
  name: string;
  path: string;
  kind: string;
  is_auto: boolean;
  size_bytes: number;
  editable: boolean;
}

export interface DatabaseOverview {
  running: boolean;
  engine: string;
  version: string;
  data_dir: string;
  live_databases: string[];
  offline_databases: string[];
  error?: string | null;
}

export interface SitesAutoSyncedPayload {
  added: string[];
  removed: string[];
  hosts_synced: boolean;
  total_sites: number;
}

export interface ReleaseEntry {
  version: string;
  name: string;
  published_at?: string | null;
  notes: string;
  html_url: string;
  download_url?: string | null;
  asset_size?: number | null;
}

export interface UpdateCheckResult {
  current_version: string;
  latest_version: string;
  has_update: boolean;
  download_url?: string | null;
  release_notes: string;
  releases: ReleaseEntry[];
  error?: string | null;
}

export interface UpdateProgress {
  percent: number;
  message: string;
}

export interface ActiveTunnelInfo {
  site_name: string;
  domain: string;
  local_url: string;
  public_url: string;
  provider: string;
  pid: number;
  started_at: string;
}

export interface TunnelStatus {
  cloudflared_installed: boolean;
  cloudflared_path?: string | null;
  active_tunnels: ActiveTunnelInfo[];
}

export interface TunnelProgress {
  percent: number;
  message: string;
}
