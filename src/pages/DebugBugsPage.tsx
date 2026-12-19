import { useEffect, useState } from "react";
import {
  FileText,
  Bug,
  Stethoscope,
  RefreshCw,
  Trash2,
  Plus,
  ChevronDown,
  ChevronRight,
  CheckCircle2,
  AlertTriangle,
  XCircle,
  Download,
  Save,
  X,
} from "lucide-react";
import { api } from "../api";
import type {
  BugTicket,
  CompatReport,
  DiagnosticCheck,
  DiscoveryResult,
  LogEntry,
  LogSource,
  PhpIniState,
  SiteInfo,
  XdebugConfig,
} from "../types";

interface DebugBugsPageProps {
  sites: SiteInfo[];
  runtimes: DiscoveryResult | null;
  bugs: BugTicket[];
  initialCompatSite?: string | null;
  onBugsChanged: () => void;
  onToast: (kind: "success" | "error" | "info", msg: string) => void;
}

const levelStyles: Record<string, string> = {
  fatal: "bg-rose-500/20 text-rose-400 border-rose-500/30",
  error: "bg-red-500/15 text-red-400 border-red-500/25",
  warning: "bg-amber-500/15 text-amber-400 border-amber-500/25",
  notice: "bg-blue-500/15 text-blue-400 border-blue-500/25",
  info: "bg-zinc-500/15 text-zinc-400 border-zinc-500/25",
};

const sevStyles: Record<string, string> = {
  critical: "bg-rose-500/20 text-rose-400",
  high: "bg-orange-500/20 text-orange-400",
  medium: "bg-amber-500/20 text-amber-400",
  low: "bg-blue-500/20 text-blue-400",
};

export function DebugBugsPage({
  sites,
  runtimes,
  bugs,
  initialCompatSite,
  onBugsChanged,
  onToast,
}: DebugBugsPageProps) {
  const [tab, setTab] = useState<"logs" | "diagnostics" | "tracker">(
    initialCompatSite ? "diagnostics" : "logs"
  );

  // Logs state
  const [sources, setSources] = useState<LogSource[]>([]);
  const [sourceId, setSourceId] = useState("php_error");
  const [entries, setEntries] = useState<LogEntry[]>([]);
  const [levelFilter, setLevelFilter] = useState("all");
  const [logSearch, setLogSearch] = useState("");
  const [expanded, setExpanded] = useState<Record<string, boolean>>({});
  const [autoRefresh, setAutoRefresh] = useState(false);

  // Diagnostics & Xdebug
  const [checks, setChecks] = useState<DiagnosticCheck[]>([]);
  const [runningDiag, setRunningDiag] = useState(false);
  const [compatSite, setCompatSite] = useState(initialCompatSite ?? sites[0]?.name ?? "");
  const [compatPhp, setCompatPhp] = useState(runtimes?.php.at(-1)?.folder_name ?? "");
  const [compatReport, setCompatReport] = useState<CompatReport | null>(null);
  const [scanningCompat, setScanningCompat] = useState(false);
  const [iniState, setIniState] = useState<PhpIniState | null>(null);
  const [xdDraft, setXdDraft] = useState<XdebugConfig | null>(null);

  // Bug tracker
  const [bugSiteFilter, setBugSiteFilter] = useState("all");
  const [bugStatusFilter, setBugStatusFilter] = useState("all");
  const [showNewBug, setShowNewBug] = useState(false);
  const [bugForm, setBugForm] = useState({
    site_name: "global",
    title: "",
    description: "",
    severity: "medium",
    file_path: "",
    line_number: "",
    log_excerpt: "",
  });

  const activePhp = runtimes?.php.find((p) => p.is_active) ?? runtimes?.php[0] ?? null;

  useEffect(() => {
    if (initialCompatSite) {
      setTab("diagnostics");
      setCompatSite(initialCompatSite);
    }
  }, [initialCompatSite]);

  useEffect(() => {
    api.listLogSources().then((s) => {
      setSources(s);
      if (s.length > 0 && !s.some((x) => x.id === sourceId)) {
        const firstExisting = s.find((x) => x.exists) ?? s[0];
        setSourceId(firstExisting.id);
      }
    });
  }, []);

  const fetchLogs = async (id = sourceId) => {
    try {
      setEntries(await api.readLogs(id, 300));
    } catch (e) {
      onToast("error", String(e));
    }
  };

  useEffect(() => {
    if (tab === "logs") fetchLogs(sourceId);
  }, [tab, sourceId]);

  useEffect(() => {
    if (!autoRefresh || tab !== "logs") return;
    const t = setInterval(() => fetchLogs(sourceId), 2500);
    return () => clearInterval(t);
  }, [autoRefresh, tab, sourceId]);

  useEffect(() => {
    if (tab === "diagnostics" && activePhp) {
      api
        .getPhpIni(activePhp.path)
        .then((s) => {
          setIniState(s);
          setXdDraft(s.xdebug);
        })
        .catch(() => {});
    }
  }, [tab, activePhp?.path]);

  const handleClearLog = async () => {
    try {
      const msg = await api.clearLog(sourceId);
      onToast("success", msg);
      fetchLogs(sourceId);
    } catch (e) {
      onToast("error", String(e));
    }
  };

  const captureLogAsBug = (entry: LogEntry) => {
    setBugForm({
      site_name: sites[0]?.name ?? "global",
      title: entry.message.slice(0, 100),
      description: `Captured from ${entry.source}${entry.timestamp ? ` at ${entry.timestamp}` : ""}.`,
      severity: entry.level === "fatal" ? "critical" : entry.level === "error" ? "high" : "medium",
      file_path: entry.file ?? "",
      line_number: entry.line ? String(entry.line) : "",
      log_excerpt: [entry.message, ...entry.stack_trace].join("\n"),
    });
    setShowNewBug(true);
  };

  const handleCreateBug = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      await api.createBug({
        site_name: bugForm.site_name,
        title: bugForm.title,
        description: bugForm.description,
        severity: bugForm.severity,
        tags: [],
        file_path: bugForm.file_path || null,
        line_number: bugForm.line_number ? parseInt(bugForm.line_number, 10) : null,
        log_excerpt: bugForm.log_excerpt || null,
        php_version: activePhp?.version ?? null,
      });
      onToast("success", "Bug ticket created.");
      setShowNewBug(false);
      setBugForm({
        site_name: "global",
        title: "",
        description: "",
        severity: "medium",
        file_path: "",
        line_number: "",
        log_excerpt: "",
      });
      onBugsChanged();
      setTab("tracker");
    } catch (err) {
      onToast("error", String(err));
    }
  };

  const handleRunDiag = async () => {
    setRunningDiag(true);
    try {
      setChecks(await api.runDiagnostics());
    } catch (e) {
      onToast("error", String(e));
    } finally {
      setRunningDiag(false);
    }
  };

  const handleScanCompat = async () => {
    if (!compatSite || !compatPhp) return;
    setScanningCompat(true);
    try {
      setCompatReport(await api.scanPhpCompat(compatSite, compatPhp));
    } catch (e) {
      onToast("error", String(e));
    } finally {
      setScanningCompat(false);
    }
  };

  const handleSaveXdebug = async () => {
    if (!iniState || !xdDraft) return;
    try {
      await api.saveXdebugConfig(iniState.php_dir, xdDraft);
      onToast("success", "Saved Xdebug configuration. Reload web server to apply.");
    } catch (e) {
      onToast("error", String(e));
    }
  };

  const handleExportMd = async () => {
    const md = await api.exportBugsMd();
    await navigator.clipboard.writeText(md);
    onToast("success", "Markdown bug report copied to clipboard.");
  };

  const filteredLogs = entries.filter((e) => {
    if (levelFilter === "errors" && e.level !== "fatal" && e.level !== "error") return false;
    if (levelFilter === "warning" && e.level !== "warning") return false;
    if (levelFilter === "notice" && e.level !== "notice") return false;
    if (logSearch.trim()) {
      const q = logSearch.toLowerCase();
      return (
        e.message.toLowerCase().includes(q) ||
        (e.file ?? "").toLowerCase().includes(q)
      );
    }
    return true;
  });

  const filteredBugs = bugs.filter((b) => {
    if (bugSiteFilter !== "all" && b.site_name !== bugSiteFilter) return false;
    if (bugStatusFilter !== "all" && b.status !== bugStatusFilter) return false;
    return true;
  });

  return (
    <div className="space-y-4">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h1 className="text-lg font-semibold tracking-tight">Debug Center & Bug Tracker</h1>
          <p className="text-xs opacity-65">
            Parse live server errors with stack traces, manage Xdebug, scan PHP compatibility, and track site issues.
          </p>
        </div>
        <button
          onClick={() => setShowNewBug(true)}
          className="inline-flex items-center gap-1.5 rounded-lg bg-blue-600 px-3 py-1.5 text-xs font-semibold text-white hover:bg-blue-500"
        >
          <Plus className="h-3.5 w-3.5" />
          New Bug Ticket
        </button>
      </div>

      {/* Sub-tabs */}
      <div className="flex gap-1 border-b pb-2" style={{ borderColor: "var(--border-subtle)" }}>
        <button
          onClick={() => setTab("logs")}
          className={`inline-flex items-center gap-1.5 rounded-md px-3 py-1.5 text-xs font-medium ${
            tab === "logs" ? "bg-blue-600 text-white" : "opacity-75 hover:opacity-100"
          }`}
        >
          <FileText className="h-3.5 w-3.5" /> Live Error Logs
        </button>
        <button
          onClick={() => setTab("diagnostics")}
          className={`inline-flex items-center gap-1.5 rounded-md px-3 py-1.5 text-xs font-medium ${
            tab === "diagnostics" ? "bg-blue-600 text-white" : "opacity-75 hover:opacity-100"
          }`}
        >
          <Stethoscope className="h-3.5 w-3.5" /> Xdebug & Diagnostics
        </button>
        <button
          onClick={() => setTab("tracker")}
          className={`inline-flex items-center gap-1.5 rounded-md px-3 py-1.5 text-xs font-medium ${
            tab === "tracker" ? "bg-blue-600 text-white" : "opacity-75 hover:opacity-100"
          }`}
        >
          <Bug className="h-3.5 w-3.5" /> Bug Tracker
          <span className="rounded bg-black/20 px-1.5 py-0.5 font-mono text-[10px]">
            {bugs.filter((b) => b.status === "open" || b.status === "in_progress").length}
          </span>
        </button>
      </div>

      {/* TAB 1: LIVE ERROR LOGS */}
      {tab === "logs" && (
        <div className="space-y-3">
          <div className="flex flex-wrap items-center gap-2">
            <select
              value={sourceId}
              onChange={(e) => setSourceId(e.target.value)}
              className="rounded-lg border px-2.5 py-1.5 text-xs outline-none"
              style={{
                backgroundColor: "var(--bg-card)",
                borderColor: "var(--border-subtle)",
                color: "var(--text-primary)",
              }}
            >
              {sources.map((s) => (
                <option key={s.id} value={s.id}>
                  {s.label} {s.exists ? "" : "(empty)"}
                </option>
              ))}
            </select>

            <input
              value={logSearch}
              onChange={(e) => setLogSearch(e.target.value)}
              placeholder="Filter log messages…"
              className="min-w-[180px] flex-1 rounded-lg border px-3 py-1.5 text-xs outline-none focus:border-blue-500"
              style={{ backgroundColor: "var(--bg-card)", borderColor: "var(--border-subtle)" }}
            />

            <div className="flex gap-1">
              {(["all", "errors", "warning", "notice"] as const).map((lv) => (
                <button
                  key={lv}
                  onClick={() => setLevelFilter(lv)}
                  className={`rounded-md border px-2 py-1 text-[11px] font-medium capitalize ${
                    levelFilter === lv
                      ? "border-blue-500 bg-blue-600 text-white"
                      : "opacity-75"
                  }`}
                  style={{ borderColor: levelFilter === lv ? undefined : "var(--border-subtle)" }}
                >
                  {lv}
                </button>
              ))}
            </div>

            <label className="flex cursor-pointer items-center gap-1.5 text-xs opacity-80">
              <input
                type="checkbox"
                checked={autoRefresh}
                onChange={(e) => setAutoRefresh(e.target.checked)}
                className="accent-emerald-500"
              />
              Auto
            </label>

            <button
              onClick={() => fetchLogs(sourceId)}
              className="rounded-md border p-1.5 hover:border-blue-500/50"
              style={{ borderColor: "var(--border-strong)" }}
              title="Refresh logs"
            >
              <RefreshCw className="h-3.5 w-3.5" />
            </button>
            <button
              onClick={handleClearLog}
              className="rounded-md border p-1.5 text-rose-500 hover:bg-rose-500/10"
              style={{ borderColor: "var(--border-strong)" }}
              title="Clear log file"
            >
              <Trash2 className="h-3.5 w-3.5" />
            </button>
          </div>

          <div
            className="max-h-[460px] divide-y overflow-y-auto rounded-xl border"
            style={{ backgroundColor: "var(--bg-card)", borderColor: "var(--border-subtle)" }}
          >
            {filteredLogs.map((entry) => {
              const hasTrace = entry.stack_trace.length > 0;
              const isOpen = !!expanded[entry.id];
              return (
                <div
                  key={entry.id}
                  className="px-3.5 py-2.5 text-xs transition hover:bg-blue-500/5"
                  style={{ borderColor: "var(--border-subtle)" }}
                >
                  <div className="flex items-start justify-between gap-2">
                    <div className="min-w-0 flex-1">
                      <div className="flex flex-wrap items-center gap-2">
                        <span
                          className={`rounded border px-1.5 py-0.5 font-mono text-[10px] font-semibold uppercase ${
                            levelStyles[entry.level] ?? levelStyles.info
                          }`}
                        >
                          {entry.level}
                        </span>
                        {entry.timestamp && (
                          <span className="font-mono text-[10px] opacity-55">
                            {entry.timestamp}
                          </span>
                        )}
                        {entry.file && (
                          <span className="truncate font-mono text-[10px] text-blue-400">
                            {entry.file}
                            {entry.line ? `:${entry.line}` : ""}
                          </span>
                        )}
                      </div>
                      <p className="mt-1 font-mono text-[11px] leading-relaxed break-words">
                        {entry.message}
                      </p>
                      {hasTrace && (
                        <button
                          onClick={() =>
                            setExpanded({ ...expanded, [entry.id]: !isOpen })
                          }
                          className="mt-1 inline-flex items-center gap-1 text-[11px] text-blue-500 hover:underline"
                        >
                          {isOpen ? (
                            <ChevronDown className="h-3 w-3" />
                          ) : (
                            <ChevronRight className="h-3 w-3" />
                          )}
                          Stack trace ({entry.stack_trace.length} lines)
                        </button>
                      )}
                      {hasTrace && isOpen && (
                        <pre
                          className="mt-1.5 overflow-x-auto rounded-md p-2 font-mono text-[10px] leading-relaxed opacity-85"
                          style={{ backgroundColor: "var(--bg-elevated)" }}
                        >
                          {entry.stack_trace.join("\n")}
                        </pre>
                      )}
                    </div>
                    <button
                      onClick={() => captureLogAsBug(entry)}
                      className="shrink-0 rounded-md border px-2 py-1 text-[10px] font-medium hover:border-blue-500/60 hover:text-blue-500"
                      style={{ borderColor: "var(--border-strong)" }}
                    >
                      + Bug Ticket
                    </button>
                  </div>
                </div>
              );
            })}
            {filteredLogs.length === 0 && (
              <div className="py-12 text-center text-xs opacity-60">
                No log entries found for this source and filter.
              </div>
            )}
          </div>
        </div>
      )}

      {/* TAB 2: XDEBUG & DIAGNOSTICS */}
      {tab === "diagnostics" && (
        <div className="grid grid-cols-1 gap-4 lg:grid-cols-2">
          {/* Health Checks */}
          <div
            className="rounded-xl border p-4"
            style={{ backgroundColor: "var(--bg-card)", borderColor: "var(--border-subtle)" }}
          >
            <div className="mb-3 flex items-center justify-between">
              <h2 className="text-sm font-semibold">System Health Diagnostics</h2>
              <button
                onClick={handleRunDiag}
                disabled={runningDiag}
                className="inline-flex items-center gap-1.5 rounded-md bg-blue-600 px-2.5 py-1 text-xs font-semibold text-white hover:bg-blue-500 disabled:opacity-50"
              >
                <RefreshCw className={`h-3 w-3 ${runningDiag ? "animate-spin" : ""}`} />
                Run Check
              </button>
            </div>
            <div className="space-y-2">
              {checks.map((c) => (
                <div
                  key={c.id}
                  className="flex items-start gap-2.5 rounded-lg border p-2.5 text-xs"
                  style={{ backgroundColor: "var(--bg-elevated)", borderColor: "var(--border-subtle)" }}
                >
                  {c.status === "ok" && <CheckCircle2 className="mt-0.5 h-4 w-4 shrink-0 text-emerald-500" />}
                  {c.status === "warning" && <AlertTriangle className="mt-0.5 h-4 w-4 shrink-0 text-amber-500" />}
                  {c.status === "error" && <XCircle className="mt-0.5 h-4 w-4 shrink-0 text-rose-500" />}
                  <div>
                    <div className="font-semibold">{c.label}</div>
                    <div className="mt-0.5 font-mono text-[11px] opacity-70 break-words">{c.detail}</div>
                  </div>
                </div>
              ))}
              {checks.length === 0 && (
                <p className="py-6 text-center text-xs opacity-60">
                  Click <strong>Run Check</strong> to validate PHP, Apache/Nginx syntax, Root CA, hosts sync, and ports.
                </p>
              )}
            </div>
          </div>

          {/* Xdebug Control */}
          <div
            className="rounded-xl border p-4"
            style={{ backgroundColor: "var(--bg-card)", borderColor: "var(--border-subtle)" }}
          >
            <div className="mb-3 flex items-center justify-between">
              <div>
                <h2 className="text-sm font-semibold">Xdebug Configuration</h2>
                <p className="font-mono text-[11px] opacity-60">
                  {activePhp?.folder_name ?? "No active PHP"}
                </p>
              </div>
              {xdDraft && (
                <button
                  onClick={handleSaveXdebug}
                  className="inline-flex items-center gap-1.5 rounded-md bg-blue-600 px-2.5 py-1 text-xs font-semibold text-white hover:bg-blue-500"
                >
                  <Save className="h-3 w-3" /> Save
                </button>
              )}
            </div>

            {xdDraft ? (
              <div className="space-y-3 text-xs">
                {!xdDraft.installed && (
                  <div className="rounded-lg border border-amber-500/35 bg-amber-500/10 p-2.5 text-[11px] text-amber-400">
                    No <span className="font-mono">php_xdebug.dll</span> found in this PHP version's <span className="font-mono">ext/</span> folder.
                  </div>
                )}
                <label className="flex cursor-pointer items-center justify-between rounded-lg border p-2.5" style={{ borderColor: "var(--border-subtle)" }}>
                  <span className="font-medium">Enable Xdebug (zend_extension)</span>
                  <input
                    type="checkbox"
                    checked={xdDraft.enabled}
                    onChange={(e) => setXdDraft({ ...xdDraft, enabled: e.target.checked })}
                    className="h-4 w-4 accent-emerald-500"
                  />
                </label>
                <div className="grid grid-cols-2 gap-3">
                  <div>
                    <label className="mb-1 block opacity-70">xdebug.mode</label>
                    <input
                      value={xdDraft.mode}
                      onChange={(e) => setXdDraft({ ...xdDraft, mode: e.target.value })}
                      placeholder="debug,develop,profile"
                      className="w-full rounded-md border px-2.5 py-1.5 font-mono text-xs"
                      style={{ backgroundColor: "var(--bg-elevated)", borderColor: "var(--border-subtle)" }}
                    />
                  </div>
                  <div>
                    <label className="mb-1 block opacity-70">client_port</label>
                    <input
                      type="number"
                      value={xdDraft.client_port}
                      onChange={(e) => setXdDraft({ ...xdDraft, client_port: parseInt(e.target.value, 10) || 9003 })}
                      className="w-full rounded-md border px-2.5 py-1.5 font-mono text-xs"
                      style={{ backgroundColor: "var(--bg-elevated)", borderColor: "var(--border-subtle)" }}
                    />
                  </div>
                </div>
                <div>
                  <label className="mb-1 block opacity-70">start_with_request</label>
                  <select
                    value={xdDraft.start_with_request}
                    onChange={(e) => setXdDraft({ ...xdDraft, start_with_request: e.target.value })}
                    className="w-full rounded-md border px-2.5 py-1.5 font-mono text-xs"
                    style={{
                      backgroundColor: "var(--bg-elevated)",
                      borderColor: "var(--border-subtle)",
                      color: "var(--text-primary)",
                    }}
                  >
                    <option value="trigger">trigger</option>
                    <option value="yes">yes</option>
                    <option value="default">default</option>
                    <option value="no">no</option>
                  </select>
                </div>
              </div>
            ) : (
              <p className="py-6 text-center text-xs opacity-60">No PHP installation selected.</p>
            )}
          </div>

          {/* OLS-style PHP Compatibility Scanner */}
          <div
            className="rounded-xl border p-4 lg:col-span-2"
            style={{ backgroundColor: "var(--bg-card)", borderColor: "var(--border-subtle)" }}
          >
            <h2 className="mb-1 text-sm font-semibold">Pre-Upgrade PHP Compatibility Scanner</h2>
            <p className="mb-3 text-xs opacity-65">
              Lint up to 150 project PHP files (excluding vendor/node_modules) using a target PHP version before switching.
            </p>
            <div className="flex flex-wrap items-center gap-2">
              <select
                value={compatSite}
                onChange={(e) => setCompatSite(e.target.value)}
                className="rounded-lg border px-2.5 py-1.5 text-xs"
                style={{
                  backgroundColor: "var(--bg-elevated)",
                  borderColor: "var(--border-subtle)",
                  color: "var(--text-primary)",
                }}
              >
                {sites.map((s) => (
                  <option key={s.name} value={s.name}>{s.name}</option>
                ))}
              </select>
              <select
                value={compatPhp}
                onChange={(e) => setCompatPhp(e.target.value)}
                className="rounded-lg border px-2.5 py-1.5 font-mono text-xs"
                style={{
                  backgroundColor: "var(--bg-elevated)",
                  borderColor: "var(--border-subtle)",
                  color: "var(--text-primary)",
                }}
              >
                {runtimes?.php.map((p) => (
                  <option key={p.folder_name} value={p.folder_name}>
                    {p.folder_name}
                  </option>
                ))}
              </select>
              <button
                onClick={handleScanCompat}
                disabled={scanningCompat || !compatSite || !compatPhp}
                className="rounded-lg bg-blue-600 px-3.5 py-1.5 text-xs font-semibold text-white hover:bg-blue-500 disabled:opacity-50"
              >
                {scanningCompat ? "Scanning…" : "Run Syntax Scan"}
              </button>
            </div>
            {compatReport && (
              <div className="mt-3 rounded-lg border p-3 text-xs" style={{ backgroundColor: "var(--bg-elevated)", borderColor: "var(--border-subtle)" }}>
                <div className="font-semibold">
                  Scanned {compatReport.files_scanned} file(s) with PHP {compatReport.php_version}:{" "}
                  <span className={compatReport.issues.length === 0 ? "text-emerald-500" : "text-rose-400"}>
                    {compatReport.issues.length} issue(s) found
                  </span>
                </div>
                {compatReport.issues.length > 0 && (
                  <div className="mt-2 max-h-40 space-y-1.5 overflow-y-auto">
                    {compatReport.issues.map((iss, i) => (
                      <div key={i} className="rounded border border-rose-500/30 bg-rose-500/10 p-2 font-mono text-[11px]">
                        <div className="font-semibold text-rose-400">{iss.file}</div>
                        <div className="opacity-85">{iss.message}</div>
                      </div>
                    ))}
                  </div>
                )}
              </div>
            )}
          </div>
        </div>
      )}

      {/* TAB 3: PER-SITE BUG TRACKER */}
      {tab === "tracker" && (
        <div className="space-y-3">
          <div className="flex flex-wrap items-center justify-between gap-2">
            <div className="flex flex-wrap items-center gap-2">
              <select
                value={bugSiteFilter}
                onChange={(e) => setBugSiteFilter(e.target.value)}
                className="rounded-lg border px-2.5 py-1.5 text-xs"
                style={{
                  backgroundColor: "var(--bg-card)",
                  borderColor: "var(--border-subtle)",
                  color: "var(--text-primary)",
                }}
              >
                <option value="all">All Sites</option>
                <option value="global">global</option>
                {sites.map((s) => (
                  <option key={s.name} value={s.name}>{s.name}</option>
                ))}
              </select>
              <select
                value={bugStatusFilter}
                onChange={(e) => setBugStatusFilter(e.target.value)}
                className="rounded-lg border px-2.5 py-1.5 text-xs"
                style={{
                  backgroundColor: "var(--bg-card)",
                  borderColor: "var(--border-subtle)",
                  color: "var(--text-primary)",
                }}
              >
                <option value="all">All Statuses</option>
                <option value="open">Open</option>
                <option value="in_progress">In Progress</option>
                <option value="resolved">Resolved</option>
                <option value="closed">Closed</option>
              </select>
            </div>
            <button
              onClick={handleExportMd}
              className="inline-flex items-center gap-1.5 rounded-lg border px-3 py-1.5 text-xs font-medium"
              style={{ borderColor: "var(--border-strong)" }}
            >
              <Download className="h-3.5 w-3.5" />
              Copy Markdown Report
            </button>
          </div>

          <div className="space-y-2.5">
            {filteredBugs.map((b) => (
              <div
                key={b.id}
                className="rounded-xl border p-4"
                style={{ backgroundColor: "var(--bg-card)", borderColor: "var(--border-subtle)" }}
              >
                <div className="flex flex-wrap items-start justify-between gap-2">
                  <div className="min-w-0 flex-1">
                    <div className="flex flex-wrap items-center gap-2">
                      <span className="font-mono text-[11px] opacity-55">{b.id}</span>
                      <span className={`rounded px-1.5 py-0.5 text-[10px] font-semibold uppercase ${sevStyles[b.severity]}`}>
                        {b.severity}
                      </span>
                      <span className="rounded bg-blue-500/15 px-1.5 py-0.5 font-mono text-[10px] text-blue-400">
                        {b.site_name}
                      </span>
                    </div>
                    <h3 className="mt-1 text-sm font-semibold">{b.title}</h3>
                    {b.description && (
                      <p className="mt-1 text-xs opacity-75">{b.description}</p>
                    )}
                    {b.file_path && (
                      <div className="mt-1 font-mono text-[11px] text-blue-400">
                        {b.file_path}
                        {b.line_number ? `:${b.line_number}` : ""}
                      </div>
                    )}
                    {b.log_excerpt && (
                      <pre
                        className="mt-2 max-h-28 overflow-auto rounded-md p-2 font-mono text-[10px] opacity-85"
                        style={{ backgroundColor: "var(--bg-elevated)" }}
                      >
                        {b.log_excerpt}
                      </pre>
                    )}
                  </div>
                  <div className="flex items-center gap-2">
                    <select
                      value={b.status}
                      onChange={async (e) => {
                        await api.updateBug({ id: b.id, status: e.target.value });
                        onBugsChanged();
                      }}
                      className="rounded-md border px-2 py-1 text-[11px]"
                      style={{
                        backgroundColor: "var(--bg-elevated)",
                        borderColor: "var(--border-subtle)",
                        color: "var(--text-primary)",
                      }}
                    >
                      <option value="open">Open</option>
                      <option value="in_progress">In Progress</option>
                      <option value="resolved">Resolved</option>
                      <option value="closed">Closed</option>
                    </select>
                    <button
                      onClick={async () => {
                        await api.deleteBug(b.id);
                        onBugsChanged();
                        onToast("success", `Deleted ${b.id}`);
                      }}
                      className="rounded p-1.5 opacity-60 hover:bg-rose-500/15 hover:text-rose-500 hover:opacity-100"
                    >
                      <Trash2 className="h-3.5 w-3.5" />
                    </button>
                  </div>
                </div>
              </div>
            ))}
            {filteredBugs.length === 0 && (
              <div
                className="rounded-xl border border-dashed p-10 text-center text-xs opacity-60"
                style={{ borderColor: "var(--border-strong)" }}
              >
                No bug tickets match this filter. Capture errors straight from <strong>Live Error Logs</strong> or click <strong>New Bug Ticket</strong>.
              </div>
            )}
          </div>
        </div>
      )}

      {/* New Bug Modal */}
      {showNewBug && (
        <div
          className="fixed inset-0 z-50 flex items-center justify-center bg-black/60 p-4 backdrop-blur-xs"
          onClick={() => setShowNewBug(false)}
        >
          <form
            onSubmit={handleCreateBug}
            onClick={(e) => e.stopPropagation()}
            className="w-full max-w-lg space-y-3 rounded-xl border p-5 shadow-2xl"
            style={{ backgroundColor: "var(--bg-card)", borderColor: "var(--border-strong)" }}
          >
            <div className="flex items-center justify-between">
              <h3 className="text-sm font-semibold">Create Bug Ticket</h3>
              <button type="button" onClick={() => setShowNewBug(false)} className="opacity-60 hover:opacity-100">
                <X className="h-4 w-4" />
              </button>
            </div>
            <div className="grid grid-cols-2 gap-3">
              <div>
                <label className="mb-1 block text-xs opacity-70">Site</label>
                <select
                  value={bugForm.site_name}
                  onChange={(e) => setBugForm({ ...bugForm, site_name: e.target.value })}
                  className="w-full rounded-md border px-2.5 py-1.5 text-xs"
                  style={{
                    backgroundColor: "var(--bg-elevated)",
                    borderColor: "var(--border-subtle)",
                    color: "var(--text-primary)",
                  }}
                >
                  <option value="global">global</option>
                  {sites.map((s) => (
                    <option key={s.name} value={s.name}>{s.name}</option>
                  ))}
                </select>
              </div>
              <div>
                <label className="mb-1 block text-xs opacity-70">Severity</label>
                <select
                  value={bugForm.severity}
                  onChange={(e) => setBugForm({ ...bugForm, severity: e.target.value })}
                  className="w-full rounded-md border px-2.5 py-1.5 text-xs"
                  style={{
                    backgroundColor: "var(--bg-elevated)",
                    borderColor: "var(--border-subtle)",
                    color: "var(--text-primary)",
                  }}
                >
                  <option value="critical">Critical</option>
                  <option value="high">High</option>
                  <option value="medium">Medium</option>
                  <option value="low">Low</option>
                </select>
              </div>
            </div>
            <div>
              <label className="mb-1 block text-xs opacity-70">Title</label>
              <input
                required
                value={bugForm.title}
                onChange={(e) => setBugForm({ ...bugForm, title: e.target.value })}
                className="w-full rounded-md border px-3 py-1.5 text-xs outline-none focus:border-blue-500"
                style={{ backgroundColor: "var(--bg-elevated)", borderColor: "var(--border-subtle)" }}
              />
            </div>
            <div>
              <label className="mb-1 block text-xs opacity-70">Description</label>
              <textarea
                rows={2}
                value={bugForm.description}
                onChange={(e) => setBugForm({ ...bugForm, description: e.target.value })}
                className="w-full rounded-md border px-3 py-1.5 text-xs outline-none focus:border-blue-500"
                style={{ backgroundColor: "var(--bg-elevated)", borderColor: "var(--border-subtle)" }}
              />
            </div>
            <div className="grid grid-cols-3 gap-2">
              <div className="col-span-2">
                <label className="mb-1 block text-xs opacity-70">File Path</label>
                <input
                  value={bugForm.file_path}
                  onChange={(e) => setBugForm({ ...bugForm, file_path: e.target.value })}
                  className="w-full rounded-md border px-2.5 py-1.5 font-mono text-xs"
                  style={{ backgroundColor: "var(--bg-elevated)", borderColor: "var(--border-subtle)" }}
                />
              </div>
              <div>
                <label className="mb-1 block text-xs opacity-70">Line</label>
                <input
                  type="number"
                  value={bugForm.line_number}
                  onChange={(e) => setBugForm({ ...bugForm, line_number: e.target.value })}
                  className="w-full rounded-md border px-2.5 py-1.5 font-mono text-xs"
                  style={{ backgroundColor: "var(--bg-elevated)", borderColor: "var(--border-subtle)" }}
                />
              </div>
            </div>
            {bugForm.log_excerpt && (
              <div>
                <label className="mb-1 block text-xs opacity-70">Captured Log Excerpt</label>
                <textarea
                  rows={3}
                  value={bugForm.log_excerpt}
                  onChange={(e) => setBugForm({ ...bugForm, log_excerpt: e.target.value })}
                  className="w-full rounded-md border px-2.5 py-1.5 font-mono text-[10px]"
                  style={{ backgroundColor: "var(--bg-elevated)", borderColor: "var(--border-subtle)" }}
                />
              </div>
            )}
            <div className="flex justify-end gap-2 pt-1">
              <button
                type="button"
                onClick={() => setShowNewBug(false)}
                className="rounded-md border px-3 py-1.5 text-xs"
                style={{ borderColor: "var(--border-strong)" }}
              >
                Cancel
              </button>
              <button
                type="submit"
                className="rounded-md bg-blue-600 px-3.5 py-1.5 text-xs font-semibold text-white hover:bg-blue-500"
              >
                Save Ticket
              </button>
            </div>
          </form>
        </div>
      )}
    </div>
  );
}
