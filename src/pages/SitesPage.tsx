import { useMemo, useState } from "react";
import {
  Search,
  Plus,
  ExternalLink,
  FolderOpen,
  Terminal,
  Trash2,
  ShieldCheck,
  ShieldOff,
  QrCode,
  GitBranch,
  RefreshCw,
  Stethoscope,
  X,
  LayoutGrid,
  List,
  FileCode2,
  Code2,
  Server,
  Folder,
  Cpu,
} from "lucide-react";
import { openUrl } from "@tauri-apps/plugin-opener";
import { api } from "../api";
import { QrModal } from "../components/QrModal";
import { siteAvatarStyle } from "../themes";
import type { DiscoveryResult, ServiceStatus, SiteInfo } from "../types";

interface SitesPageProps {
  sites: SiteInfo[];
  runtimes: DiscoveryResult | null;
  services: ServiceStatus[];
  lanIp: string;
  onRefresh: () => void;
  onInspectCompat: (siteName: string) => void;
  onOpenVhost: (domain?: string) => void;
  onToast: (kind: "success" | "error" | "info", msg: string) => void;
}

export function SitesPage({
  sites,
  runtimes,
  services,
  lanIp,
  onRefresh,
  onInspectCompat,
  onOpenVhost,
  onToast,
}: SitesPageProps) {
  const [query, setQuery] = useState("");
  const [view, setView] = useState<"grid" | "list">("grid");
  const [showCreate, setShowCreate] = useState(false);
  const [newName, setNewName] = useState("");
  const [newTemplate, setNewTemplate] = useState("blank_php");
  const [creating, setCreating] = useState(false);
  const [syncing, setSyncing] = useState(false);
  const [qrSite, setQrSite] = useState<SiteInfo | null>(null);
  const [confirmDelete, setConfirmDelete] = useState<SiteInfo | null>(null);

  const activePhp = runtimes?.php.find((p) => p.is_active) ?? runtimes?.php[0] ?? null;
  const activeWeb =
    services.find((s) => s.id === "apache" && s.running) ??
    services.find((s) => s.id === "nginx" && s.running) ??
    services.find((s) => s.id === "apache");

  const filtered = useMemo(() => {
    if (!query.trim()) return sites;
    const q = query.toLowerCase();
    return sites.filter(
      (s) =>
        s.name.toLowerCase().includes(q) ||
        s.domain.toLowerCase().includes(q) ||
        s.framework.toLowerCase().includes(q) ||
        (s.git_branch ?? "").toLowerCase().includes(q)
    );
  }, [sites, query]);

  const handleSync = async () => {
    setSyncing(true);
    try {
      const msg = await api.syncSitesHostsAndSsl();
      onToast("success", msg);
    } catch (e) {
      onToast("error", String(e));
    } finally {
      setSyncing(false);
    }
  };

  const handleCreate = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!newName.trim()) return;
    setCreating(true);
    try {
      const created = await api.createQuickApp(newName.trim(), newTemplate);
      onToast("success", `Created ${created.domain}`);
      setNewName("");
      setShowCreate(false);
      onRefresh();
    } catch (err) {
      onToast("error", String(err));
    } finally {
      setCreating(false);
    }
  };

  const handleDelete = async (site: SiteInfo) => {
    try {
      const msg = await api.deleteSite(site.name);
      onToast("success", msg);
      setConfirmDelete(null);
      onRefresh();
    } catch (e) {
      onToast("error", String(e));
    }
  };

  const handleUpdateSite = async (
    site: SiteInfo,
    patch: { php?: string | null; ssl?: boolean }
  ) => {
    try {
      await api.updateSiteOverride(
        site.name,
        null,
        patch.php !== undefined ? patch.php : site.php_version ?? null,
        patch.ssl !== undefined ? patch.ssl : site.ssl_enabled
      );
      onToast("success", `Updated ${site.domain}`);
      onRefresh();
    } catch (e) {
      onToast("error", String(e));
    }
  };

  return (
    <div className="space-y-4">
      {/* Header */}
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h1 className="text-lg font-semibold tracking-tight">Local Projects</h1>
          <p className="text-xs opacity-65">
            Automatically watches your <span className="font-mono">www/</span> directory for new sites.
          </p>
        </div>
        <div className="flex items-center gap-2">
          <button
            onClick={handleSync}
            disabled={syncing}
            className="inline-flex items-center gap-1.5 rounded-lg border px-3 py-1.5 text-xs font-medium hover:border-emerald-500/50 disabled:opacity-50"
            style={{ borderColor: "var(--border-strong)" }}
          >
            <RefreshCw className={`h-3.5 w-3.5 ${syncing ? "animate-spin" : ""}`} />
            Sync Hosts & SSL
          </button>
          <button
            onClick={() => setShowCreate(true)}
            className="inline-flex items-center gap-1.5 rounded-lg bg-emerald-600 px-3 py-1.5 text-xs font-semibold text-white hover:bg-emerald-500"
          >
            <Plus className="h-3.5 w-3.5" />
            New Site
          </button>
        </div>
      </div>

      {/* Info Stats Strip (inspired by clean dev dashboard) */}
      <div className="grid grid-cols-2 gap-2.5 lg:grid-cols-4">
        <div
          className="flex items-center gap-3 rounded-xl border px-3.5 py-2.5"
          style={{ backgroundColor: "var(--bg-card)", borderColor: "var(--border-subtle)" }}
        >
          <div className="flex h-8 w-8 items-center justify-center rounded-lg bg-purple-500/15 text-purple-400">
            <Code2 className="h-4 w-4" />
          </div>
          <div>
            <div className="text-[10px] opacity-55">PHP Version</div>
            <div className="font-mono text-sm font-semibold">{activePhp?.version ?? "—"}</div>
          </div>
        </div>

        <div
          className="flex items-center gap-3 rounded-xl border px-3.5 py-2.5"
          style={{ backgroundColor: "var(--bg-card)", borderColor: "var(--border-subtle)" }}
        >
          <div className="flex h-8 w-8 items-center justify-center rounded-lg bg-emerald-500/15 text-emerald-400">
            <Folder className="h-4 w-4" />
          </div>
          <div>
            <div className="text-[10px] opacity-55">Projects</div>
            <div className="font-mono text-sm font-semibold tabular-nums">{sites.length}</div>
          </div>
        </div>

        <div
          className="flex items-center gap-3 rounded-xl border px-3.5 py-2.5"
          style={{ backgroundColor: "var(--bg-card)", borderColor: "var(--border-subtle)" }}
        >
          <div className="flex h-8 w-8 items-center justify-center rounded-lg bg-amber-500/15 text-amber-400">
            <Server className="h-4 w-4" />
          </div>
          <div>
            <div className="text-[10px] opacity-55">Web Server</div>
            <div className="truncate font-mono text-sm font-semibold">
              {activeWeb ? `${activeWeb.name}` : "None"}
            </div>
          </div>
        </div>

        <div
          className="flex items-center gap-3 rounded-xl border px-3.5 py-2.5"
          style={{ backgroundColor: "var(--bg-card)", borderColor: "var(--border-subtle)" }}
        >
          <div className="flex h-8 w-8 items-center justify-center rounded-lg bg-blue-500/15 text-blue-400">
            <Cpu className="h-4 w-4" />
          </div>
          <div>
            <div className="text-[10px] opacity-55">PHP Mode</div>
            <div className="font-mono text-sm font-semibold">
              {activePhp ? (activePhp.thread_safe ? "TS • 64-bit" : "NTS • 64-bit") : "—"}
            </div>
          </div>
        </div>
      </div>

      {/* Search + View Toggle */}
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div className="relative min-w-[220px] flex-1 max-w-sm">
          <Search className="pointer-events-none absolute top-2.5 left-2.5 h-3.5 w-3.5 opacity-50" />
          <input
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder="Search projects…"
            className="w-full rounded-lg border py-1.5 pr-3 pl-8 text-xs outline-none focus:border-emerald-500"
            style={{ backgroundColor: "var(--bg-card)", borderColor: "var(--border-subtle)" }}
          />
        </div>
        <div
          className="flex gap-1 rounded-lg border p-0.5"
          style={{ backgroundColor: "var(--bg-card)", borderColor: "var(--border-subtle)" }}
        >
          <button
            onClick={() => setView("grid")}
            className={`rounded-md p-1.5 transition ${
              view === "grid" ? "bg-emerald-600 text-white" : "opacity-65 hover:opacity-100"
            }`}
            title="Grid View"
          >
            <LayoutGrid className="h-3.5 w-3.5" />
          </button>
          <button
            onClick={() => setView("list")}
            className={`rounded-md p-1.5 transition ${
              view === "list" ? "bg-emerald-600 text-white" : "opacity-65 hover:opacity-100"
            }`}
            title="List View"
          >
            <List className="h-3.5 w-3.5" />
          </button>
        </div>
      </div>

      {/* GRID VIEW (with crisp colored initial avatar badges) */}
      {view === "grid" ? (
        <div className="grid grid-cols-1 gap-2.5 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4">
          {filtered.map((site) => {
            const av = siteAvatarStyle(site.name);
            const letter = site.name.charAt(0).toUpperCase();
            return (
              <div
                key={site.name}
                className="group flex flex-col justify-between rounded-xl border p-3.5 transition hover:border-emerald-500/50"
                style={{
                  backgroundColor: "var(--bg-card)",
                  borderColor: "var(--border-subtle)",
                }}
              >
                <div className="flex items-start gap-3">
                  <button
                    onClick={() => openUrl(site.ssl_enabled ? site.url_https : site.url_http)}
                    className="flex h-10 w-10 shrink-0 items-center justify-center rounded-xl border text-base font-bold transition group-hover:scale-105"
                    style={{
                      backgroundColor: av.bg,
                      color: av.fg,
                      borderColor: av.border,
                    }}
                    title={`Open ${site.domain}`}
                  >
                    {letter}
                  </button>
                  <div className="min-w-0 flex-1">
                    <button
                      onClick={() => openUrl(site.ssl_enabled ? site.url_https : site.url_http)}
                      className="block w-full truncate text-left text-sm font-semibold hover:text-emerald-400"
                    >
                      {site.name}
                    </button>
                    <button
                      onClick={() => openUrl(site.ssl_enabled ? site.url_https : site.url_http)}
                      className="block w-full truncate text-left font-mono text-[11px] opacity-60 hover:text-emerald-400 hover:opacity-100"
                    >
                      {site.domain}
                    </button>
                    <div className="mt-1.5 flex flex-wrap items-center gap-1.5 text-[10px]">
                      <span
                        className="rounded px-1.5 py-0.5 font-medium"
                        style={{ backgroundColor: "var(--bg-elevated)" }}
                      >
                        {site.framework}
                      </span>
                      {site.git_branch && (
                        <span className="inline-flex items-center gap-0.5 font-mono opacity-65">
                          <GitBranch className="h-2.5 w-2.5" />
                          {site.git_branch}
                        </span>
                      )}
                    </div>
                  </div>
                </div>

                <div
                  className="mt-3 flex items-center justify-between border-t pt-2"
                  style={{ borderColor: "var(--border-subtle)" }}
                >
                  <button
                    onClick={() => handleUpdateSite(site, { ssl: !site.ssl_enabled })}
                    className={`inline-flex items-center gap-1 rounded px-1.5 py-0.5 text-[10px] font-medium ${
                      site.ssl_enabled
                        ? "bg-emerald-500/15 text-emerald-400"
                        : "bg-zinc-500/15 opacity-60"
                    }`}
                  >
                    {site.ssl_enabled ? <ShieldCheck className="h-3 w-3" /> : <ShieldOff className="h-3 w-3" />}
                    {site.ssl_enabled ? "HTTPS" : "HTTP"}
                  </button>

                  <div className="flex items-center gap-0.5">
                    <button
                      onClick={() => onOpenVhost(site.domain)}
                      className="rounded p-1 opacity-65 hover:bg-emerald-500/15 hover:text-emerald-400 hover:opacity-100"
                      title="Apache VHost Config"
                    >
                      <FileCode2 className="h-3.5 w-3.5" />
                    </button>
                    <button
                      onClick={() => setQrSite(site)}
                      className="rounded p-1 opacity-65 hover:bg-emerald-500/15 hover:text-emerald-400 hover:opacity-100"
                      title="Mobile QR Code"
                    >
                      <QrCode className="h-3.5 w-3.5" />
                    </button>
                    <button
                      onClick={() => api.openPathInExplorer(site.path)}
                      className="rounded p-1 opacity-65 hover:bg-emerald-500/15 hover:text-emerald-400 hover:opacity-100"
                      title="Open Folder"
                    >
                      <FolderOpen className="h-3.5 w-3.5" />
                    </button>
                    <button
                      onClick={() => api.openTerminal(site.path)}
                      className="rounded p-1 opacity-65 hover:bg-emerald-500/15 hover:text-emerald-400 hover:opacity-100"
                      title="Terminal"
                    >
                      <Terminal className="h-3.5 w-3.5" />
                    </button>
                    <button
                      onClick={() => onInspectCompat(site.name)}
                      className="rounded p-1 opacity-65 hover:bg-amber-500/15 hover:text-amber-400 hover:opacity-100"
                      title="PHP Compat Scan"
                    >
                      <Stethoscope className="h-3.5 w-3.5" />
                    </button>
                    <button
                      onClick={() => setConfirmDelete(site)}
                      className="rounded p-1 opacity-55 hover:bg-rose-500/15 hover:text-rose-500 hover:opacity-100"
                      title="Delete"
                    >
                      <Trash2 className="h-3.5 w-3.5" />
                    </button>
                  </div>
                </div>
              </div>
            );
          })}
          {filtered.length === 0 && (
            <div
              className="col-span-full rounded-xl border border-dashed py-12 text-center text-xs opacity-60"
              style={{ borderColor: "var(--border-strong)" }}
            >
              No matching sites found in Document Root.
            </div>
          )}
        </div>
      ) : (
        /* LIST VIEW */
        <div
          className="overflow-hidden rounded-xl border"
          style={{ backgroundColor: "var(--bg-card)", borderColor: "var(--border-subtle)" }}
        >
          <div className="overflow-x-auto">
            <table className="w-full text-left text-xs">
              <thead>
                <tr
                  className="border-b text-[11px] font-semibold uppercase opacity-60"
                  style={{ borderColor: "var(--border-subtle)" }}
                >
                  <th className="px-4 py-2.5">Site / Domain</th>
                  <th className="px-3 py-2.5">Stack</th>
                  <th className="px-3 py-2.5">PHP Version</th>
                  <th className="px-3 py-2.5">SSL</th>
                  <th className="px-4 py-2.5 text-right">Actions</th>
                </tr>
              </thead>
              <tbody className="divide-y" style={{ borderColor: "var(--border-subtle)" }}>
                {filtered.map((site) => {
                  const av = siteAvatarStyle(site.name);
                  return (
                    <tr key={site.name} className="hover:bg-emerald-500/5" style={{ borderColor: "var(--border-subtle)" }}>
                      <td className="px-4 py-2.5">
                        <div className="flex items-center gap-2.5">
                          <div
                            className="flex h-8 w-8 shrink-0 items-center justify-center rounded-lg border text-xs font-bold"
                            style={{ backgroundColor: av.bg, color: av.fg, borderColor: av.border }}
                          >
                            {site.name.charAt(0).toUpperCase()}
                          </div>
                          <div>
                            <div className="font-semibold">{site.name}</div>
                            <button
                              onClick={() => openUrl(site.ssl_enabled ? site.url_https : site.url_http)}
                              className="inline-flex items-center gap-1 font-mono text-[11px] text-emerald-500 hover:underline"
                            >
                              {site.domain} <ExternalLink className="h-3 w-3" />
                            </button>
                          </div>
                        </div>
                      </td>
                      <td className="px-3 py-2.5">{site.framework}</td>
                      <td className="px-3 py-2.5">
                        <select
                          value={site.php_version ?? ""}
                          onChange={(e) =>
                            handleUpdateSite(site, { php: e.target.value ? e.target.value : null })
                          }
                          className="rounded border px-1.5 py-1 font-mono text-[11px]"
                          style={{
                            backgroundColor: "var(--bg-elevated)",
                            borderColor: "var(--border-subtle)",
                            color: "var(--text-primary)",
                          }}
                        >
                          <option value="">Default PHP</option>
                          {runtimes?.php.map((p) => (
                            <option key={p.folder_name} value={p.folder_name}>
                              {p.version} ({p.thread_safe ? "TS" : "NTS"})
                            </option>
                          ))}
                        </select>
                      </td>
                      <td className="px-3 py-2.5">
                        <button
                          onClick={() => handleUpdateSite(site, { ssl: !site.ssl_enabled })}
                          className={`rounded px-2 py-0.5 text-[11px] font-medium ${
                            site.ssl_enabled ? "bg-emerald-500/15 text-emerald-400" : "bg-zinc-500/15 opacity-60"
                          }`}
                        >
                          {site.ssl_enabled ? "HTTPS" : "HTTP"}
                        </button>
                      </td>
                      <td className="px-4 py-2.5 text-right">
                        <div className="inline-flex gap-1">
                          <button onClick={() => onOpenVhost(site.domain)} className="rounded p-1 hover:text-emerald-400" title="VHost">
                            <FileCode2 className="h-3.5 w-3.5" />
                          </button>
                          <button onClick={() => setQrSite(site)} className="rounded p-1 hover:text-emerald-400" title="QR">
                            <QrCode className="h-3.5 w-3.5" />
                          </button>
                          <button onClick={() => api.openPathInExplorer(site.path)} className="rounded p-1 hover:text-emerald-400" title="Folder">
                            <FolderOpen className="h-3.5 w-3.5" />
                          </button>
                          <button onClick={() => setConfirmDelete(site)} className="rounded p-1 hover:text-rose-500" title="Delete">
                            <Trash2 className="h-3.5 w-3.5" />
                          </button>
                        </div>
                      </td>
                    </tr>
                  );
                })}
              </tbody>
            </table>
          </div>
        </div>
      )}

      {/* Quick App Modal */}
      {showCreate && (
        <div
          className="fixed inset-0 z-50 flex items-center justify-center bg-black/60 p-4 backdrop-blur-xs"
          onClick={() => setShowCreate(false)}
        >
          <form
            onSubmit={handleCreate}
            onClick={(e) => e.stopPropagation()}
            className="w-full max-w-md rounded-xl border p-5 shadow-2xl"
            style={{ backgroundColor: "var(--bg-card)", borderColor: "var(--border-strong)" }}
          >
            <div className="mb-4 flex items-center justify-between">
              <h3 className="text-sm font-semibold">Create New Site</h3>
              <button type="button" onClick={() => setShowCreate(false)} className="opacity-60 hover:opacity-100">
                <X className="h-4 w-4" />
              </button>
            </div>
            <label className="mb-1 block text-xs font-medium opacity-75">Project Name</label>
            <input
              autoFocus
              value={newName}
              onChange={(e) => setNewName(e.target.value)}
              placeholder="my-app"
              className="mb-3 w-full rounded-lg border px-3 py-2 font-mono text-xs outline-none focus:border-emerald-500"
              style={{ backgroundColor: "var(--bg-elevated)", borderColor: "var(--border-subtle)" }}
            />
            <label className="mb-1 block text-xs font-medium opacity-75">Template</label>
            <select
              value={newTemplate}
              onChange={(e) => setNewTemplate(e.target.value)}
              className="mb-4 w-full rounded-lg border px-3 py-2 text-xs outline-none focus:border-emerald-500"
              style={{
                backgroundColor: "var(--bg-elevated)",
                borderColor: "var(--border-subtle)",
                color: "var(--text-primary)",
              }}
            >
              <option value="blank_php">Blank PHP App</option>
              <option value="static">Static HTML5 Site</option>
              <option value="laravel">Laravel (via Composer)</option>
            </select>
            <div className="flex justify-end gap-2">
              <button
                type="button"
                onClick={() => setShowCreate(false)}
                className="rounded-lg border px-3 py-1.5 text-xs"
                style={{ borderColor: "var(--border-strong)" }}
              >
                Cancel
              </button>
              <button
                type="submit"
                disabled={creating || !newName.trim()}
                className="rounded-lg bg-emerald-600 px-3.5 py-1.5 text-xs font-semibold text-white hover:bg-emerald-500 disabled:opacity-50"
              >
                {creating ? "Creating…" : "Create Site"}
              </button>
            </div>
          </form>
        </div>
      )}

      {/* Confirm Delete */}
      {confirmDelete && (
        <div
          className="fixed inset-0 z-50 flex items-center justify-center bg-black/60 p-4 backdrop-blur-xs"
          onClick={() => setConfirmDelete(null)}
        >
          <div
            onClick={(e) => e.stopPropagation()}
            className="w-full max-w-sm rounded-xl border p-5 shadow-2xl"
            style={{ backgroundColor: "var(--bg-card)", borderColor: "rgba(239,68,68,0.4)" }}
          >
            <h3 className="text-sm font-semibold text-rose-500">Delete Site Folder?</h3>
            <p className="mt-2 text-xs opacity-80">
              Permanently remove <span className="font-mono font-semibold">{confirmDelete.path}</span>?
            </p>
            <div className="mt-4 flex justify-end gap-2">
              <button
                onClick={() => setConfirmDelete(null)}
                className="rounded-lg border px-3 py-1.5 text-xs"
                style={{ borderColor: "var(--border-strong)" }}
              >
                Cancel
              </button>
              <button
                onClick={() => handleDelete(confirmDelete)}
                className="rounded-lg bg-rose-600 px-3 py-1.5 text-xs font-semibold text-white hover:bg-rose-500"
              >
                Delete
              </button>
            </div>
          </div>
        </div>
      )}

      {qrSite && (
        <QrModal
          siteName={qrSite.name}
          url={qrSite.ssl_enabled ? qrSite.url_https : qrSite.url_http}
          lanUrl={`http://${lanIp}/${qrSite.name}`}
          onClose={() => setQrSite(null)}
        />
      )}
    </div>
  );
}
