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
} from "lucide-react";
import { open } from "@tauri-apps/plugin-dialog";
import { openUrl } from "@tauri-apps/plugin-opener";
import { listen } from "@tauri-apps/api/event";
import { api } from "../api";
import type {
  CatalogItem,
  DiscoveryResult,
  InstallProgress,
  PhpIniState,
  RuntimeEntry,
  SystemRecommendations,
} from "../types";

interface RuntimesPageProps {
  runtimes: DiscoveryResult | null;
  onRefresh: () => void;
  onSwitchVersion: (category: string, folderName: string) => void;
  onToast: (kind: "success" | "error" | "info", msg: string) => void;
}

const CATEGORIES = [
  { id: "php", label: "PHP" },
  { id: "mysql", label: "MariaDB / MySQL" },
  { id: "apache", label: "Apache" },
  { id: "nginx", label: "Nginx" },
  { id: "redis", label: "Redis" },
  { id: "memcached", label: "Memcached" },
  { id: "mailpit", label: "Mailpit" },
  { id: "nodejs", label: "Node.js" },
  { id: "python", label: "Python" },
] as const;

export function RuntimesPage({
  runtimes,
  onRefresh,
  onSwitchVersion,
  onToast,
}: RuntimesPageProps) {
  const [cat, setCat] = useState<string>("php");
  const [showAdd, setShowAdd] = useState(false);
  const [addTab, setAddTab] = useState<"catalog" | "zip" | "folder">("catalog");
  const [catalog, setCatalog] = useState<CatalogItem[]>([]);
  const [recs, setRecs] = useState<SystemRecommendations | null>(null);
  const [zipCategory, setZipCategory] = useState("php");
  const [zipFolder, setZipFolder] = useState("");
  const [zipPath, setZipPath] = useState("");
  const [progress, setProgress] = useState<InstallProgress | null>(null);
  const [installing, setInstalling] = useState(false);

  const [iniState, setIniState] = useState<PhpIniState | null>(null);
  const [iniDraft, setIniDraft] = useState<Record<string, string>>({});
  const [extSearch, setExtSearch] = useState("");

  useEffect(() => {
    api.getRuntimeCatalog().then(setCatalog).catch(() => {});
    api.getSystemRecommendations().then(setRecs).catch(() => {});
    const unlistenPromise = listen<InstallProgress>("runtime-progress", (e) => {
      setProgress(e.payload);
    });
    return () => {
      unlistenPromise.then((f) => f());
    };
  }, []);

  const list: RuntimeEntry[] = runtimes
    ? ((runtimes as unknown as Record<string, RuntimeEntry[]>)[cat] ?? [])
    : [];

  const activePhp = runtimes?.php.find((p) => p.is_active) ?? runtimes?.php[0] ?? null;
  const catGuidance = recs?.guidance.find((g) => g.category === cat) ?? null;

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
      onToast("success", msg);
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

  const handleDownloadCatalog = async (item: CatalogItem) => {
    setInstalling(true);
    try {
      const msg = await api.downloadRuntime(item.category, item.url, item.folder_name);
      onToast("success", msg);
      setShowAdd(false);
      setProgress(null);
      onRefresh();
    } catch (e) {
      onToast("error", String(e));
    } finally {
      setInstalling(false);
    }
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
        <div className="flex items-center gap-2">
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
            className="inline-flex items-center gap-1.5 rounded-lg bg-emerald-600 px-3 py-1.5 text-xs font-semibold text-white hover:bg-emerald-500"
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
                cat === c.id
                  ? "bg-emerald-600 text-white"
                  : "opacity-75 hover:bg-emerald-500/10 hover:opacity-100"
              }`}
            >
              {c.label}
              <span className="ml-1.5 font-mono text-[10px] opacity-75">{count}</span>
            </button>
          );
        })}
      </div>

      {/* Smart System-Aware Recommendation + Official Download Link */}
      {catGuidance && (
        <div
          className="flex flex-wrap items-center justify-between gap-3 rounded-xl border border-emerald-500/30 bg-emerald-500/10 px-4 py-3 text-xs"
        >
          <div className="flex items-start gap-2.5">
            <Sparkles className="mt-0.5 h-4 w-4 shrink-0 text-emerald-400" />
            <div>
              <div className="font-semibold">
                Recommended for your PC:{" "}
                <span className="font-mono text-emerald-400">{catGuidance.recommended_build}</span>
              </div>
              <div className="mt-0.5 opacity-80">{catGuidance.reason}</div>
            </div>
          </div>
          <button
            onClick={() => openUrl(catGuidance.official_url)}
            className="inline-flex shrink-0 items-center gap-1.5 rounded-lg border border-emerald-500/40 bg-emerald-600/20 px-3 py-1.5 font-semibold text-emerald-300 hover:bg-emerald-600/30"
          >
            Official Site: {catGuidance.official_label}
            <ExternalLink className="h-3.5 w-3.5" />
          </button>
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
                  onClick={() => onSwitchVersion(cat, rt.folder_name)}
                  className="rounded-md bg-emerald-600 px-2.5 py-1 text-[11px] font-semibold text-white hover:bg-emerald-500"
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
            <strong>Add Version</strong> to download from the catalog, import a ZIP, or import an extracted folder.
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
              className="inline-flex items-center gap-1.5 rounded-lg bg-emerald-600 px-3 py-1.5 text-xs font-semibold text-white hover:bg-emerald-500"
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
                    className="w-full rounded-md border px-2.5 py-1.5 font-mono text-xs outline-none focus:border-emerald-500"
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
              className="rounded-md border px-2.5 py-1 text-xs outline-none focus:border-emerald-500"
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
                className="flex items-center justify-between gap-2 rounded-lg border px-3 py-2 text-left text-xs transition hover:border-emerald-500/50"
                style={{ backgroundColor: "var(--bg-elevated)", borderColor: "var(--border-subtle)" }}
              >
                <div className="min-w-0">
                  <div className="font-semibold capitalize">{g.category === "mysql" ? "MariaDB" : g.category}</div>
                  <div className="truncate font-mono text-[10px] opacity-60">{g.official_label}</div>
                </div>
                <ExternalLink className="h-3.5 w-3.5 shrink-0 opacity-60" />
              </button>
            ))}
          </div>
        </div>
      )}

      {/* Add Runtime Modal */}
      {showAdd && (
        <div
          className="fixed inset-0 z-50 flex items-center justify-center bg-black/60 p-4 backdrop-blur-xs"
          onClick={() => !installing && setShowAdd(false)}
        >
          <div
            onClick={(e) => e.stopPropagation()}
            className="w-full max-w-xl rounded-xl border p-5 shadow-2xl"
            style={{ backgroundColor: "var(--bg-card)", borderColor: "var(--border-strong)" }}
          >
            <div className="mb-3 flex items-center justify-between">
              <h3 className="text-sm font-semibold">Add Runtime or Module</h3>
              <button disabled={installing} onClick={() => setShowAdd(false)} className="opacity-60 hover:opacity-100">
                <X className="h-4 w-4" />
              </button>
            </div>

            <div className="mb-4 flex gap-1 rounded-lg border p-1" style={{ borderColor: "var(--border-subtle)" }}>
              <button
                onClick={() => setAddTab("catalog")}
                className={`flex-1 rounded-md py-1.5 text-xs font-medium ${
                  addTab === "catalog" ? "bg-emerald-600 text-white" : "opacity-75"
                }`}
              >
                <Download className="mr-1 inline h-3.5 w-3.5" /> Online Catalog
              </button>
              <button
                onClick={() => {
                  setAddTab("zip");
                  setZipPath("");
                }}
                className={`flex-1 rounded-md py-1.5 text-xs font-medium ${
                  addTab === "zip" ? "bg-emerald-600 text-white" : "opacity-75"
                }`}
              >
                <FileArchive className="mr-1 inline h-3.5 w-3.5" /> Local ZIP
              </button>
              <button
                onClick={() => {
                  setAddTab("folder");
                  setZipPath("");
                }}
                className={`flex-1 rounded-md py-1.5 text-xs font-medium ${
                  addTab === "folder" ? "bg-emerald-600 text-white" : "opacity-75"
                }`}
              >
                <FolderInput className="mr-1 inline h-3.5 w-3.5" /> Folder
              </button>
            </div>

            {progress && (
              <div className="mb-4 rounded-lg border p-3" style={{ borderColor: "var(--border-subtle)" }}>
                <div className="mb-1 flex justify-between text-xs">
                  <span>{progress.message}</span>
                  <span className="font-mono">{progress.percent}%</span>
                </div>
                <div className="h-1.5 overflow-hidden rounded-full bg-zinc-700/40">
                  <div
                    className="h-full bg-emerald-500 transition-all"
                    style={{ width: `${progress.percent}%` }}
                  />
                </div>
              </div>
            )}

            {addTab === "catalog" ? (
              <div className="max-h-72 space-y-2 overflow-y-auto pr-1">
                {catalog.map((item) => (
                  <div
                    key={item.id}
                    className="flex items-center justify-between gap-3 rounded-lg border p-3"
                    style={{ backgroundColor: "var(--bg-elevated)", borderColor: "var(--border-subtle)" }}
                  >
                    <div>
                      <div className="text-xs font-semibold">{item.label}</div>
                      <div className="text-[11px] opacity-65">{item.note}</div>
                    </div>
                    <button
                      disabled={installing}
                      onClick={() => handleDownloadCatalog(item)}
                      className="inline-flex shrink-0 items-center gap-1 rounded-md bg-emerald-600 px-2.5 py-1.5 text-xs font-semibold text-white hover:bg-emerald-500 disabled:opacity-50"
                    >
                      <Download className="h-3.5 w-3.5" /> Install
                    </button>
                  </div>
                ))}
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
                      <option key={c.id} value={c.id}>{c.label}</option>
                    ))}
                    <option value="phpmyadmin">phpMyAdmin</option>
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
                      style={{ backgroundColor: "var(--bg-elevated)", borderColor: "var(--border-subtle)" }}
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
                  <label className="mb-1 block text-xs font-medium opacity-75">Target Folder Name</label>
                  <input
                    value={zipFolder}
                    onChange={(e) => setZipFolder(e.target.value)}
                    placeholder="php-8.4.5-nts"
                    className="w-full rounded-lg border px-3 py-2 font-mono text-xs outline-none focus:border-emerald-500"
                    style={{ backgroundColor: "var(--bg-elevated)", borderColor: "var(--border-subtle)" }}
                  />
                </div>
                <div className="flex justify-end gap-2 pt-2">
                  <button
                    disabled={installing || !zipPath || !zipFolder.trim()}
                    onClick={handleInstallZip}
                    className="rounded-lg bg-emerald-600 px-4 py-1.5 text-xs font-semibold text-white hover:bg-emerald-500 disabled:opacity-50"
                  >
                    {installing ? "Importing…" : addTab === "folder" ? "Import Folder" : "Extract & Install"}
                  </button>
                </div>
              </div>
            )}
          </div>
        </div>
      )}
    </div>
  );
}
