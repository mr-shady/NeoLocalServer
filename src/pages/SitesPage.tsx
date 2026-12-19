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
  Folder,
  Cpu,
  Radio,
  Sparkles,
} from "lucide-react";
import { openUrl } from "@tauri-apps/plugin-opener";
import { api } from "../api";
import { QrModal } from "../components/QrModal";
import { TunnelModal } from "../components/TunnelModal";
import { BrandIcon } from "../components/BrandIcons";
import { siteAvatarStyle, stackBadgeStyle } from "../themes";
import type { DiscoveryResult, ServiceStatus, SiteInfo, TunnelStatus } from "../types";

interface SitesPageProps {
  sites: SiteInfo[];
  runtimes: DiscoveryResult | null;
  services: ServiceStatus[];
  tunnelStatus: TunnelStatus | null;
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
  tunnelStatus,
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
  const [tunnelSite, setTunnelSite] = useState<SiteInfo | null>(null);
  const [confirmDelete, setConfirmDelete] = useState<SiteInfo | null>(null);

  const activePhp = runtimes?.php.find((p) => p.is_active) ?? runtimes?.php[0] ?? null;
  const activeWeb =
    services.find((s) => s.id === "apache" && s.running) ??
    services.find((s) => s.id === "nginx" && s.running) ??
    services.find((s) => s.id === "apache");

  const activeTunnels = tunnelStatus?.active_tunnels ?? [];
  const tunnelFor = (siteName: string) =>
    activeTunnels.find((t) => t.site_name === siteName) ?? null;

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

  const handleRegenIndex = async () => {
    try {
      const msg = await api.regenerateDefaultIndexPhp();
      onToast("success", msg);
    } catch (e) {
      onToast("error", String(e));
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
          <h1 className="text-lg font-bold tracking-tight">Local Projects</h1>
          <p className="text-xs opacity-65">
            Watches <span className="font-mono">www/</span> automatically — share any project temporarily online with Cloudflare Quick Tunnel.
          </p>
        </div>
        <div className="flex flex-wrap items-center gap-2">
          <button
            onClick={handleRegenIndex}
            className="btn-surface inline-flex items-center gap-1.5 rounded-xl px-3 py-1.5 text-xs font-medium"
            title="Write/upgrade the sleek built-in www/index.php localhost dashboard"
          >
            <Sparkles className="h-3.5 w-3.5 text-[var(--accent)]" />
            Update localhost Page
          </button>
          <button
            onClick={handleSync}
            disabled={syncing}
            className="btn-surface inline-flex items-center gap-1.5 rounded-xl px-3 py-1.5 text-xs font-medium disabled:opacity-50"
          >
            <RefreshCw className={`h-3.5 w-3.5 ${syncing ? "animate-spin" : ""}`} />
            Sync Hosts & SSL
          </button>
          <button
            onClick={() => setShowCreate(true)}
            className="btn-accent inline-flex items-center gap-1.5 rounded-xl px-3.5 py-1.5 text-xs font-semibold"
          >
            <Plus className="h-3.5 w-3.5" />
            New Site
          </button>
        </div>
      </div>

      {/* Info Stats Strip with Official Brand Icons */}
      <div className="grid grid-cols-2 gap-2.5 lg:grid-cols-4">
        <div
          className="flex items-center gap-3 rounded-2xl border px-3.5 py-3"
          style={{ backgroundColor: "var(--bg-card)", borderColor: "var(--border-subtle)" }}
        >
          <BrandIcon id="php" className="h-8 w-8 shrink-0" />
          <div>
            <div className="text-[10px] opacity-60">PHP Version</div>
            <div className="font-mono text-sm font-bold">{activePhp?.version ?? "—"}</div>
          </div>
        </div>

        <div
          className="flex items-center gap-3 rounded-2xl border px-3.5 py-3"
          style={{ backgroundColor: "var(--bg-card)", borderColor: "var(--border-subtle)" }}
        >
          <div className="flex h-8 w-8 items-center justify-center rounded-lg bg-emerald-500/15 text-emerald-400">
            <Folder className="h-4 w-4" />
          </div>
          <div>
            <div className="text-[10px] opacity-60">Projects</div>
            <div className="font-mono text-sm font-bold tabular-nums">{sites.length}</div>
          </div>
        </div>

        <div
          className="flex items-center gap-3 rounded-2xl border px-3.5 py-3"
          style={{ backgroundColor: "var(--bg-card)", borderColor: "var(--border-subtle)" }}
        >
          <BrandIcon id={activeWeb?.id ?? "apache"} className="h-8 w-8 shrink-0" />
          <div>
            <div className="text-[10px] opacity-60">Web Server</div>
            <div className="truncate font-mono text-sm font-bold">
              {activeWeb ? activeWeb.name : "None"}
            </div>
          </div>
        </div>

        <div
          className="flex items-center gap-3 rounded-2xl border px-3.5 py-3"
          style={{ backgroundColor: "var(--bg-card)", borderColor: "var(--border-subtle)" }}
        >
          <div className="flex h-8 w-8 items-center justify-center rounded-lg bg-blue-500/15 text-blue-400">
            <Cpu className="h-4 w-4" />
          </div>
          <div>
            <div className="text-[10px] opacity-60">PHP Mode</div>
            <div className="font-mono text-sm font-bold">
              {activePhp ? (activePhp.thread_safe ? "TS • 64-bit" : "NTS • 64-bit") : "—"}
            </div>
          </div>
        </div>
      </div>

      {/* Search + View Toggle */}
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div className="relative min-w-[220px] max-w-sm flex-1">
          <Search className="pointer-events-none absolute top-2.5 left-3 h-3.5 w-3.5 opacity-50" />
          <input
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder="Search projects…"
            className="w-full rounded-xl border py-2 pr-3 pl-9 text-xs outline-none focus:border-[var(--accent)]"
            style={{ backgroundColor: "var(--bg-card)", borderColor: "var(--border-subtle)" }}
          />
        </div>
        <div
          className="flex gap-1 rounded-xl border p-1"
          style={{ backgroundColor: "var(--bg-card)", borderColor: "var(--border-subtle)" }}
        >
          <button
            onClick={() => setView("grid")}
            className={`rounded-lg p-1.5 transition ${
              view === "grid" ? "btn-accent" : "opacity-65 hover:opacity-100"
            }`}
            title="Grid View"
          >
            <LayoutGrid className="h-3.5 w-3.5" />
          </button>
          <button
            onClick={() => setView("list")}
            className={`rounded-lg p-1.5 transition ${
              view === "list" ? "btn-accent" : "opacity-65 hover:opacity-100"
            }`}
            title="List View"
          >
            <List className="h-3.5 w-3.5" />
          </button>
        </div>
      </div>

      {/* GRID VIEW — roomy 3-col layout on desktop (4-col on 2xl) with zero icon overflow */}
      {view === "grid" ? (
        <div className="grid grid-cols-1 gap-3 sm:grid-cols-2 lg:grid-cols-3 2xl:grid-cols-4">
          {filtered.map((site) => {
            const av = siteAvatarStyle(site.name);
            const sb = stackBadgeStyle(site.framework);
            const letter = site.name.charAt(0).toUpperCase();
            const liveTunnel = tunnelFor(site.name);
            return (
              <div
                key={site.name}
                className="card-interactive group flex min-w-0 flex-col justify-between overflow-hidden rounded-2xl p-3.5"
              >
                <div className="flex min-w-0 items-start gap-3">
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
                    <div className="flex items-start justify-between gap-2">
                      <button
                        onClick={() => openUrl(site.ssl_enabled ? site.url_https : site.url_http)}
                        className="min-w-0 flex-1 truncate text-left text-sm font-semibold hover:text-[var(--accent)]"
                      >
                        {site.name}
                      </button>
                      <button
                        onClick={() => handleUpdateSite(site, { ssl: !site.ssl_enabled })}
                        className={`inline-flex shrink-0 items-center gap-1 rounded-md px-1.5 py-0.5 text-[10px] font-semibold ${
                          site.ssl_enabled
                            ? "bg-emerald-500/15 text-emerald-400 hover:bg-emerald-500/25"
                            : "bg-zinc-500/15 opacity-65 hover:opacity-100"
                        }`}
                        title={site.ssl_enabled ? "Switch to HTTP" : "Enable HTTPS"}
                      >
                        {site.ssl_enabled ? (
                          <ShieldCheck className="h-3 w-3" />
                        ) : (
                          <ShieldOff className="h-3 w-3" />
                        )}
                        {site.ssl_enabled ? "HTTPS" : "HTTP"}
                      </button>
                    </div>
                    <button
                      onClick={() => openUrl(site.ssl_enabled ? site.url_https : site.url_http)}
                      className="block w-full truncate text-left font-mono text-[11px] opacity-65 hover:text-[var(--accent)] hover:opacity-100"
                    >
                      {site.domain}
                    </button>
                    <div className="mt-2 flex flex-wrap items-center gap-1.5 text-[10px]">
                      <span
                        className="inline-flex items-center gap-1.5 rounded-md border px-2 py-0.5 font-semibold"
                        style={{
                          backgroundColor: sb.bg,
                          color: sb.fg,
                          borderColor: sb.border,
                        }}
                      >
                        <span
                          className="h-1.5 w-1.5 rounded-full"
                          style={{ backgroundColor: sb.dot }}
                        />
                        {site.framework}
                      </span>
                      {site.git_branch && (
                        <span className="inline-flex items-center gap-0.5 font-mono opacity-65">
                          <GitBranch className="h-2.5 w-2.5" />
                          {site.git_branch}
                        </span>
                      )}
                      {liveTunnel && (
                        <button
                          onClick={() => setTunnelSite(site)}
                          className="inline-flex items-center gap-1 rounded-full bg-emerald-500/15 px-1.5 py-0.5 font-semibold text-emerald-400 hover:bg-emerald-500/25"
                          title={liveTunnel.public_url}
                        >
                          <Radio className="h-2.5 w-2.5 animate-pulse" /> Live
                        </button>
                      )}
                    </div>
                  </div>
                </div>

                <div
                  className="mt-3 flex flex-wrap items-center justify-between gap-1 border-t pt-2"
                  style={{ borderColor: "var(--border-subtle)" }}
                >
                  <div className="flex flex-wrap items-center gap-0.5">
                    <button
                      onClick={() => setTunnelSite(site)}
                      className={`icon-btn ${liveTunnel ? "text-emerald-400 opacity-100" : ""}`}
                      title={
                        liveTunnel
                          ? `Public Tunnel Active: ${liveTunnel.public_url}`
                          : "Share Online (Public Tunnel)"
                      }
                    >
                      <Radio className="h-3.5 w-3.5" />
                    </button>
                    <button
                      onClick={() => onOpenVhost(site.domain)}
                      className="icon-btn"
                      title="Apache VHost Config"
                    >
                      <FileCode2 className="h-3.5 w-3.5" />
                    </button>
                    <button
                      onClick={() => setQrSite(site)}
                      className="icon-btn"
                      title="Mobile QR Code"
                    >
                      <QrCode className="h-3.5 w-3.5" />
                    </button>
                    <button
                      onClick={() => api.openPathInExplorer(site.path)}
                      className="icon-btn"
                      title="Open Folder"
                    >
                      <FolderOpen className="h-3.5 w-3.5" />
                    </button>
                    <button
                      onClick={() => api.openTerminal(site.path)}
                      className="icon-btn"
                      title="Terminal"
                    >
                      <Terminal className="h-3.5 w-3.5" />
                    </button>
                    <button
                      onClick={() => onInspectCompat(site.name)}
                      className="icon-btn"
                      title="PHP Compat Scan"
                    >
                      <Stethoscope className="h-3.5 w-3.5" />
                    </button>
                  </div>
                  <button
                    onClick={() => setConfirmDelete(site)}
                    className="rounded-lg p-1.5 opacity-55 transition hover:bg-rose-500/15 hover:text-rose-400 hover:opacity-100"
                    title="Delete Site"
                  >
                    <Trash2 className="h-3.5 w-3.5" />
                  </button>
                </div>
              </div>
            );
          })}
          {filtered.length === 0 && (
            <div
              className="col-span-full rounded-2xl border border-dashed py-12 text-center text-xs opacity-65"
              style={{ borderColor: "var(--border-strong)" }}
            >
              No matching sites found in Document Root.
            </div>
          )}
        </div>
      ) : (
        /* LIST VIEW */
        <div
          className="overflow-hidden rounded-2xl border"
          style={{ backgroundColor: "var(--bg-card)", borderColor: "var(--border-subtle)" }}
        >
          <div className="overflow-x-auto">
            <table className="w-full text-left text-xs">
              <thead>
                <tr
                  className="border-b text-[11px] font-semibold uppercase opacity-60"
                  style={{ borderColor: "var(--border-subtle)" }}
                >
                  <th className="px-4 py-3">Site / Domain</th>
                  <th className="px-3 py-3">Stack</th>
                  <th className="px-3 py-3">PHP Version</th>
                  <th className="px-3 py-3">SSL</th>
                  <th className="px-4 py-3 text-right">Actions</th>
                </tr>
              </thead>
              <tbody className="divide-y" style={{ borderColor: "var(--border-subtle)" }}>
                {filtered.map((site) => {
                  const av = siteAvatarStyle(site.name);
                  const sb = stackBadgeStyle(site.framework);
                  const liveTunnel = tunnelFor(site.name);
                  return (
                    <tr
                      key={site.name}
                      className="transition hover:bg-[var(--accent-soft)]/35"
                      style={{ borderColor: "var(--border-subtle)" }}
                    >
                      <td className="px-4 py-2.5">
                        <div className="flex items-center gap-2.5">
                          <div
                            className="flex h-8 w-8 shrink-0 items-center justify-center rounded-lg border text-xs font-bold"
                            style={{ backgroundColor: av.bg, color: av.fg, borderColor: av.border }}
                          >
                            {site.name.charAt(0).toUpperCase()}
                          </div>
                          <div>
                            <div className="flex items-center gap-2 font-semibold">
                              <span>{site.name}</span>
                              {liveTunnel && (
                                <button
                                  onClick={() => setTunnelSite(site)}
                                  className="inline-flex items-center gap-1 rounded-full bg-emerald-500/15 px-1.5 py-0.5 text-[10px] font-semibold text-emerald-400"
                                >
                                  <Radio className="h-2.5 w-2.5 animate-pulse" /> Online
                                </button>
                              )}
                            </div>
                            <button
                              onClick={() => openUrl(site.ssl_enabled ? site.url_https : site.url_http)}
                              className="inline-flex items-center gap-1 font-mono text-[11px] text-[var(--accent)] hover:underline"
                            >
                              {site.domain} <ExternalLink className="h-3 w-3" />
                            </button>
                          </div>
                        </div>
                      </td>
                      <td className="px-3 py-2.5">
                        <span
                          className="inline-flex items-center gap-1.5 rounded-md border px-2 py-0.5 text-[11px] font-semibold"
                          style={{
                            backgroundColor: sb.bg,
                            color: sb.fg,
                            borderColor: sb.border,
                          }}
                        >
                          <span
                            className="h-1.5 w-1.5 rounded-full"
                            style={{ backgroundColor: sb.dot }}
                          />
                          {site.framework}
                        </span>
                      </td>
                      <td className="px-3 py-2.5">
                        <select
                          value={site.php_version ?? ""}
                          onChange={(e) =>
                            handleUpdateSite(site, { php: e.target.value ? e.target.value : null })
                          }
                          className="rounded-lg border px-2 py-1 font-mono text-[11px]"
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
                          className={`rounded-md px-2 py-0.5 text-[11px] font-semibold ${
                            site.ssl_enabled
                              ? "bg-emerald-500/15 text-emerald-400"
                              : "bg-zinc-500/15 opacity-65"
                          }`}
                        >
                          {site.ssl_enabled ? "HTTPS" : "HTTP"}
                        </button>
                      </td>
                      <td className="px-4 py-2.5 text-right">
                        <div className="inline-flex gap-0.5">
                          <button
                            onClick={() => setTunnelSite(site)}
                            className={`icon-btn ${liveTunnel ? "text-emerald-400 opacity-100" : ""}`}
                            title="Share Online (Tunnel)"
                          >
                            <Radio className="h-3.5 w-3.5" />
                          </button>
                          <button onClick={() => onOpenVhost(site.domain)} className="icon-btn" title="VHost">
                            <FileCode2 className="h-3.5 w-3.5" />
                          </button>
                          <button onClick={() => setQrSite(site)} className="icon-btn" title="QR">
                            <QrCode className="h-3.5 w-3.5" />
                          </button>
                          <button
                            onClick={() => api.openPathInExplorer(site.path)}
                            className="icon-btn"
                            title="Folder"
                          >
                            <FolderOpen className="h-3.5 w-3.5" />
                          </button>
                          <button
                            onClick={() => setConfirmDelete(site)}
                            className="rounded-lg p-1.5 opacity-60 hover:bg-rose-500/15 hover:text-rose-400 hover:opacity-100"
                            title="Delete"
                          >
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
          className="fixed inset-0 z-50 flex items-center justify-center bg-black/65 p-4 backdrop-blur-xs"
          onClick={() => setShowCreate(false)}
        >
          <form
            onSubmit={handleCreate}
            onClick={(e) => e.stopPropagation()}
            className="w-full max-w-md rounded-2xl border p-5 shadow-2xl"
            style={{ backgroundColor: "var(--bg-card)", borderColor: "var(--border-strong)" }}
          >
            <div className="mb-4 flex items-center justify-between">
              <h3 className="text-sm font-bold">Create New Site</h3>
              <button
                type="button"
                onClick={() => setShowCreate(false)}
                className="rounded-lg p-1 opacity-60 hover:bg-white/10 hover:opacity-100"
              >
                <X className="h-4 w-4" />
              </button>
            </div>
            <label className="mb-1 block text-xs font-medium opacity-75">Project Name</label>
            <input
              autoFocus
              value={newName}
              onChange={(e) => setNewName(e.target.value)}
              placeholder="my-app"
              className="mb-3 w-full rounded-xl border px-3 py-2 font-mono text-xs outline-none focus:border-[var(--accent)]"
              style={{ backgroundColor: "var(--bg-elevated)", borderColor: "var(--border-subtle)" }}
            />
            <label className="mb-1 block text-xs font-medium opacity-75">Template</label>
            <select
              value={newTemplate}
              onChange={(e) => setNewTemplate(e.target.value)}
              className="mb-4 w-full rounded-xl border px-3 py-2 text-xs outline-none focus:border-[var(--accent)]"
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
                className="btn-surface rounded-xl px-3.5 py-1.5 text-xs font-medium"
              >
                Cancel
              </button>
              <button
                type="submit"
                disabled={creating || !newName.trim()}
                className="btn-accent rounded-xl px-4 py-1.5 text-xs font-semibold disabled:opacity-50"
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
          className="fixed inset-0 z-50 flex items-center justify-center bg-black/65 p-4 backdrop-blur-xs"
          onClick={() => setConfirmDelete(null)}
        >
          <div
            onClick={(e) => e.stopPropagation()}
            className="w-full max-w-sm rounded-2xl border p-5 shadow-2xl"
            style={{ backgroundColor: "var(--bg-card)", borderColor: "rgba(239,68,68,0.45)" }}
          >
            <h3 className="text-sm font-bold text-rose-400">Delete Site Folder?</h3>
            <p className="mt-2 text-xs opacity-80">
              Permanently remove <span className="font-mono font-semibold">{confirmDelete.path}</span>?
            </p>
            <div className="mt-4 flex justify-end gap-2">
              <button
                onClick={() => setConfirmDelete(null)}
                className="btn-surface rounded-xl px-3.5 py-1.5 text-xs font-medium"
              >
                Cancel
              </button>
              <button
                onClick={() => handleDelete(confirmDelete)}
                className="rounded-xl bg-rose-600 px-3.5 py-1.5 text-xs font-semibold text-white hover:bg-rose-500"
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

      {tunnelSite && (
        <TunnelModal
          site={tunnelSite}
          onClose={() => setTunnelSite(null)}
          onChanged={onRefresh}
          onToast={onToast}
        />
      )}
    </div>
  );
}
