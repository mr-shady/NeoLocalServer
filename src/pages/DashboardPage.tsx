import { useState } from "react";
import {
  Play,
  Square,
  RotateCw,
  Globe,
  Database,
  Terminal,
  FolderOpen,
  ShieldCheck,
  Mail,
  FileCode2,
  ArrowRightLeft,
  Link2,
  ChevronDown,
  ChevronUp,
  FileText,
  ExternalLink,
} from "lucide-react";
import { openUrl } from "@tauri-apps/plugin-opener";
import { api } from "../api";
import type {
  AppConfig,
  DiscoveryResult,
  MigrationSource,
  RuntimeEntry,
  ServiceStatus,
  SystemMetrics,
} from "../types";

interface DashboardPageProps {
  config: AppConfig;
  services: ServiceStatus[];
  runtimes: DiscoveryResult | null;
  metrics: SystemMetrics | null;
  sitesCount: number;
  openBugsCount: number;
  laragonDetected: MigrationSource | null;
  busyService: string | null;
  onStartService: (id: string) => void;
  onStopService: (id: string) => void;
  onReloadService: (id: string) => void;
  onStartAll: () => void;
  onStopAll: () => void;
  onSwitchVersion: (category: string, folderName: string) => void;
  onLinkLaragon: (path: string) => void;
  onNavigate: (page: string) => void;
  onOpenHosts: () => void;
  onOpenVhosts: () => void;
  onToast: (kind: "success" | "error" | "info", msg: string) => void;
}

export function DashboardPage({
  config,
  services,
  runtimes,
  metrics,
  sitesCount,
  openBugsCount,
  laragonDetected,
  busyService,
  onStartService,
  onStopService,
  onReloadService,
  onStartAll,
  onStopAll,
  onSwitchVersion,
  onLinkLaragon,
  onNavigate,
  onOpenHosts,
  onOpenVhosts,
  onToast,
}: DashboardPageProps) {
  const [showAllServices, setShowAllServices] = useState(false);

  const profile =
    config.profiles.find((p) => p.id === config.active_profile_id) ?? config.profiles[0];
  const anyRunning = services.some((s) => s.running);
  const runningCount = services.filter((s) => s.running).length;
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
  const apacheSvc = services.find((s) => s.id === "apache");
  const pmaUrl = `http://localhost${apacheSvc && apacheSvc.port !== 80 ? `:${apacheSvc.port}` : ""}/phpmyadmin`;

  const runTool = async (fn: () => Promise<unknown>) => {
    try {
      await fn();
    } catch (e) {
      onToast("error", String(e));
    }
  };

  return (
    <div className="mx-auto max-w-6xl space-y-5">
      {/* Laragon Auto-Detect Banner */}
      {laragonDetected && !isAlreadyLinked && (
        <div
          className="flex flex-wrap items-center justify-between gap-3 rounded-xl border px-4 py-3"
          style={{ borderColor: "var(--border-strong)", backgroundColor: "var(--accent-soft)" }}
        >
          <div className="flex items-center gap-3">
            <div
              className="flex h-9 w-9 items-center justify-center rounded-lg"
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
              className="btn-accent inline-flex items-center gap-1.5 rounded-lg px-3 py-1.5 text-xs font-semibold"
            >
              <Link2 className="h-3.5 w-3.5" /> Link In-Place
            </button>
            <button
              onClick={() => onNavigate("migration")}
              className="inline-flex items-center gap-1.5 rounded-lg border px-3 py-1.5 text-xs font-medium"
              style={{ borderColor: "var(--border-strong)" }}
            >
              <ArrowRightLeft className="h-3.5 w-3.5" /> Migration Wizard
            </button>
          </div>
        </div>
      )}

      {/* Simple Hero Control Bar */}
      <div
        className="flex flex-wrap items-center justify-between gap-4 rounded-xl border p-5"
        style={{ backgroundColor: "var(--bg-card)", borderColor: "var(--border-subtle)" }}
      >
        <div>
          <div className="flex items-center gap-2.5">
            <span
              className={`h-2.5 w-2.5 rounded-full ${
                anyRunning ? "bg-emerald-500 shadow-[0_0_10px_#10b981]" : "bg-zinc-500"
              }`}
            />
            <h1 className="text-lg font-semibold tracking-tight">{profile.name}</h1>
            {profile.linked_from && (
              <span className="rounded-md bg-emerald-500/15 px-2 py-0.5 text-[11px] font-medium text-emerald-400">
                Linked: {profile.linked_from}
              </span>
            )}
          </div>
          <div className="mt-1.5 flex flex-wrap items-center gap-3 text-xs opacity-70">
            <span className="font-mono">{profile.root_dir}</span>
            <span>•</span>
            <span>{runningCount} running</span>
            <span>•</span>
            <button onClick={() => onNavigate("sites")} className="hover:text-emerald-400 hover:underline">
              {sitesCount} site(s)
            </button>
            {openBugsCount > 0 && (
              <>
                <span>•</span>
                <button onClick={() => onNavigate("debug")} className="text-amber-400 hover:underline">
                  {openBugsCount} open bug(s)
                </button>
              </>
            )}
          </div>
        </div>

        <div className="flex items-center gap-2">
          <button
            onClick={onStartAll}
            disabled={busyService !== null}
            className="btn-accent inline-flex items-center gap-1.5 rounded-lg px-4 py-2 text-xs font-semibold disabled:opacity-50"
          >
            <Play className="h-3.5 w-3.5 fill-current" /> Start All
          </button>
          <button
            onClick={onStopAll}
            disabled={busyService !== null || !anyRunning}
            className="inline-flex items-center gap-1.5 rounded-lg border px-4 py-2 text-xs font-semibold transition hover:border-rose-500/60 hover:text-rose-500 disabled:opacity-40"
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
            className="inline-flex items-center gap-1.5 rounded-lg border px-3 py-2 text-xs font-medium disabled:opacity-40"
            style={{ borderColor: "var(--border-strong)" }}
          >
            <RotateCw className="h-3.5 w-3.5" /> Reload
          </button>
        </div>
      </div>

      {/* Services Grid */}
      <div>
        <div className="mb-2.5 flex items-center justify-between">
          <h2 className="text-xs font-semibold tracking-wider uppercase opacity-60">
            Services
          </h2>
          <div className="flex items-center gap-3 text-xs">
            <button onClick={onOpenVhosts} className="hover:underline" style={{ color: "var(--accent)" }}>
              Apache sites-enabled
            </button>
            <button onClick={() => onNavigate("runtimes")} className="opacity-70 hover:opacity-100">
              + Add Runtime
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
                className={`rounded-xl border p-4 transition ${
                  svc.running ? "border-emerald-500/40" : ""
                } ${!svc.installed ? "opacity-60" : ""}`}
                style={{
                  backgroundColor: "var(--bg-card)",
                  borderColor: svc.running ? undefined : "var(--border-subtle)",
                }}
              >
                <div className="flex items-start justify-between gap-2">
                  <div className="min-w-0">
                    <div className="flex items-center gap-2">
                      <span
                        className={`h-2.5 w-2.5 shrink-0 rounded-full ${
                          svc.running
                            ? "bg-emerald-500"
                            : svc.installed
                            ? "bg-zinc-500"
                            : "bg-zinc-700"
                        }`}
                      />
                      <span className="truncate text-sm font-semibold">{svc.name}</span>
                      {svc.ssl_enabled && (
                        <ShieldCheck className="h-3.5 w-3.5 text-emerald-500" />
                      )}
                    </div>
                    <div className="mt-1 flex flex-wrap items-center gap-1.5 font-mono text-[11px] opacity-65 tabular-nums">
                      <span>
                        :{svc.port}
                        {svc.ssl_port && svc.ssl_enabled ? `/${svc.ssl_port}` : ""}
                        {svc.ui_port ? `/${svc.ui_port}` : ""}
                      </span>
                      {svc.php_mode && (
                        <span className="rounded bg-emerald-500/15 px-1.5 py-0.5 font-sans text-[10px] font-medium text-emerald-400">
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

                  <button
                    disabled={!svc.installed || isBusy}
                    onClick={() =>
                      svc.running ? onStopService(svc.id) : onStartService(svc.id)
                    }
                    className={`relative h-5 w-9 shrink-0 rounded-full transition disabled:opacity-40 ${
                      svc.running ? "bg-emerald-600" : "bg-zinc-600/50"
                    }`}
                  >
                    <span
                      className={`absolute top-0.5 h-4 w-4 rounded-full bg-white shadow transition-all ${
                        svc.running ? "left-[18px]" : "left-0.5"
                      }`}
                    />
                  </button>
                </div>

                {opts.length > 0 && (
                  <select
                    value={svc.active_version ?? ""}
                    onChange={(e) => onSwitchVersion(svc.id, e.target.value)}
                    className="mt-3 w-full rounded-md border px-2 py-1.5 font-mono text-[11px] outline-none focus:border-emerald-500"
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
                  <div className="flex items-center gap-1">
                    {svc.id === "apache" && (
                      <button
                        onClick={onOpenVhosts}
                        className="rounded p-1 opacity-75 hover:bg-emerald-500/15 hover:text-emerald-400"
                        title="Apache Virtual Hosts"
                      >
                        <FileCode2 className="h-3.5 w-3.5" />
                      </button>
                    )}
                    {svc.id === "mailpit" && svc.ui_port && (
                      <button
                        onClick={() => openUrl(`http://localhost:${mailpitSvc?.ui_port ?? 8025}`)}
                        className="rounded p-1 opacity-75 hover:bg-emerald-500/15 hover:text-emerald-400"
                        title="Open Mailpit UI"
                      >
                        <ExternalLink className="h-3.5 w-3.5" />
                      </button>
                    )}
                    {svc.running && (
                      <button
                        onClick={() => onReloadService(svc.id)}
                        disabled={isBusy}
                        className="rounded p-1 opacity-75 hover:bg-emerald-500/15 hover:text-emerald-400"
                        title="Reload"
                      >
                        <RotateCw className={`h-3.5 w-3.5 ${isBusy ? "animate-spin" : ""}`} />
                      </button>
                    )}
                  </div>
                </div>
              </div>
            );
          })}
        </div>

        {extraServices.length > 0 && (
          <button
            onClick={() => setShowAllServices(!showAllServices)}
            className="mt-3 inline-flex items-center gap-1 text-xs opacity-65 hover:opacity-100"
          >
            {showAllServices ? <ChevronUp className="h-3.5 w-3.5" /> : <ChevronDown className="h-3.5 w-3.5" />}
            {showAllServices
              ? "Hide uninstalled services"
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
            onClick={() =>
              openUrl(`http://localhost${apacheSvc && apacheSvc.port !== 80 ? `:${apacheSvc.port}` : ""}`)
            }
            className="flex items-center gap-2 rounded-lg border px-3 py-2.5 text-xs font-medium transition hover:border-emerald-500/50"
            style={{ backgroundColor: "var(--bg-card)", borderColor: "var(--border-subtle)" }}
          >
            <Globe className="h-4 w-4 text-emerald-500" />
            Web
          </button>
          <button
            onClick={() => openUrl(pmaUrl)}
            className="flex items-center gap-2 rounded-lg border px-3 py-2.5 text-xs font-medium transition hover:border-emerald-500/50"
            style={{ backgroundColor: "var(--bg-card)", borderColor: "var(--border-subtle)" }}
          >
            <Database className="h-4 w-4 text-blue-500" />
            phpMyAdmin
          </button>
          <button
            onClick={() => runTool(() => api.openTerminal())}
            className="flex items-center gap-2 rounded-lg border px-3 py-2.5 text-xs font-medium transition hover:border-emerald-500/50"
            style={{ backgroundColor: "var(--bg-card)", borderColor: "var(--border-subtle)" }}
          >
            <Terminal className="h-4 w-4 text-amber-500" />
            Terminal
          </button>
          <button
            onClick={() => runTool(() => api.openPathInExplorer(profile.document_root))}
            className="flex items-center gap-2 rounded-lg border px-3 py-2.5 text-xs font-medium transition hover:border-emerald-500/50"
            style={{ backgroundColor: "var(--bg-card)", borderColor: "var(--border-subtle)" }}
          >
            <FolderOpen className="h-4 w-4 text-purple-400" />
            WWW Root
          </button>
          <button
            onClick={onOpenHosts}
            className="flex items-center gap-2 rounded-lg border px-3 py-2.5 text-xs font-medium transition hover:border-emerald-500/50"
            style={{ backgroundColor: "var(--bg-card)", borderColor: "var(--border-subtle)" }}
          >
            <FileText className="h-4 w-4 text-cyan-400" />
            Edit Hosts
          </button>
          <button
            onClick={onOpenVhosts}
            className="flex items-center gap-2 rounded-lg border px-3 py-2.5 text-xs font-medium transition hover:border-emerald-500/50"
            style={{ backgroundColor: "var(--bg-card)", borderColor: "var(--border-subtle)" }}
          >
            <FileCode2 className="h-4 w-4 text-rose-400" />
            VHosts
          </button>
          <button
            onClick={() => openUrl(`http://localhost:${mailpitSvc?.ui_port ?? 8025}`)}
            className="flex items-center gap-2 rounded-lg border px-3 py-2.5 text-xs font-medium transition hover:border-emerald-500/50"
            style={{ backgroundColor: "var(--bg-card)", borderColor: "var(--border-subtle)" }}
          >
            <Mail className="h-4 w-4 text-teal-400" />
            Mailpit
          </button>
        </div>
      </div>
    </div>
  );
}
