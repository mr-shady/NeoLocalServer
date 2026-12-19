import { useState } from "react";
import {
  Play,
  Square,
  RotateCw,
  Globe,
  Terminal,
  FolderOpen,
  ShieldCheck,
  ShieldAlert,
  FileCode2,
  ArrowRightLeft,
  Link2,
  ChevronDown,
  ChevronUp,
  FileText,
  ExternalLink,
  SlidersHorizontal,
  Radio,
  Plus,
} from "lucide-react";
import { openUrl } from "@tauri-apps/plugin-opener";
import { api } from "../api";
import { BrandIcon } from "../components/BrandIcons";
import type {
  AppConfig,
  DiscoveryResult,
  MigrationSource,
  RuntimeEntry,
  ServiceStatus,
  SslStatus,
  SystemMetrics,
  TunnelStatus,
} from "../types";

interface DashboardPageProps {
  config: AppConfig;
  services: ServiceStatus[];
  runtimes: DiscoveryResult | null;
  metrics: SystemMetrics | null;
  sslStatus: SslStatus | null;
  tunnelStatus: TunnelStatus | null;
  sitesCount: number;
  openBugsCount: number;
  laragonDetected: MigrationSource | null;
  busyService: string | null;
  localhostUrl: string;
  phpmyadminUrl: string;
  onStartService: (id: string) => void;
  onStopService: (id: string) => void;
  onReloadService: (id: string) => void;
  onStartAll: () => void;
  onStopAll: () => void;
  onSwitchVersion: (category: string, folderName: string) => void;
  onLinkLaragon: (path: string) => void;
  onNavigate: (page: string) => void;
  onOpenRuntimeCategory: (category: string) => void;
  onRefreshWorkspace: () => void;
  onOpenHosts: () => void;
  onOpenVhosts: () => void;
  onToast: (kind: "success" | "error" | "info", msg: string) => void;
}

export function DashboardPage({
  config,
  services,
  runtimes,
  metrics,
  sslStatus,
  tunnelStatus,
  sitesCount,
  openBugsCount,
  laragonDetected,
  busyService,
  localhostUrl,
  phpmyadminUrl,
  onStartService,
  onStopService,
  onReloadService,
  onStartAll,
  onStopAll,
  onSwitchVersion,
  onLinkLaragon,
  onNavigate,
  onOpenRuntimeCategory,
  onRefreshWorkspace,
  onOpenHosts,
  onOpenVhosts,
  onToast,
}: DashboardPageProps) {
  const [showAllServices, setShowAllServices] = useState(false);
  const [trustingSsl, setTrustingSsl] = useState(false);

  const profile =
    config.profiles.find((p) => p.id === config.active_profile_id) ?? config.profiles[0];
  const anyRunning = services.some((s) => s.running);
  const runningCount = services.filter((s) => s.running).length;
  const activeTunnels = tunnelStatus?.active_tunnels ?? [];
  const activePhp = runtimes?.php.find((p) => p.is_active) ?? runtimes?.php[0] ?? null;
  const isAlreadyLinked = config.profiles.some(
    (p) => laragonDetected && p.root_dir.toLowerCase() === laragonDetected.path.toLowerCase()
  );

  const primaryServices = services.filter((s) => s.installed || s.enabled || s.running);
  const extraServices = services.filter((s) => !s.installed && !s.enabled && !s.running);
  const visibleServices = showAllServices
    ? [...primaryServices, ...extraServices]
    : primaryServices;

  const versionsFor = (svcId: string): RuntimeEntry[] => {
    if (!runtimes) return [];
    const map: Record<string, RuntimeEntry[]> = {
      apache: runtimes.apache,
      nginx: runtimes.nginx,
      mysql: runtimes.mysql,
      redis: runtimes.redis,
      memcached: runtimes.memcached,
      mailpit: runtimes.mailpit,
      postgresql: runtimes.postgresql,
      mongodb: runtimes.mongodb,
    };
    return map[svcId] ?? [];
  };

  const mailpitSvc = services.find((s) => s.id === "mailpit");
  const webSslEnabled = services.some((s) => (s.id === "apache" || s.id === "nginx") && s.ssl_enabled);

  const runTool = async (fn: () => Promise<unknown>) => {
    try {
      await fn();
    } catch (e) {
      onToast("error", String(e));
    }
  };

  const handleTrustSsl = async () => {
    setTrustingSsl(true);
    try {
      const m = await api.trustRootCa();
      await api.regenerateSslCerts().catch(() => {});
      onToast("success", `${m} Reload your web server to activate trusted HTTPS.`);
      onRefreshWorkspace();
    } catch (e) {
      onToast("error", String(e));
    } finally {
      setTrustingSsl(false);
    }
  };

  return (
    <div className="mx-auto max-w-6xl space-y-5">
      {/* HTTPS Root CA Trust Prompt (only shown when HTTPS is enabled but current CA isn't trusted yet) */}
      {webSslEnabled && sslStatus && !sslStatus.ca_trusted && (
        <div
          className="flex flex-wrap items-center justify-between gap-3 rounded-2xl border px-4 py-3 text-xs"
          style={{
            borderColor: "rgba(245, 158, 11, 0.45)",
            backgroundColor: "rgba(245, 158, 11, 0.09)",
          }}
        >
          <div className="flex items-center gap-3">
            <div className="flex h-9 w-9 shrink-0 items-center justify-center rounded-xl bg-amber-500/15 text-amber-400">
              <ShieldAlert className="h-4.5 w-4.5" />
            </div>
            <div>
              <div className="font-semibold text-amber-300">
                Local HTTPS Root CA Needs Trust Refresh
              </div>
              <div className="mt-0.5 opacity-80">
                Trust NeoLocalServer&apos;s current Root CA so <span className="font-mono">https://localhost</span> and <span className="font-mono">*.test</span> load without browser certificate warnings.
              </div>
            </div>
          </div>
          <button
            onClick={handleTrustSsl}
            disabled={trustingSsl}
            className="btn-accent shrink-0 rounded-xl px-3.5 py-2 text-xs font-semibold disabled:opacity-50"
          >
            {trustingSsl ? "Installing CA…" : "Trust Root CA (1-Click)"}
          </button>
        </div>
      )}

      {/* Laragon Auto-Detect Banner */}
      {laragonDetected && !isAlreadyLinked && (
        <div
          className="flex flex-wrap items-center justify-between gap-3 rounded-2xl border px-4 py-3"
          style={{ borderColor: "var(--border-strong)", backgroundColor: "var(--accent-soft)" }}
        >
          <div className="flex items-center gap-3">
            <div
              className="flex h-9 w-9 items-center justify-center rounded-xl"
              style={{ backgroundColor: "var(--accent-soft)", color: "var(--accent)" }}
            >
              <Link2 className="h-4 w-4" />
            </div>
            <div>
              <div className="text-sm font-semibold">
                Laragon found at <span className="font-mono">{laragonDetected.path}</span>
              </div>
              <div className="text-xs opacity-75">
                Link in-place with zero copying or migrate your sites and MariaDB databases.
              </div>
            </div>
          </div>
          <div className="flex items-center gap-2">
            <button
              onClick={() => onLinkLaragon(laragonDetected.path)}
              className="btn-accent inline-flex items-center gap-1.5 rounded-xl px-3.5 py-1.5 text-xs font-semibold"
            >
              <Link2 className="h-3.5 w-3.5" /> Link In-Place
            </button>
            <button
              onClick={() => onNavigate("migration")}
              className="btn-surface inline-flex items-center gap-1.5 rounded-xl px-3.5 py-1.5 text-xs font-medium"
            >
              <ArrowRightLeft className="h-3.5 w-3.5" /> Migration Wizard
            </button>
          </div>
        </div>
      )}

      {/* Machined Hero Control Bar */}
      <div
        className="relative overflow-hidden rounded-2xl border p-5"
        style={{
          background:
            "radial-gradient(620px 220px at 90% -30%, var(--accent-soft), transparent 70%), var(--bg-card)",
          borderColor: "var(--border-subtle)",
        }}
      >
        <div className="flex flex-wrap items-center justify-between gap-4">
          <div>
            <div className="flex items-center gap-2.5">
              <span
                className={`h-2.5 w-2.5 rounded-full ${
                  anyRunning ? "bg-emerald-500 shadow-[0_0_12px_#10b981]" : "bg-zinc-500"
                }`}
              />
              <h1 className="text-lg font-bold tracking-tight">{profile.name}</h1>
              {profile.linked_from && (
                <span className="rounded-md bg-emerald-500/15 px-2 py-0.5 text-[11px] font-semibold text-emerald-400">
                  Linked: {profile.linked_from}
                </span>
              )}
              {activeTunnels.length > 0 && (
                <button
                  onClick={() => onNavigate("sites")}
                  className="inline-flex items-center gap-1 rounded-full bg-emerald-500/15 px-2.5 py-0.5 text-[11px] font-semibold text-emerald-400 hover:bg-emerald-500/25"
                >
                  <Radio className="h-3 w-3 animate-pulse" />
                  {activeTunnels.length} Public Tunnel{activeTunnels.length > 1 ? "s" : ""}
                </button>
              )}
            </div>
            <div className="mt-2 flex flex-wrap items-center gap-3 text-xs opacity-75">
              <span className="font-mono">{profile.root_dir}</span>
              <span>•</span>
              <span>{runningCount} running</span>
              <span>•</span>
              <button
                onClick={() => onNavigate("sites")}
                className="font-medium hover:text-[var(--accent)] hover:underline"
              >
                {sitesCount} site(s)
              </button>
              {activePhp && (
                <>
                  <span>•</span>
                  <button
                    onClick={() => onOpenRuntimeCategory("php")}
                    className="font-mono hover:text-[var(--accent)] hover:underline"
                  >
                    PHP {activePhp.version} ({activePhp.thread_safe ? "TS" : "NTS"})
                  </button>
                </>
              )}
              {openBugsCount > 0 && (
                <>
                  <span>•</span>
                  <button
                    onClick={() => onNavigate("debug")}
                    className="font-medium text-amber-400 hover:underline"
                  >
                    {openBugsCount} open bug(s)
                  </button>
                </>
              )}
            </div>
          </div>

          <div className="flex flex-wrap items-center gap-2">
            <button
              onClick={onStartAll}
              disabled={busyService !== null}
              className="btn-accent inline-flex items-center gap-1.5 rounded-xl px-4 py-2 text-xs font-semibold disabled:opacity-50"
            >
              <Play className="h-3.5 w-3.5 fill-current" /> Start All
            </button>
            <button
              onClick={onStopAll}
              disabled={busyService !== null || !anyRunning}
              className="inline-flex items-center gap-1.5 rounded-xl border px-4 py-2 text-xs font-semibold transition hover:border-rose-500/70 hover:bg-rose-500/10 hover:text-rose-400 disabled:opacity-40"
              style={{ borderColor: "var(--border-strong)" }}
            >
              <Square className="h-3.5 w-3.5 fill-current" /> Stop All
            </button>
            <button
              onClick={() =>
                onReloadService(
                  services.find((s) => s.id === "apache" && s.running) ? "apache" : "nginx"
                )
              }
              disabled={
                busyService !== null ||
                !services.some((s) => (s.id === "apache" || s.id === "nginx") && s.running)
              }
              className="btn-surface inline-flex items-center gap-1.5 rounded-xl px-3.5 py-2 text-xs font-medium disabled:opacity-40"
            >
              <RotateCw className="h-3.5 w-3.5" /> Reload
            </button>
          </div>
        </div>
      </div>

      {/* Services Grid with Official Brand Icons & Direct Runtime Settings Link */}
      <div>
        <div className="mb-3 flex items-center justify-between">
          <h2 className="text-xs font-semibold tracking-wider uppercase opacity-60">
            Services & Stack
          </h2>
          <div className="flex items-center gap-3 text-xs">
            <button
              onClick={onOpenVhosts}
              className="font-medium hover:underline"
              style={{ color: "var(--accent)" }}
            >
              Apache sites-enabled
            </button>
            <button
              onClick={() => onNavigate("runtimes")}
              className="inline-flex items-center gap-1 font-medium opacity-75 hover:text-[var(--accent)] hover:opacity-100"
            >
              <Plus className="h-3.5 w-3.5" /> Add Runtime
            </button>
          </div>
        </div>

        <div className="grid grid-cols-1 gap-3 md:grid-cols-2 lg:grid-cols-3">
          {visibleServices.map((svc) => {
            const m = metrics?.service_metrics.find((x) => x.id === svc.id);
            const opts = versionsFor(svc.id);
            const isBusy = busyService === svc.id;
            return (
              <div
                key={svc.id}
                className={`card-interactive rounded-2xl p-4 ${!svc.installed ? "opacity-70" : ""}`}
                style={{
                  borderColor: svc.running
                    ? "rgba(16, 185, 129, 0.45)"
                    : "var(--border-subtle)",
                }}
              >
                <div className="flex items-start justify-between gap-2">
                  <div className="flex min-w-0 items-start gap-3">
                    <BrandIcon
                      id={svc.id}
                      engine={svc.engine}
                      className="mt-0.5 h-9 w-9 shrink-0"
                    />
                    <div className="min-w-0">
                      <div className="flex items-center gap-1.5">
                        <span
                          className={`h-2 w-2 shrink-0 rounded-full ${
                            svc.running
                              ? "bg-emerald-500 shadow-[0_0_8px_#10b981]"
                              : svc.installed
                              ? "bg-zinc-500"
                              : "bg-zinc-700"
                          }`}
                        />
                        <span className="truncate text-sm font-semibold">{svc.name}</span>
                        {svc.ssl_enabled && (
                          <span title="HTTPS Enabled">
                            <ShieldCheck className="h-3.5 w-3.5 text-emerald-500" />
                          </span>
                        )}
                      </div>
                      <div className="mt-1 flex flex-wrap items-center gap-1.5 font-mono text-[11px] opacity-70 tabular-nums">
                        <span>
                          :{svc.port}
                          {svc.ssl_port && svc.ssl_enabled ? `/${svc.ssl_port}` : ""}
                          {svc.ui_port ? `/${svc.ui_port}` : ""}
                        </span>
                        {svc.php_mode && (
                          <span
                            className="rounded px-1.5 py-0.5 font-sans text-[10px] font-semibold"
                            style={{
                              backgroundColor: "var(--accent-soft)",
                              color: "var(--accent)",
                            }}
                          >
                            {svc.php_mode}
                          </span>
                        )}
                        {svc.external && (
                          <span className="rounded bg-amber-500/15 px-1.5 py-0.5 font-sans text-[10px] font-medium text-amber-400">
                            External
                          </span>
                        )}
                      </div>
                    </div>
                  </div>

                  <button
                    disabled={!svc.installed || isBusy}
                    onClick={() =>
                      svc.running ? onStopService(svc.id) : onStartService(svc.id)
                    }
                    className={`relative h-5.5 w-10 shrink-0 rounded-full transition disabled:opacity-40 ${
                      svc.running ? "bg-emerald-600" : "bg-zinc-600/55 hover:bg-zinc-500/70"
                    }`}
                    title={svc.running ? `Stop ${svc.name}` : `Start ${svc.name}`}
                  >
                    <span
                      className={`absolute top-0.5 h-4.5 w-4.5 rounded-full bg-white shadow transition-all ${
                        svc.running ? "left-[20px]" : "left-0.5"
                      }`}
                    />
                  </button>
                </div>

                {opts.length > 0 && (
                  <select
                    value={svc.active_version ?? ""}
                    onChange={(e) => onSwitchVersion(svc.id, e.target.value)}
                    className="mt-3 w-full rounded-lg border px-2.5 py-1.5 font-mono text-[11px] outline-none"
                    style={{
                      backgroundColor: "var(--bg-elevated)",
                      borderColor: "var(--border-subtle)",
                      color: "var(--text-primary)",
                    }}
                  >
                    {opts.map((o) => (
                      <option key={o.folder_name} value={o.folder_name}>
                        {o.folder_name}
                      </option>
                    ))}
                  </select>
                )}

                <div
                  className="mt-3 flex items-center justify-between border-t pt-2.5 text-[11px]"
                  style={{ borderColor: "var(--border-subtle)" }}
                >
                  <span className="font-mono opacity-65 tabular-nums">
                    {svc.running && m && m.memory_mb > 0
                      ? `${m.memory_mb.toFixed(1)} MB • ${m.cpu_percent.toFixed(1)}%`
                      : svc.running
                      ? `PID ${svc.pid ?? "—"}`
                      : svc.installed
                      ? "Ready"
                      : "Not installed"}
                  </span>
                  <div className="flex items-center gap-0.5">
                    {svc.id === "apache" && (
                      <button
                        onClick={onOpenVhosts}
                        className="icon-btn"
                        title="Apache Virtual Hosts"
                      >
                        <FileCode2 className="h-3.5 w-3.5" />
                      </button>
                    )}
                    {svc.id === "mailpit" && svc.ui_port && (
                      <button
                        onClick={() => openUrl(`http://localhost:${mailpitSvc?.ui_port ?? 8025}`)}
                        className="icon-btn"
                        title="Open Mailpit UI"
                      >
                        <ExternalLink className="h-3.5 w-3.5" />
                      </button>
                    )}
                    {svc.running && (
                      <button
                        onClick={() => onReloadService(svc.id)}
                        disabled={isBusy}
                        className="icon-btn"
                        title={`Reload ${svc.name}`}
                      >
                        <RotateCw className={`h-3.5 w-3.5 ${isBusy ? "animate-spin" : ""}`} />
                      </button>
                    )}
                    {/* Direct link to this service's Runtime Settings tab */}
                    <button
                      onClick={() => onOpenRuntimeCategory(svc.id)}
                      className="icon-btn"
                      title={`Configure ${svc.name} in Runtimes`}
                    >
                      <SlidersHorizontal className="h-3.5 w-3.5" />
                    </button>
                  </div>
                </div>
              </div>
            );
          })}
        </div>

        {extraServices.length > 0 && (
          <button
            onClick={() => setShowAllServices(!showAllServices)}
            className="mt-3 inline-flex items-center gap-1 rounded-lg px-2 py-1 text-xs opacity-70 hover:bg-[var(--accent-soft)] hover:text-[var(--accent)] hover:opacity-100"
          >
            {showAllServices ? <ChevronUp className="h-3.5 w-3.5" /> : <ChevronDown className="h-3.5 w-3.5" />}
            {showAllServices
              ? "Hide optional uninstalled services"
              : `Show ${extraServices.length} more optional services`}
          </button>
        )}
      </div>

      {/* Quick Tools Bar */}
      <div>
        <h2 className="mb-2.5 text-xs font-semibold tracking-wider uppercase opacity-60">
          Quick Tools
        </h2>
        <div className="grid grid-cols-2 gap-2.5 sm:grid-cols-4 lg:grid-cols-7">
          <button
            onClick={() => openUrl(localhostUrl)}
            className="card-interactive flex items-center gap-2.5 rounded-xl px-3 py-2.5 text-xs font-semibold"
          >
            <Globe className="h-4 w-4 text-[var(--accent)]" />
            Localhost
          </button>
          <button
            onClick={() => openUrl(phpmyadminUrl)}
            className="card-interactive flex items-center gap-2.5 rounded-xl px-3 py-2.5 text-xs font-semibold"
          >
            <BrandIcon id="phpmyadmin" className="h-4.5 w-4.5" />
            phpMyAdmin
          </button>
          <button
            onClick={() => runTool(() => api.openTerminal())}
            className="card-interactive flex items-center gap-2.5 rounded-xl px-3 py-2.5 text-xs font-semibold"
          >
            <Terminal className="h-4 w-4 text-amber-500" />
            Terminal
          </button>
          <button
            onClick={() => runTool(() => api.openPathInExplorer(profile.document_root))}
            className="card-interactive flex items-center gap-2.5 rounded-xl px-3 py-2.5 text-xs font-semibold"
          >
            <FolderOpen className="h-4 w-4 text-purple-400" />
            WWW Root
          </button>
          <button
            onClick={onOpenHosts}
            className="card-interactive flex items-center gap-2.5 rounded-xl px-3 py-2.5 text-xs font-semibold"
          >
            <FileText className="h-4 w-4 text-cyan-400" />
            Edit Hosts
          </button>
          <button
            onClick={onOpenVhosts}
            className="card-interactive flex items-center gap-2.5 rounded-xl px-3 py-2.5 text-xs font-semibold"
          >
            <FileCode2 className="h-4 w-4 text-rose-400" />
            VHosts
          </button>
          <button
            onClick={() => openUrl(`http://localhost:${mailpitSvc?.ui_port ?? 8025}`)}
            className="card-interactive flex items-center gap-2.5 rounded-xl px-3 py-2.5 text-xs font-semibold"
          >
            <BrandIcon id="mailpit" className="h-4.5 w-4.5" />
            Mailpit
          </button>
        </div>
      </div>
    </div>
  );
}
