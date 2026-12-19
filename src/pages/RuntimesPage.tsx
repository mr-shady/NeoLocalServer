import { useEffect, useState } from "react";
import {
  Plus,
  Check,
  FolderOpen,
  Download,
  FileArchive,
  X,
  Save,
  RefreshCw,
  ExternalLink,
  Sparkles,
  FolderInput,
  Loader2,
  CheckCircle2,
  AlertCircle,
  Database,
} from "lucide-react";
import { open } from "@tauri-apps/plugin-dialog";
import { openUrl } from "@tauri-apps/plugin-opener";
import { listen } from "@tauri-apps/api/event";
import { api } from "../api";
import type {
  AppConfig,
  CatalogItem,
  DiscoveryResult,
  InstallProgress,
  PhpIniState,
  RuntimeEntry,
  SystemRecommendations,
} from "../types";

interface RuntimesPageProps {
  config: AppConfig;
  runtimes: DiscoveryResult | null;
  onRefresh: () => void;
  onSwitchVersion: (category: string, folderName: string) => void;
  onConfigChanged: (cfg: AppConfig) => void;
  onOpenSetupWizard: () => void;
  onToast: (kind: "success" | "error" | "info", msg: string) => void;
}

type ItemInstallState = "idle" | "queued" | "running" | "done" | "error";

const CATEGORIES = [
  { id: "php", label: "PHP" },
  { id: "mysql", label: "MariaDB / MySQL" },
  { id: "apache", label: "Apache" },
  { id: "nginx", label: "Nginx" },
  { id: "phpmyadmin", label: "phpMyAdmin" },
  { id: "redis", label: "Redis" },
  { id: "memcached", label: "Memcached" },
  { id: "mailpit", label: "Mailpit" },
  { id: "nodejs", label: "Node.js" },
  { id: "python", label: "Python" },
] as const;

export function RuntimesPage({
  config,
  runtimes,
  onRefresh,
  onSwitchVersion,
  onConfigChanged,
  onOpenSetupWizard,
  onToast,
}: RuntimesPageProps) {
  const [cat, setCat] = useState<string>("php");
  const [showAdd, setShowAdd] = useState(false);
  const [addTab, setAddTab] = useState<"catalog" | "zip" | "folder">("catalog");
  const [catalog, setCatalog] = useState<CatalogItem[]>([]);
  const [selectedIds, setSelectedIds] = useState<string[]>([]);
  const [itemStates, setItemStates] = useState<Record<string, ItemInstallState>>({});
  const [itemMsgs, setItemMsgs] = useState<Record<string, string>>({});
  const [recs, setRecs] = useState<SystemRecommendations | null>(null);
  const [zipCategory, setZipCategory] = useState("php");
  const [zipFolder, setZipFolder] = useState("");
  const [zipPath, setZipPath] = useState("");
  const [progress, setProgress] = useState<InstallProgress | null>(null);
  const [installing, setInstalling] = useState(false);

  const [iniState, setIniState] = useState<PhpIniState | null>(null);
  const [iniDraft, setIniDraft] = useState<Record<string, string>>({});
  const [extSearch, setExtSearch] = useState("");

  const profile =
    config.profiles.find((p) => p.id === config.active_profile_id) ?? config.profiles[0];

  useEffect(() => {
    api.getRuntimeCatalog().then(setCatalog).catch(() => {});
    api.getSystemRecommendations().then(setRecs).catch(() => {});
    const unlistenPromise = listen<InstallProgress>("runtime-progress", (e) => {
      const p = e.payload;
      setProgress(p);
      if (p.item_id) {
        setItemMsgs((prev) => ({ ...prev, [p.item_id!]: p.message }));
        if (p.stage === "done") {
          setItemStates((prev) => ({ ...prev, [p.item_id!]: "done" }));
        } else if (p.stage === "error") {
          setItemStates((prev) => ({ ...prev, [p.item_id!]: "error" }));
        } else {
          setItemStates((prev) => ({ ...prev, [p.item_id!]: "running" }));
        }
      }
    });
    return () => {
      unlistenPromise.then((f) => f());
    };
  }, []);

  const list: RuntimeEntry[] = runtimes
    ? ((runtimes as unknown as Record<string, RuntimeEntry[]>)[cat] ?? [])
    : [];

  const activePhp = runtimes?.php.find((p) => p.is_active) ?? runtimes?.php[0] ?? null;
  const catGuidance =
    cat === "phpmyadmin"
      ? {
          category: "phpmyadmin",
          recommended_build: "phpMyAdmin 5.2.x (All Languages ZIP)",
          reason:
            "Auto-configured with blowfish secret and MariaDB/MySQL host at http://localhost/phpmyadmin.",
          official_url: "https://www.phpmyadmin.net/downloads/",
          official_label: "phpmyadmin.net",
        }
      : recs?.guidance.find((g) => g.category === cat) ?? null;

  useEffect(() => {
    if (cat === "php" && activePhp) {
      api
        .getPhpIni(activePhp.path)
        .then((s) => {
          setIniState(s);
          setIniDraft(s.settings);
        })
        .catch(() => setIniState(null));
    }
  }, [cat, activePhp?.path]);

  const handlePickZip = async () => {
    const selected = await open({
      multiple: false,
      filters: [{ name: "ZIP Archive", extensions: ["zip"] }],
    });
    if (typeof selected === "string") {
      setZipPath(selected);
      const base = selected.split(/[/\\]/).pop()?.replace(/\.zip$/i, "") ?? "";
      if (!zipFolder && base) setZipFolder(base);
    }
  };

  const handlePickFolder = async () => {
    const selected = await open({ directory: true, multiple: false });
    if (typeof selected === "string") {
      setZipPath(selected);
      const base = selected.split(/[/\\]/).pop() ?? "";
      if (!zipFolder && base) setZipFolder(base);
    }
  };

  const handleInstallZip = async () => {
    if (!zipPath || !zipFolder.trim()) return;
    setInstalling(true);
    try {
      const msg =
        addTab === "folder"
          ? await api.installRuntimeFolder(zipCategory, zipPath, zipFolder.trim())
          : await api.installRuntimeZip(zipCategory, zipPath, zipFolder.trim());
      onToast("success", `${msg} Auto-configured ready to use.`);
      setShowAdd(false);
      setProgress(null);
      setZipPath("");
      setZipFolder("");
      onRefresh();
    } catch (e) {
      onToast("error", String(e));
    } finally {
      setInstalling(false);
    }
  };

  const installItemsSequentially = async (items: CatalogItem[]) => {
    if (items.length === 0) return;
    setInstalling(true);
    const queued: Record<string, ItemInstallState> = {};
    items.forEach((it) => {
      queued[it.id] = "queued";
    });
    setItemStates((prev) => ({ ...prev, ...queued }));

    let okCount = 0;
    let errCount = 0;
    for (const item of items) {
      setItemStates((prev) => ({ ...prev, [item.id]: "running" }));
      setItemMsgs((prev) => ({ ...prev, [item.id]: "Starting download…" }));
      try {
        await api.downloadRuntime(item.category, item.url, item.folder_name, item.id);
        setItemStates((prev) => ({ ...prev, [item.id]: "done" }));
        setItemMsgs((prev) => ({ ...prev, [item.id]: "Installed & auto-configured ✓" }));
        okCount++;
      } catch (e) {
        setItemStates((prev) => ({ ...prev, [item.id]: "error" }));
        setItemMsgs((prev) => ({ ...prev, [item.id]: String(e) }));
        errCount++;
      }
    }

    setInstalling(false);
    setSelectedIds([]);
    onRefresh();
    if (errCount === 0) {
      onToast("success", `Installed & configured ${okCount} module(s) ready to use!`);
    } else {
      onToast("error", `Installed ${okCount}, failed ${errCount}. Check item messages to retry.`);
    }
  };

  const toggleSelectItem = (id: string) => {
    setSelectedIds((prev) =>
      prev.includes(id) ? prev.filter((x) => x !== id) : [...prev, id]
    );
  };

  const handleToggleExt = async (name: string, enabled: boolean) => {
    if (!iniState) return;
    try {
      await api.togglePhpExtension(iniState.php_dir, name, enabled);
      setIniState({
        ...iniState,
        extensions: iniState.extensions.map((x) =>
          x.name === name ? { ...x, enabled } : x
        ),
      });
      onToast("success", `${enabled ? "Enabled" : "Disabled"} ext: ${name}`);
    } catch (e) {
      onToast("error", String(e));
    }
  };

  const handleSaveIniSettings = async () => {
    if (!iniState) return;
    try {
      await api.savePhpSettings(iniState.php_dir, iniDraft);
      onToast("success", "Saved php.ini settings (backup created).");
    } catch (e) {
      onToast("error", String(e));
    }
  };

  const handleTogglePma = async (enabled: boolean) => {
    try {
      const cfg = await api.togglePhpmyadmin(enabled);
      onConfigChanged(cfg);
      onToast("success", `phpMyAdmin alias ${enabled ? "enabled" : "disabled"}.`);
    } catch (e) {
      onToast("error", String(e));
    }
  };

  const handleSelectPma = async (folderName: string) => {
    try {
      const cfg = await api.setActivePhpmyadmin(folderName);
      onConfigChanged(cfg);
      onToast("success", `Active phpMyAdmin set to ${folderName}.`);
    } catch (e) {
      onToast("error", String(e));
    }
  };

  const apachePort = profile.services.apache?.port ?? 80;
  const pmaUrl = `http://localhost${apachePort !== 80 ? `:${apachePort}` : ""}/phpmyadmin`;

  return (
    <div className="space-y-4">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h1 className="text-lg font-semibold tracking-tight">Runtimes & Modules</h1>
          <p className="text-xs opacity-65">
            Detected system: <span className="font-mono">{recs?.os_arch ?? "x64"}</span> •{" "}
            <span className="font-mono">{recs?.vc_runtime ?? "Checking VC++…"}</span> •{" "}
            <span className="font-mono">{recs?.web_server_mode ?? ""}</span>
          </p>
        </div>
        <div className="flex flex-wrap items-center gap-2">
          <button
            onClick={onOpenSetupWizard}
            className="inline-flex items-center gap-1.5 rounded-lg border px-3 py-1.5 text-xs font-medium hover:opacity-100"
            style={{ borderColor: "var(--accent)", color: "var(--accent)" }}
          >
            <Sparkles className="h-3.5 w-3.5" /> Setup Wizard
          </button>
          <button
            onClick={onRefresh}
            className="inline-flex items-center gap-1.5 rounded-lg border px-3 py-1.5 text-xs font-medium"
            style={{ borderColor: "var(--border-strong)" }}
          >
            <RefreshCw className="h-3.5 w-3.5" /> Rescan
          </button>
          <button
            onClick={() => runtimes && api.openPathInExplorer(runtimes.bin_dir)}
            className="inline-flex items-center gap-1.5 rounded-lg border px-3 py-1.5 text-xs font-medium"
            style={{ borderColor: "var(--border-strong)" }}
          >
            <FolderOpen className="h-3.5 w-3.5" /> Open bin/
          </button>
          <button
            onClick={() => {
              setZipCategory(cat);
              setShowAdd(true);
            }}
            className="btn-accent inline-flex items-center gap-1.5 rounded-lg px-3 py-1.5 text-xs font-semibold"
          >
            <Plus className="h-3.5 w-3.5" /> Add Version
          </button>
        </div>
      </div>

      {/* Category Tabs */}
      <div className="flex flex-wrap gap-1 border-b pb-2" style={{ borderColor: "var(--border-subtle)" }}>
        {CATEGORIES.map((c) => {
          const count = runtimes
            ? ((runtimes as unknown as Record<string, RuntimeEntry[]>)[c.id] ?? []).length
            : 0;
          return (
            <button
              key={c.id}
              onClick={() => setCat(c.id)}
              className={`rounded-md px-3 py-1.5 text-xs font-medium transition ${
                cat === c.id ? "btn-accent" : "opacity-75 hover:bg-white/5 hover:opacity-100"
              }`}
            >
              {c.label}
              <span className="ml-1.5 font-mono text-[10px] opacity-75">{count}</span>
            </button>
          );
        })}
      </div>

      {/* Smart System-Aware Recommendation + Official Site */}
      {catGuidance && (
        <div
          className="flex flex-wrap items-center justify-between gap-3 rounded-xl border px-4 py-3 text-xs"
          style={{ borderColor: "var(--border-strong)", backgroundColor: "var(--accent-soft)" }}
        >
          <div className="flex items-start gap-2.5">
            <Sparkles className="mt-0.5 h-4 w-4 shrink-0" style={{ color: "var(--accent)" }} />
            <div>
              <div className="font-semibold">
                Recommended for your PC:{" "}
                <span className="font-mono" style={{ color: "var(--accent)" }}>
                  {catGuidance.recommended_build}
                </span>
              </div>
              <div className="mt-0.5 opacity-80">{catGuidance.reason}</div>
            </div>
          </div>
          <button
            onClick={() => openUrl(catGuidance.official_url)}
            className="btn-accent inline-flex shrink-0 items-center gap-1.5 rounded-lg px-3 py-1.5 font-semibold"
          >
            Official Site: {catGuidance.official_label}
            <ExternalLink className="h-3.5 w-3.5" />
          </button>
        </div>
      )}

      {/* Dedicated phpMyAdmin Control Card */}
      {cat === "phpmyadmin" && (
        <div
          className="flex flex-wrap items-center justify-between gap-3 rounded-xl border p-4 text-xs"
          style={{ backgroundColor: "var(--bg-card)", borderColor: "var(--border-subtle)" }}
        >
          <div className="flex items-center gap-3">
            <div
              className="flex h-9 w-9 items-center justify-center rounded-lg"
              style={{ backgroundColor: "var(--accent-soft)", color: "var(--accent)" }}
            >
              <Database className="h-4 w-4" />
            </div>
            <div>
              <div className="text-sm font-semibold">phpMyAdmin Web Interface</div>
              <div className="mt-0.5 font-mono text-[11px] opacity-65">
                {profile.phpmyadmin_enabled !== false
                  ? `Alias enabled at ${pmaUrl} (Apache & Nginx)`
                  : "Alias disabled"}
              </div>
            </div>
          </div>
          <div className="flex flex-wrap items-center gap-2">
            <label className="flex cursor-pointer items-center gap-2 rounded-lg border px-3 py-1.5" style={{ borderColor: "var(--border-subtle)" }}>
              <input
                type="checkbox"
                checked={profile.phpmyadmin_enabled !== false}
                onChange={(e) => handleTogglePma(e.target.checked)}
                className="accent-blue-500"
              />
              Enable /phpmyadmin
            </label>
            <button
              onClick={() =>
                api
                  .configurePhpmyadminNow()
                  .then((m) => onToast("success", m))
                  .catch((e) => onToast("error", String(e)))
              }
              className="rounded-lg border px-3 py-1.5 font-medium"
              style={{ borderColor: "var(--border-strong)" }}
            >
              Regen config.inc.php
            </button>
            <button
              onClick={() => openUrl(pmaUrl)}
              className="btn-accent inline-flex items-center gap-1.5 rounded-lg px-3 py-1.5 font-semibold"
            >
              Open UI <ExternalLink className="h-3.5 w-3.5" />
            </button>
          </div>
        </div>
      )}

      {/* Installed Versions */}
      <div className="grid grid-cols-1 gap-3 md:grid-cols-2 xl:grid-cols-3">
        {list.map((rt) => (
          <div
            key={rt.folder_name}
            className={`rounded-xl border p-4 transition ${
              rt.is_active ? "border-emerald-500/50 bg-emerald-500/5" : ""
            }`}
            style={{
              backgroundColor: rt.is_active ? undefined : "var(--bg-card)",
              borderColor: rt.is_active ? undefined : "var(--border-subtle)",
            }}
          >
            <div className="flex items-start justify-between gap-2">
              <div className="min-w-0">
                <div className="flex flex-wrap items-center gap-1.5">
                  <span className="font-mono text-sm font-semibold">{rt.version}</span>
                  {rt.thread_safe !== null && rt.thread_safe !== undefined && (
                    <span
                      className={`rounded px-1.5 py-0.5 text-[10px] font-semibold ${
                        rt.thread_safe
                          ? "bg-blue-500/15 text-blue-400"
                          : "bg-purple-500/15 text-purple-400"
                      }`}
                    >
                      {rt.thread_safe ? "TS" : "NTS"}
                    </span>
                  )}
                  {rt.engine && rt.category === "mysql" && (
                    <span className="rounded bg-amber-500/15 px-1.5 py-0.5 text-[10px] font-semibold uppercase text-amber-400">
                      {rt.engine}
                    </span>
                  )}
                  {rt.has_xdebug && (
                    <span className="rounded bg-cyan-500/15 px-1.5 py-0.5 text-[10px] font-medium text-cyan-400">
                      Xdebug
                    </span>
                  )}
                  {cat === "phpmyadmin" && (
                    <span
                      className={`rounded px-1.5 py-0.5 text-[10px] font-medium ${
                        rt.has_ini
                          ? "bg-emerald-500/15 text-emerald-400"
                          : "bg-amber-500/15 text-amber-400"
                      }`}
                    >
                      {rt.has_ini ? "Configured" : "Needs config"}
                    </span>
                  )}
                </div>
                <div className="mt-1 truncate font-mono text-[11px] opacity-60">
                  {rt.folder_name}
                </div>
              </div>
              {rt.is_active && (
                <span className="inline-flex items-center gap-1 rounded-full bg-emerald-500/20 px-2 py-0.5 text-[10px] font-semibold text-emerald-400">
                  <Check className="h-3 w-3" /> Active
                </span>
              )}
            </div>

            <div
              className="mt-3 flex items-center justify-between gap-2 border-t pt-2.5"
              style={{ borderColor: "var(--border-subtle)" }}
            >
              <button
                onClick={() => api.openPathInExplorer(rt.path)}
                className="inline-flex items-center gap-1 text-[11px] opacity-70 hover:opacity-100"
              >
                <FolderOpen className="h-3 w-3" /> Folder
              </button>
              {!rt.is_active && (
                <button
                  onClick={() =>
                    cat === "phpmyadmin"
                      ? handleSelectPma(rt.folder_name)
                      : onSwitchVersion(cat, rt.folder_name)
                  }
                  className="btn-accent rounded-md px-2.5 py-1 text-[11px] font-semibold"
                >
                  Set Active
                </button>
              )}
            </div>
          </div>
        ))}
        {list.length === 0 && (
          <div
            className="col-span-full rounded-xl border border-dashed p-8 text-center text-xs opacity-65"
            style={{ borderColor: "var(--border-strong)" }}
          >
            No {cat} versions found in <span className="font-mono">bin/{cat}/</span>. Click{" "}
            <strong>Add Version</strong> or <strong>Setup Wizard</strong> to install and auto-configure.
          </div>
        )}
      </div>

      {/* PHP INI & Extensions */}
      {cat === "php" && iniState && (
        <div
          className="rounded-xl border p-4"
          style={{ backgroundColor: "var(--bg-card)", borderColor: "var(--border-subtle)" }}
        >
          <div className="mb-3 flex flex-wrap items-center justify-between gap-2">
            <div>
              <h2 className="text-sm font-semibold">
                PHP Settings & Extensions — {activePhp?.folder_name}
              </h2>
              <p className="font-mono text-[11px] opacity-60">{iniState.ini_path}</p>
            </div>
            <button
              onClick={handleSaveIniSettings}
              className="btn-accent inline-flex items-center gap-1.5 rounded-lg px-3 py-1.5 text-xs font-semibold"
            >
              <Save className="h-3.5 w-3.5" /> Save Directives
            </button>
          </div>
          <div className="mb-4 grid grid-cols-2 gap-3 lg:grid-cols-4">
            {["memory_limit", "upload_max_filesize", "post_max_size", "max_execution_time"].map(
              (k) => (
                <div key={k}>
                  <label className="mb-1 block font-mono text-[11px] opacity-70">{k}</label>
                  <input
                    value={iniDraft[k] ?? ""}
                    onChange={(e) => setIniDraft({ ...iniDraft, [k]: e.target.value })}
                    className="w-full rounded-md border px-2.5 py-1.5 font-mono text-xs outline-none focus:border-blue-500"
                    style={{
                      backgroundColor: "var(--bg-elevated)",
                      borderColor: "var(--border-subtle)",
                    }}
                  />
                </div>
              )
            )}
          </div>
          <div className="mb-2 flex items-center justify-between">
            <span className="text-xs font-semibold opacity-75">
              Extensions ({iniState.extensions.filter((e) => e.enabled).length} /{" "}
              {iniState.extensions.length} enabled)
            </span>
            <input
              value={extSearch}
              onChange={(e) => setExtSearch(e.target.value)}
              placeholder="Filter extensions…"
              className="rounded-md border px-2.5 py-1 text-xs outline-none focus:border-blue-500"
              style={{
                backgroundColor: "var(--bg-elevated)",
                borderColor: "var(--border-subtle)",
              }}
            />
          </div>
          <div className="grid max-h-56 grid-cols-2 gap-1.5 overflow-y-auto pr-1 sm:grid-cols-3 lg:grid-cols-5">
            {iniState.extensions
              .filter((e) => e.name.toLowerCase().includes(extSearch.toLowerCase()))
              .map((ext) => (
                <label
                  key={ext.name}
                  className="flex cursor-pointer items-center gap-2 rounded-md border px-2.5 py-1.5 text-xs"
                  style={{
                    backgroundColor: ext.enabled ? "rgba(16,185,129,0.08)" : "var(--bg-elevated)",
                    borderColor: ext.enabled ? "rgba(16,185,129,0.35)" : "var(--border-subtle)",
                  }}
                >
                  <input
                    type="checkbox"
                    checked={ext.enabled}
                    onChange={(e) => handleToggleExt(ext.name, e.target.checked)}
                    className="accent-emerald-500"
                  />
                  <span className="truncate font-mono text-[11px]">{ext.name}</span>
                </label>
              ))}
          </div>
        </div>
      )}

      {/* Official Links Quick Directory */}
      {recs && (
        <div
          className="rounded-xl border p-4"
          style={{ backgroundColor: "var(--bg-card)", borderColor: "var(--border-subtle)" }}
        >
          <h2 className="mb-3 text-xs font-semibold tracking-wider uppercase opacity-60">
            Official Download Sites
          </h2>
          <div className="grid grid-cols-2 gap-2 sm:grid-cols-3 lg:grid-cols-5">
            {recs.guidance.map((g) => (
              <button
                key={g.category}
                onClick={() => openUrl(g.official_url)}
                className="flex items-center justify-between gap-2 rounded-lg border px-3 py-2 text-left text-xs transition hover:border-blue-500/50"
                style={{ backgroundColor: "var(--bg-elevated)", borderColor: "var(--border-subtle)" }}
              >
                <div className="min-w-0">
                  <div className="font-semibold capitalize">
                    {g.category === "mysql" ? "MariaDB" : g.category}
                  </div>
                  <div className="truncate font-mono text-[10px] opacity-60">
                    {g.official_label}
                  </div>
                </div>
                <ExternalLink className="h-3.5 w-3.5 shrink-0 opacity-60" />
              </button>
            ))}
          </div>
        </div>
      )}

      {/* Multi-Select Add Runtime or Module Modal */}
      {showAdd && (
        <div
          className="fixed inset-0 z-50 flex items-center justify-center bg-black/65 p-4 backdrop-blur-xs"
          onClick={() => !installing && setShowAdd(false)}
        >
          <div
            onClick={(e) => e.stopPropagation()}
            className="flex max-h-[88vh] w-full max-w-2xl flex-col overflow-hidden rounded-2xl border shadow-2xl"
            style={{ backgroundColor: "var(--bg-card)", borderColor: "var(--border-strong)" }}
          >
            <div
              className="flex items-center justify-between border-b px-5 py-3.5"
              style={{ borderColor: "var(--border-subtle)" }}
            >
              <div>
                <h3 className="text-sm font-semibold">Add Runtime or Module</h3>
                <p className="text-[11px] opacity-60">
                  Select one or multiple modules — each is auto-configured ready to use after install.
                </p>
              </div>
              <button
                disabled={installing}
                onClick={() => setShowAdd(false)}
                className="opacity-60 hover:opacity-100 disabled:opacity-30"
              >
                <X className="h-4 w-4" />
              </button>
            </div>

            <div className="px-5 pt-3">
              <div className="flex gap-1 rounded-lg border p-1" style={{ borderColor: "var(--border-subtle)" }}>
                <button
                  disabled={installing}
                  onClick={() => setAddTab("catalog")}
                  className={`flex-1 rounded-md py-1.5 text-xs font-medium ${
                    addTab === "catalog" ? "btn-accent" : "opacity-75"
                  }`}
                >
                  <Download className="mr-1 inline h-3.5 w-3.5" /> Online Catalog
                </button>
                <button
                  disabled={installing}
                  onClick={() => {
                    setAddTab("zip");
                    setZipPath("");
                  }}
                  className={`flex-1 rounded-md py-1.5 text-xs font-medium ${
                    addTab === "zip" ? "btn-accent" : "opacity-75"
                  }`}
                >
                  <FileArchive className="mr-1 inline h-3.5 w-3.5" /> Local ZIP
                </button>
                <button
                  disabled={installing}
                  onClick={() => {
                    setAddTab("folder");
                    setZipPath("");
                  }}
                  className={`flex-1 rounded-md py-1.5 text-xs font-medium ${
                    addTab === "folder" ? "btn-accent" : "opacity-75"
                  }`}
                >
                  <FolderInput className="mr-1 inline h-3.5 w-3.5" /> Folder
                </button>
              </div>
            </div>

            {progress && installing && (
              <div className="mx-5 mt-3 rounded-lg border p-3 text-xs" style={{ borderColor: "var(--border-subtle)", backgroundColor: "var(--bg-elevated)" }}>
                <div className="mb-1 flex justify-between gap-2">
                  <span className="truncate">{progress.message}</span>
                  <span className="font-mono font-semibold tabular-nums">{progress.percent}%</span>
                </div>
                <div className="h-1.5 overflow-hidden rounded-full bg-zinc-700/40">
                  <div
                    className="h-full transition-all duration-300"
                    style={{ width: `${progress.percent}%`, backgroundColor: "var(--accent)" }}
                  />
                </div>
              </div>
            )}

            <div className="flex-1 overflow-y-auto p-5">
              {addTab === "catalog" ? (
                <div className="space-y-2">
                  <div className="mb-2 flex items-center justify-between text-[11px]">
                    <span className="opacity-70">
                      Checked: <strong>{selectedIds.length}</strong>
                    </span>
                    <div className="flex gap-3">
                      <button
                        disabled={installing}
                        onClick={() =>
                          setSelectedIds(catalog.filter((c) => c.recommended).map((c) => c.id))
                        }
                        className="hover:underline"
                        style={{ color: "var(--accent)" }}
                      >
                        Select Recommended
                      </button>
                      <button
                        disabled={installing}
                        onClick={() => setSelectedIds([])}
                        className="opacity-65 hover:opacity-100"
                      >
                        Clear
                      </button>
                    </div>
                  </div>
                  {catalog.map((item) => {
                    const checked = selectedIds.includes(item.id);
                    const st = itemStates[item.id] ?? "idle";
                    return (
                      <div
                        key={item.id}
                        className="flex items-center justify-between gap-3 rounded-xl border p-3 text-xs transition"
                        style={{
                          backgroundColor: checked ? "var(--accent-soft)" : "var(--bg-elevated)",
                          borderColor:
                            st === "done"
                              ? "rgba(16,185,129,0.5)"
                              : st === "error"
                              ? "rgba(239,68,68,0.5)"
                              : checked
                              ? "var(--accent)"
                              : "var(--border-subtle)",
                        }}
                      >
                        <label className="flex min-w-0 flex-1 cursor-pointer items-center gap-3">
                          <input
                            type="checkbox"
                            disabled={installing}
                            checked={checked}
                            onChange={() => toggleSelectItem(item.id)}
                            className="h-4 w-4 shrink-0 accent-blue-500"
                          />
                          <div className="min-w-0">
                            <div className="flex flex-wrap items-center gap-1.5 font-semibold">
                              <span>{item.label}</span>
                              {item.size_hint && (
                                <span className="font-mono text-[10px] opacity-55">
                                  {item.size_hint}
                                </span>
                              )}
                            </div>
                            <div className="truncate text-[11px] opacity-65">
                              {itemMsgs[item.id] || item.note}
                            </div>
                          </div>
                        </label>
                        <button
                          disabled={installing}
                          onClick={() => installItemsSequentially([item])}
                          className={`inline-flex shrink-0 items-center gap-1.5 rounded-md px-2.5 py-1.5 text-[11px] font-semibold transition disabled:opacity-60 ${
                            st === "done"
                              ? "bg-emerald-600/20 text-emerald-400"
                              : st === "error"
                              ? "bg-rose-600/20 text-rose-400"
                              : "btn-accent"
                          }`}
                        >
                          {st === "running" && <Loader2 className="h-3.5 w-3.5 animate-spin" />}
                          {st === "done" && <CheckCircle2 className="h-3.5 w-3.5" />}
                          {st === "error" && <AlertCircle className="h-3.5 w-3.5" />}
                          {st === "idle" && <Download className="h-3.5 w-3.5" />}
                          {st === "running"
                            ? "Installing…"
                            : st === "queued"
                            ? "Queued"
                            : st === "done"
                            ? "Installed"
                            : st === "error"
                            ? "Retry"
                            : "Install"}
                        </button>
                      </div>
                    );
                  })}
                </div>
              ) : (
                <div className="space-y-3">
                  <div>
                    <label className="mb-1 block text-xs font-medium opacity-75">Category</label>
                    <select
                      value={zipCategory}
                      onChange={(e) => setZipCategory(e.target.value)}
                      className="w-full rounded-lg border px-3 py-2 text-xs outline-none"
                      style={{
                        backgroundColor: "var(--bg-elevated)",
                        borderColor: "var(--border-subtle)",
                        color: "var(--text-primary)",
                      }}
                    >
                      {CATEGORIES.map((c) => (
                        <option key={c.id} value={c.id}>
                          {c.label}
                        </option>
                      ))}
                    </select>
                  </div>
                  <div>
                    <label className="mb-1 block text-xs font-medium opacity-75">
                      {addTab === "folder" ? "Extracted Folder" : "ZIP Archive"}
                    </label>
                    <div className="flex gap-2">
                      <input
                        value={zipPath}
                        readOnly
                        placeholder={
                          addTab === "folder"
                            ? "Select extracted runtime folder…"
                            : "Select downloaded runtime .zip…"
                        }
                        className="flex-1 rounded-lg border px-3 py-2 font-mono text-xs"
                        style={{
                          backgroundColor: "var(--bg-elevated)",
                          borderColor: "var(--border-subtle)",
                        }}
                      />
                      <button
                        onClick={addTab === "folder" ? handlePickFolder : handlePickZip}
                        className="rounded-lg border px-3 py-2 text-xs font-medium"
                        style={{ borderColor: "var(--border-strong)" }}
                      >
                        Browse
                      </button>
                    </div>
                  </div>
                  <div>
                    <label className="mb-1 block text-xs font-medium opacity-75">
                      Target Folder Name
                    </label>
                    <input
                      value={zipFolder}
                      onChange={(e) => setZipFolder(e.target.value)}
                      placeholder="php-8.4.5-nts"
                      className="w-full rounded-lg border px-3 py-2 font-mono text-xs outline-none focus:border-blue-500"
                      style={{
                        backgroundColor: "var(--bg-elevated)",
                        borderColor: "var(--border-subtle)",
                      }}
                    />
                  </div>
                </div>
              )}
            </div>

            <div
              className="flex items-center justify-between border-t px-5 py-3 text-xs"
              style={{ borderColor: "var(--border-subtle)" }}
            >
              <button
                disabled={installing}
                onClick={() => setShowAdd(false)}
                className="rounded-lg border px-3 py-1.5 opacity-80 hover:opacity-100 disabled:opacity-40"
                style={{ borderColor: "var(--border-strong)" }}
              >
                Close
              </button>
              {addTab === "catalog" ? (
                <button
                  disabled={installing || selectedIds.length === 0}
                  onClick={() =>
                    installItemsSequentially(
                      catalog.filter((c) => selectedIds.includes(c.id))
                    )
                  }
                  className="btn-accent inline-flex items-center gap-1.5 rounded-lg px-4 py-1.5 font-semibold disabled:opacity-45"
                >
                  {installing ? (
                    <Loader2 className="h-3.5 w-3.5 animate-spin" />
                  ) : (
                    <Download className="h-3.5 w-3.5" />
                  )}
                  {installing
                    ? "Installing Selected…"
                    : `Install Selected (${selectedIds.length})`}
                </button>
              ) : (
                <button
                  disabled={installing || !zipPath || !zipFolder.trim()}
                  onClick={handleInstallZip}
                  className="btn-accent rounded-lg px-4 py-1.5 font-semibold disabled:opacity-45"
                >
                  {installing
                    ? "Importing…"
                    : addTab === "folder"
                    ? "Import & Configure"
                    : "Extract & Configure"}
                </button>
              )}
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
