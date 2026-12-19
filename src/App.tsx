import { useCallback, useEffect, useRef, useState } from "react";
import {
  LayoutDashboard,
  Globe,
  Layers,
  Activity,
  Bug,
  Database,
  ArrowRightLeft,
  Settings,
  Terminal,
  FolderOpen,
  Copy,
  Check,
  FileText,
  ArrowUpCircle,
  ExternalLink,
  Radio,
} from "lucide-react";
import { listen } from "@tauri-apps/api/event";
import { openUrl } from "@tauri-apps/plugin-opener";
import { api } from "./api";
import { isThemeDark } from "./themes";
import { ToastContainer, type ToastItem } from "./components/Toast";
import { HostsModal } from "./components/HostsModal";
import { VhostModal } from "./components/VhostModal";
import { UpdatesModal } from "./components/UpdatesModal";
import { StackSetupWizard } from "./components/StackSetupWizard";
import { AppContextMenu, type ContextMenuPos } from "./components/AppContextMenu";
import { DashboardPage } from "./pages/DashboardPage";
import { SitesPage } from "./pages/SitesPage";
import { RuntimesPage } from "./pages/RuntimesPage";
import { MonitorPage } from "./pages/MonitorPage";
import { DebugBugsPage } from "./pages/DebugBugsPage";
import { DatabasesPage } from "./pages/DatabasesPage";
import { MigrationPage } from "./pages/MigrationPage";
import { SettingsPage } from "./pages/SettingsPage";
import type {
  AppConfig,
  BugTicket,
  DiscoveryResult,
  MigrationSource,
  ServiceStatus,
  SiteInfo,
  SitesAutoSyncedPayload,
  SslStatus,
  SystemMetrics,
  ThemeMode,
  TunnelStatus,
  UpdateCheckResult,
} from "./types";

type PageId =
  | "dashboard"
  | "sites"
  | "runtimes"
  | "monitor"
  | "debug"
  | "databases"
  | "migration"
  | "settings";

const NAV_ITEMS: { id: PageId; label: string; icon: typeof LayoutDashboard }[] = [
  { id: "dashboard", label: "Dashboard", icon: LayoutDashboard },
  { id: "sites", label: "Sites", icon: Globe },
  { id: "runtimes", label: "Runtimes", icon: Layers },
  { id: "databases", label: "Databases", icon: Database },
  { id: "monitor", label: "Monitoring", icon: Activity },
  { id: "debug", label: "Debug & Bugs", icon: Bug },
  { id: "migration", label: "Migration", icon: ArrowRightLeft },
  { id: "settings", label: "Settings", icon: Settings },
];

export default function App() {
  const [page, setPage] = useState<PageId>("dashboard");
  const [runtimesTab, setRuntimesTab] = useState<string>("php");
  const [config, setConfig] = useState<AppConfig | null>(null);
  const [services, setServices] = useState<ServiceStatus[]>([]);
  const [runtimes, setRuntimes] = useState<DiscoveryResult | null>(null);
  const [sites, setSites] = useState<SiteInfo[]>([]);
  const [bugs, setBugs] = useState<BugTicket[]>([]);
  const [sslStatus, setSslStatus] = useState<SslStatus | null>(null);
  const [tunnelStatus, setTunnelStatus] = useState<TunnelStatus | null>(null);
  const [metrics, setMetrics] = useState<SystemMetrics | null>(null);
  const [cpuHistory, setCpuHistory] = useState<number[]>([]);
  const [ramHistory, setRamHistory] = useState<number[]>([]);
  const [laragonDetected, setLaragonDetected] = useState<MigrationSource | null>(null);
  const [busyService, setBusyService] = useState<string | null>(null);
  const [compatSite, setCompatSite] = useState<string | null>(null);
  const [copiedIp, setCopiedIp] = useState(false);
  const [showHostsModal, setShowHostsModal] = useState(false);
  const [vhostDomain, setVhostDomain] = useState<string | null | undefined>(undefined);
  const [appVersion, setAppVersion] = useState("1.2.0");
  const [updateInfo, setUpdateInfo] = useState<UpdateCheckResult | null>(null);
  const [showUpdatesModal, setShowUpdatesModal] = useState(false);
  const [showSetupWizard, setShowSetupWizard] = useState(false);
  const [justUpdated, setJustUpdated] = useState(false);
  const [ctxMenu, setCtxMenu] = useState<ContextMenuPos | null>(null);
  const [toasts, setToasts] = useState<ToastItem[]>([]);
  const toastId = useRef(1);

  const pushToast = useCallback(
    (kind: "success" | "error" | "info", message: string) => {
      const id = toastId.current++;
      setToasts((prev) => [...prev.slice(-3), { id, kind, message }]);
      setTimeout(() => {
        setToasts((prev) => prev.filter((t) => t.id !== id));
      }, 4500);
    },
    []
  );

  // Apply 6-theme CSS data-theme attribute + Tailwind .dark class
  useEffect(() => {
    const mode: ThemeMode = config?.theme ?? "cobalt";
    const apply = () => {
      const dark = isThemeDark(mode);
      const effectiveTheme =
        mode === "system" ? (dark ? "cobalt" : "light") : mode;
      document.documentElement.setAttribute("data-theme", effectiveTheme);
      document.documentElement.classList.toggle("dark", dark);
    };
    apply();
    if (mode === "system") {
      const mq = window.matchMedia("(prefers-color-scheme: dark)");
      mq.addEventListener("change", apply);
      return () => mq.removeEventListener("change", apply);
    }
  }, [config?.theme]);

  // Suppress default WebView2 browser context menu and replace with native NeoLocalServer menu
  useEffect(() => {
    const onContextMenu = (e: MouseEvent) => {
      const target = e.target as HTMLElement | null;
      if (
        target &&
        (target.tagName === "INPUT" ||
          target.tagName === "TEXTAREA" ||
          target.isContentEditable)
      ) {
        return; // Keep native copy/paste menu inside text inputs
      }
      e.preventDefault();
      setCtxMenu({ x: e.clientX, y: e.clientY });
    };
    window.addEventListener("contextmenu", onContextMenu);
    return () => window.removeEventListener("contextmenu", onContextMenu);
  }, []);

  const refreshWorkspace = useCallback(async () => {
    try {
      const [cfg, rt, svc, st, bg, ssl, tun] = await Promise.all([
        api.getConfig(),
        api.discoverRuntimes(),
        api.getServicesStatus(),
        api.listSites(),
        api.listBugs(),
        api.getSslStatus(),
        api.getTunnelStatus(),
      ]);
      setConfig(cfg);
      setRuntimes(rt);
      setServices(svc);
      setSites(st);
      setBugs(bg);
      setSslStatus(ssl);
      setTunnelStatus(tun);
      return { cfg, rt, svc };
    } catch (e) {
      pushToast("error", String(e));
      return null;
    }
  }, [pushToast]);

  useEffect(() => {
    refreshWorkspace().then((res) => {
      if (!res) return;
      const hasCore =
        res.rt.php.length > 0 &&
        res.rt.mysql.length > 0 &&
        (res.rt.apache.length > 0 || res.rt.nginx.length > 0);
      if (!hasCore && !res.cfg.setup_wizard_completed) {
        setShowSetupWizard(true);
      }
    });
    api
      .detectMigrationSources()
      .then((list) => {
        setLaragonDetected(list.find((s) => s.kind === "laragon") ?? null);
      })
      .catch(() => {});

    Promise.all([api.getAppVersion(), api.getConfig()])
      .then(([ver, cfg]) => {
        setAppVersion(ver);
        if (cfg.last_seen_version && cfg.last_seen_version !== ver) {
          setJustUpdated(true);
          setShowUpdatesModal(true);
        } else if (!cfg.last_seen_version) {
          api.acknowledgeVersion().catch(() => {});
        }
        if (cfg.auto_check_updates !== false) {
          api
            .checkForUpdates()
            .then((res) => {
              setUpdateInfo(res);
              if (res.has_update) {
                pushToast("info", `Update available: v${res.latest_version}.`);
              }
            })
            .catch(() => {});
        }
      })
      .catch(() => {});

    const unlistenSites = listen<SitesAutoSyncedPayload>("sites-auto-synced", (e) => {
      api.listSites().then(setSites).catch(() => {});
      if (e.payload.added.length > 0) {
        const msg = e.payload.hosts_synced
          ? `Auto-configured new site(s): ${e.payload.added.join(", ")}`
          : `New site(s) detected: ${e.payload.added.join(", ")}. VHosts/SSL updated — click Sync Hosts to update Windows hosts.`;
        pushToast(e.payload.hosts_synced ? "success" : "info", msg);
      }
    });
    const unlistenUpdates = listen("open-updates-modal", () => {
      setJustUpdated(false);
      setShowUpdatesModal(true);
    });
    const unlistenAutoStarted = listen("services-auto-started", () => {
      api.getServicesStatus().then(setServices).catch(() => {});
      api.getSslStatus().then(setSslStatus).catch(() => {});
    });
    return () => {
      unlistenSites.then((f) => f());
      unlistenUpdates.then((f) => f());
      unlistenAutoStarted.then((f) => f());
    };
  }, [refreshWorkspace, pushToast]);

  useEffect(() => {
    const poll = async () => {
      try {
        const [m, svc, tun] = await Promise.all([
          api.getSystemMetrics(),
          api.getServicesStatus(),
          api.getTunnelStatus(),
        ]);
        setMetrics(m);
        setServices(svc);
        setTunnelStatus(tun);
        setCpuHistory((prev) => [...prev.slice(-59), m.cpu_percent]);
        setRamHistory((prev) => [...prev.slice(-59), m.memory_percent]);
      } catch {
        // ignore transient poll errors
      }
    };
    poll();
    const id = setInterval(poll, 1500);
    return () => clearInterval(id);
  }, []);

  const handleSwitchProfile = async (profileId: string) => {
    try {
      const cfg = await api.switchProfile(profileId);
      setConfig(cfg);
      await refreshWorkspace();
      pushToast("success", "Switched active profile.");
    } catch (e) {
      pushToast("error", String(e));
    }
  };

  const handleSwitchVersion = async (category: string, folderName: string) => {
    try {
      const cfg = await api.setActiveVersion(category, folderName);
      setConfig(cfg);
      const [rt, svc] = await Promise.all([
        api.discoverRuntimes(),
        api.getServicesStatus(),
      ]);
      setRuntimes(rt);
      setServices(svc);
      pushToast("success", `Active ${category} set to ${folderName}`);
    } catch (e) {
      pushToast("error", String(e));
    }
  };

  const handleStartService = async (id: string) => {
    setBusyService(id);
    try {
      pushToast("success", await api.startService(id));
      setServices(await api.getServicesStatus());
      api.getSslStatus().then(setSslStatus).catch(() => {});
    } catch (e) {
      pushToast("error", String(e));
    } finally {
      setBusyService(null);
    }
  };

  const handleStopService = async (id: string) => {
    setBusyService(id);
    try {
      pushToast("info", await api.stopService(id));
      setServices(await api.getServicesStatus());
    } catch (e) {
      pushToast("error", String(e));
    } finally {
      setBusyService(null);
    }
  };

  const handleReloadService = async (id: string) => {
    setBusyService(id);
    try {
      pushToast("success", await api.reloadService(id));
      setServices(await api.getServicesStatus());
    } catch (e) {
      pushToast("error", String(e));
    } finally {
      setBusyService(null);
    }
  };

  const handleStartAll = async () => {
    setBusyService("all");
    try {
      const res = await api.startAllServices();
      if (res.started.length > 0) {
        pushToast("success", res.started.join(" • "));
      }
      if (res.errors.length > 0) {
        pushToast("error", res.errors.join(" • "));
      }
      // Only auto-open the wizard if the user hasn't completed/dismissed it yet
      if (res.missing_services.length > 0 && !config?.setup_wizard_completed) {
        setShowSetupWizard(true);
      }
      if (
        res.started.length === 0 &&
        res.errors.length === 0 &&
        res.skipped.length > 0
      ) {
        pushToast("info", res.skipped.join(" • "));
      }
      setServices(await api.getServicesStatus());
      api.getSslStatus().then(setSslStatus).catch(() => {});
    } catch (e) {
      pushToast("error", String(e));
    } finally {
      setBusyService(null);
    }
  };

  const handleStopAll = async () => {
    setBusyService("all");
    try {
      const msgs = await api.stopAllServices();
      pushToast("info", msgs.join(" • ") || "Stopped running services.");
      setServices(await api.getServicesStatus());
    } catch (e) {
      pushToast("error", String(e));
    } finally {
      setBusyService(null);
    }
  };

  const handleLinkLaragon = async (path: string) => {
    try {
      await api.linkLaragonFolder(path);
      await refreshWorkspace();
      pushToast("success", `Linked directly to ${path} (zero-copy).`);
    } catch (e) {
      pushToast("error", String(e));
    }
  };

  const handleOpenRuntimeCategory = (category: string) => {
    setRuntimesTab(category);
    setPage("runtimes");
  };

  const copyLanIp = () => {
    const ip = metrics?.lan_ip ?? "127.0.0.1";
    navigator.clipboard.writeText(ip).catch(() => {});
    setCopiedIp(true);
    setTimeout(() => setCopiedIp(false), 1500);
  };

  if (!config) {
    return (
      <div className="flex h-full items-center justify-center text-xs opacity-70">
        Loading NeoLocalServer…
      </div>
    );
  }

  const activeProfile =
    config.profiles.find((p) => p.id === config.active_profile_id) ?? config.profiles[0];
  const openBugsCount = bugs.filter(
    (b) => b.status === "open" || b.status === "in_progress"
  ).length;
  const runningCount = services.filter((s) => s.running).length;
  const activeTunnelsCount = tunnelStatus?.active_tunnels.length ?? 0;

  // Smart localhost & phpMyAdmin URL based on active running/enabled web server
  const activeWebSvc =
    services.find((s) => s.id === "apache" && s.running) ??
    services.find((s) => s.id === "nginx" && s.running) ??
    services.find((s) => s.id === "apache" && s.enabled) ??
    services.find((s) => s.id === "nginx" && s.enabled) ??
    services.find((s) => s.id === "apache");
  const webPort = activeWebSvc?.port ?? 80;
  const useHttpsLocalhost = Boolean(activeWebSvc?.ssl_enabled && sslStatus?.ca_trusted);
  const sslPort = activeWebSvc?.ssl_port ?? 443;
  const localhostUrl = useHttpsLocalhost
    ? `https://localhost${sslPort !== 443 ? `:${sslPort}` : ""}`
    : `http://localhost${webPort !== 80 ? `:${webPort}` : ""}`;
  const phpmyadminUrl = `http://localhost${webPort !== 80 ? `:${webPort}` : ""}/phpmyadmin`;

  return (
    <div className="flex h-full overflow-hidden">
      {/* Sidebar */}
      <aside
        className="flex w-[220px] shrink-0 flex-col border-r"
        style={{
          backgroundColor: "var(--bg-sidebar)",
          borderColor: "var(--border-subtle)",
        }}
      >
        <div
          className="flex h-[56px] items-center gap-2.5 border-b px-4"
          style={{ borderColor: "var(--border-subtle)" }}
        >
          {/* Machined Server Prism logo emblem */}
          <svg viewBox="0 0 128 128" className="h-8 w-8 shrink-0" fill="none">
            <rect
              x="6"
              y="6"
              width="116"
              height="116"
              rx="27"
              fill="#0d1220"
              stroke="#94a3b8"
              strokeOpacity="0.45"
              strokeWidth="3.5"
            />
            <path d="M43 36 L85 92" stroke="#3b82f6" strokeWidth="14" strokeLinecap="round" />
            <path
              d="M43 36 L85 92"
              stroke="#dbeafe"
              strokeWidth="3.5"
              strokeLinecap="round"
              strokeOpacity="0.85"
            />
            <rect x="27" y="29" width="23" height="70" rx="6" fill="#e2e8f0" />
            <rect x="32.5" y="40" width="12" height="3.8" rx="1.9" fill="#0f172a" />
            <rect x="32.5" y="51" width="12" height="3.8" rx="1.9" fill="#0f172a" />
            <rect x="32.5" y="62" width="12" height="3.8" rx="1.9" fill="#0f172a" />
            <circle cx="38.5" cy="87" r="3.5" fill="#f59e0b" />
            <rect x="78" y="29" width="23" height="70" rx="6" fill="#cbd5e1" />
            <rect x="83.5" y="40" width="12" height="3.8" rx="1.9" fill="#0f172a" />
            <rect x="83.5" y="51" width="12" height="3.8" rx="1.9" fill="#0f172a" />
            <rect x="83.5" y="62" width="12" height="3.8" rx="1.9" fill="#0f172a" />
            <circle cx="89.5" cy="87" r="3.5" fill="#3b82f6" />
          </svg>
          <div className="min-w-0">
            <div className="truncate text-sm font-bold tracking-tight">NeoLocalServer</div>
            <div className="flex items-center gap-1.5 text-[10px] opacity-65">
              <span
                className={`h-1.5 w-1.5 rounded-full ${
                  runningCount > 0 ? "bg-emerald-500" : "bg-zinc-500"
                }`}
              />
              <span>
                v{appVersion} • {runningCount > 0 ? `${runningCount} active` : "Ready"}
              </span>
            </div>
          </div>
        </div>

        <nav className="flex-1 space-y-1 overflow-y-auto p-2.5">
          {NAV_ITEMS.map((item) => {
            const Icon = item.icon;
            const active = page === item.id;
            return (
              <button
                key={item.id}
                onClick={() => setPage(item.id)}
                className={`flex w-full items-center justify-between rounded-xl px-3 py-2 text-xs font-medium transition ${
                  active
                    ? "btn-accent"
                    : "opacity-75 hover:bg-[var(--accent-soft)] hover:text-[var(--accent)] hover:opacity-100"
                }`}
              >
                <span className="flex items-center gap-2.5">
                  <Icon className="h-4 w-4 shrink-0" />
                  {item.label}
                </span>
                {item.id === "sites" && (
                  <span className="flex items-center gap-1">
                    {activeTunnelsCount > 0 && (
                      <span
                        className={`inline-flex items-center gap-0.5 rounded px-1.5 py-0.5 font-mono text-[10px] ${
                          active ? "bg-white/20 text-white" : "bg-emerald-500/15 text-emerald-400"
                        }`}
                        title="Active Public Tunnels"
                      >
                        <Radio className="h-2.5 w-2.5" />
                        {activeTunnelsCount}
                      </span>
                    )}
                    {sites.length > 0 && (
                      <span
                        className={`rounded px-1.5 py-0.5 font-mono text-[10px] ${
                          active ? "bg-white/20" : "bg-zinc-500/15"
                        }`}
                      >
                        {sites.length}
                      </span>
                    )}
                  </span>
                )}
                {item.id === "debug" && openBugsCount > 0 && (
                  <span
                    className={`rounded px-1.5 py-0.5 font-mono text-[10px] ${
                      active ? "bg-white/20" : "bg-amber-500/20 text-amber-400"
                    }`}
                  >
                    {openBugsCount}
                  </span>
                )}
              </button>
            );
          })}
        </nav>

        <div
          className="border-t p-3 text-[10px] opacity-65"
          style={{ borderColor: "var(--border-subtle)" }}
        >
          <div className="flex items-center justify-between font-mono tabular-nums">
            <span>App RAM</span>
            <span>{metrics ? `${metrics.app_memory_mb.toFixed(1)} MB` : "—"}</span>
          </div>
          <div className="mt-1 truncate font-mono opacity-80">{activeProfile.root_dir}</div>
        </div>
      </aside>

      {/* Main Column */}
      <div className="flex min-w-0 flex-1 flex-col">
        <header
          className="flex h-[56px] shrink-0 items-center justify-between gap-3 border-b px-5"
          style={{
            backgroundColor: "var(--bg-sidebar)",
            borderColor: "var(--border-subtle)",
          }}
        >
          <div className="flex min-w-0 items-center gap-2">
            <select
              value={config.active_profile_id}
              onChange={(e) => handleSwitchProfile(e.target.value)}
              className="rounded-lg border px-2.5 py-1.5 text-xs font-medium outline-none"
              style={{
                backgroundColor: "var(--bg-elevated)",
                borderColor: "var(--border-subtle)",
                color: "var(--text-primary)",
              }}
              title="Active Environment Profile"
            >
              {config.profiles.map((p) => (
                <option key={p.id} value={p.id}>
                  {p.name}
                </option>
              ))}
            </select>

            {runtimes && runtimes.php.length > 0 && (
              <select
                value={activeProfile.active_versions.php ?? ""}
                onChange={(e) => handleSwitchVersion("php", e.target.value)}
                className="rounded-lg border px-2.5 py-1.5 font-mono text-[11px] outline-none"
                style={{
                  backgroundColor: "var(--bg-elevated)",
                  borderColor: "var(--border-subtle)",
                  color: "var(--text-primary)",
                }}
                title="Active PHP Version"
              >
                {runtimes.php.map((p) => (
                  <option key={p.folder_name} value={p.folder_name}>
                    PHP {p.version} ({p.thread_safe ? "TS" : "NTS"})
                  </option>
                ))}
              </select>
            )}
          </div>

          <div className="flex items-center gap-1.5">
            {/* 1-Click Localhost Button */}
            <button
              onClick={() => openUrl(localhostUrl)}
              className="btn-surface inline-flex items-center gap-1.5 rounded-lg px-2.5 py-1.5 text-[11px] font-semibold"
              title={`Open ${localhostUrl}`}
            >
              <Globe className="h-3.5 w-3.5 text-[var(--accent)]" />
              <span className="font-mono">localhost</span>
              <ExternalLink className="h-3 w-3 opacity-60" />
            </button>

            {/* Updates badge ONLY shown when a newer release exists */}
            {updateInfo?.has_update && (
              <button
                onClick={() => {
                  setJustUpdated(false);
                  setShowUpdatesModal(true);
                }}
                className="btn-accent relative inline-flex items-center gap-1.5 rounded-lg px-2.5 py-1.5 text-[11px] font-semibold"
                title={`Update available: v${updateInfo.latest_version}`}
              >
                <ArrowUpCircle className="h-3.5 w-3.5" />
                <span>Update v{updateInfo.latest_version}</span>
              </button>
            )}

            <button
              onClick={copyLanIp}
              className="btn-surface hidden items-center gap-1.5 rounded-lg px-2.5 py-1.5 font-mono text-[11px] sm:inline-flex"
              title="Copy LAN IP"
            >
              {copiedIp ? (
                <Check className="h-3 w-3 text-emerald-500" />
              ) : (
                <Copy className="h-3 w-3 opacity-75" />
              )}
              {metrics?.lan_ip ?? "127.0.0.1"}
            </button>

            <button
              onClick={() => setShowHostsModal(true)}
              className="btn-surface inline-flex items-center gap-1.5 rounded-lg px-2.5 py-1.5 text-[11px] font-medium"
              title="Edit Windows Hosts File"
            >
              <FileText className="h-3.5 w-3.5 text-[var(--accent)]" />
              <span className="hidden md:inline">Hosts</span>
            </button>

            <button
              onClick={() => api.openTerminal().catch((e) => pushToast("error", String(e)))}
              className="btn-surface rounded-lg p-1.5"
              title="Open Terminal (Active PATH)"
            >
              <Terminal className="h-3.5 w-3.5" />
            </button>
            <button
              onClick={() =>
                api
                  .openPathInExplorer(activeProfile.document_root)
                  .catch((e) => pushToast("error", String(e)))
              }
              className="btn-surface rounded-lg p-1.5"
              title="Open WWW Folder"
            >
              <FolderOpen className="h-3.5 w-3.5" />
            </button>
          </div>
        </header>

        <main className="flex-1 overflow-y-auto p-5">
          {page === "dashboard" && (
            <DashboardPage
              config={config}
              services={services}
              runtimes={runtimes}
              metrics={metrics}
              sslStatus={sslStatus}
              tunnelStatus={tunnelStatus}
              sitesCount={sites.length}
              openBugsCount={openBugsCount}
              laragonDetected={laragonDetected}
              busyService={busyService}
              localhostUrl={localhostUrl}
              phpmyadminUrl={phpmyadminUrl}
              onStartService={handleStartService}
              onStopService={handleStopService}
              onReloadService={handleReloadService}
              onStartAll={handleStartAll}
              onStopAll={handleStopAll}
              onSwitchVersion={handleSwitchVersion}
              onLinkLaragon={handleLinkLaragon}
              onNavigate={(p) => setPage(p as PageId)}
              onOpenRuntimeCategory={handleOpenRuntimeCategory}
              onRefreshWorkspace={refreshWorkspace}
              onOpenHosts={() => setShowHostsModal(true)}
              onOpenVhosts={() => setVhostDomain(null)}
              onToast={pushToast}
            />
          )}
          {page === "sites" && (
            <SitesPage
              sites={sites}
              runtimes={runtimes}
              services={services}
              tunnelStatus={tunnelStatus}
              lanIp={metrics?.lan_ip ?? "127.0.0.1"}
              onRefresh={refreshWorkspace}
              onInspectCompat={(siteName) => {
                setCompatSite(siteName);
                setPage("debug");
              }}
              onOpenVhost={(d) => setVhostDomain(d ?? null)}
              onToast={pushToast}
            />
          )}
          {page === "runtimes" && (
            <RuntimesPage
              config={config}
              runtimes={runtimes}
              initialCategory={runtimesTab}
              onCategoryChange={setRuntimesTab}
              onRefresh={refreshWorkspace}
              onSwitchVersion={handleSwitchVersion}
              onConfigChanged={(cfg) => {
                setConfig(cfg);
                refreshWorkspace();
              }}
              onOpenSetupWizard={() => setShowSetupWizard(true)}
              onToast={pushToast}
            />
          )}
          {page === "monitor" && (
            <MonitorPage
              metrics={metrics}
              cpuHistory={cpuHistory}
              ramHistory={ramHistory}
              services={services}
              onToast={pushToast}
            />
          )}
          {page === "debug" && (
            <DebugBugsPage
              sites={sites}
              runtimes={runtimes}
              bugs={bugs}
              initialCompatSite={compatSite}
              onBugsChanged={() => api.listBugs().then(setBugs).catch(() => {})}
              onToast={pushToast}
            />
          )}
          {page === "databases" && (
            <DatabasesPage
              services={services}
              phpmyadminUrl={phpmyadminUrl}
              onStartMysql={() => handleStartService("mysql")}
              onToast={pushToast}
            />
          )}
          {page === "migration" && (
            <MigrationPage onMigrated={refreshWorkspace} onToast={pushToast} />
          )}
          {page === "settings" && (
            <SettingsPage
              config={config}
              appVersion={appVersion}
              updateInfo={updateInfo}
              onUpdateInfoChanged={setUpdateInfo}
              onOpenUpdatesModal={() => {
                setJustUpdated(false);
                setShowUpdatesModal(true);
              }}
              onConfigSaved={(cfg) => {
                setConfig(cfg);
                refreshWorkspace();
              }}
              onOpenHosts={() => setShowHostsModal(true)}
              onOpenVhosts={() => setVhostDomain(null)}
              onToast={pushToast}
            />
          )}
        </main>
      </div>

      {ctxMenu && (
        <AppContextMenu
          pos={ctxMenu}
          onClose={() => setCtxMenu(null)}
          onOpenLocalhost={() => openUrl(localhostUrl)}
          onOpenPhpMyAdmin={() => openUrl(phpmyadminUrl)}
          onRefresh={() => {
            refreshWorkspace();
            pushToast("info", "Workspace refreshed.");
          }}
          onOpenTerminal={() => api.openTerminal().catch((e) => pushToast("error", String(e)))}
          onOpenWww={() =>
            api
              .openPathInExplorer(activeProfile.document_root)
              .catch((e) => pushToast("error", String(e)))
          }
          onOpenHosts={() => setShowHostsModal(true)}
          onSyncSites={() =>
            api
              .syncSitesHostsAndSsl()
              .then((m) => pushToast("success", m))
              .catch((e) => pushToast("error", String(e)))
          }
        />
      )}

      {showHostsModal && (
        <HostsModal onClose={() => setShowHostsModal(false)} onToast={pushToast} />
      )}
      {vhostDomain !== undefined && (
        <VhostModal
          initialDomain={vhostDomain}
          onClose={() => setVhostDomain(undefined)}
          onToast={pushToast}
        />
      )}
      {showUpdatesModal && (
        <UpdatesModal
          currentVersion={appVersion}
          initialResult={updateInfo}
          justUpdated={justUpdated}
          onClose={() => {
            setShowUpdatesModal(false);
            if (justUpdated) {
              setJustUpdated(false);
              api.acknowledgeVersion().catch(() => {});
            }
          }}
          onToast={pushToast}
        />
      )}
      {showSetupWizard && (
        <StackSetupWizard
          laragonDetected={laragonDetected}
          runtimes={runtimes}
          onFinished={async (startNow) => {
            setShowSetupWizard(false);
            await refreshWorkspace();
            if (startNow) {
              await handleStartAll();
            }
          }}
          onClose={() => setShowSetupWizard(false)}
          onToast={pushToast}
        />
      )}

      <ToastContainer
        toasts={toasts}
        onDismiss={(id) => setToasts((prev) => prev.filter((t) => t.id !== id))}
      />
    </div>
  );
}
