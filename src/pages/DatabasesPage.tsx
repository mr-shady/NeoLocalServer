import { useEffect, useState } from "react";
import {
  Database,
  Plus,
  Archive,
  RotateCcw,
  Trash2,
  RefreshCw,
  HardDrive,
  ExternalLink,
  TerminalSquare,
} from "lucide-react";
import { openUrl } from "@tauri-apps/plugin-opener";
import { api, formatBytes } from "../api";
import { BrandIcon } from "../components/BrandIcons";
import type { BackupFile, DatabaseOverview, ServiceStatus } from "../types";

interface DatabasesPageProps {
  services: ServiceStatus[];
  phpmyadminUrl: string;
  onStartMysql: () => void;
  onToast: (kind: "success" | "error" | "info", msg: string) => void;
}

export function DatabasesPage({
  services,
  phpmyadminUrl,
  onStartMysql,
  onToast,
}: DatabasesPageProps) {
  const [overview, setOverview] = useState<DatabaseOverview | null>(null);
  const [backups, setBackups] = useState<BackupFile[]>([]);
  const [newDb, setNewDb] = useState("");
  const [loading, setLoading] = useState(false);
  const [confirmDrop, setConfirmDrop] = useState<string | null>(null);

  const mysqlRunning = services.some((s) => s.id === "mysql" && s.running);

  const load = async () => {
    setLoading(true);
    try {
      const [ov, bList] = await Promise.all([
        api.listDatabasesFull(),
        api.listDbBackups(),
      ]);
      setOverview(ov);
      setBackups(bList);
    } catch (e) {
      onToast("error", String(e));
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    load();
  }, [mysqlRunning]);

  const handleCreate = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!newDb.trim()) return;
    try {
      const msg = await api.createDatabase(newDb.trim());
      onToast("success", msg);
      setNewDb("");
      load();
    } catch (err) {
      onToast("error", String(err));
    }
  };

  const handleBackup = async (name: string) => {
    try {
      const b = await api.backupDatabase(name);
      onToast("success", `Snapshot saved: ${b.file_name} (${formatBytes(b.size_bytes)})`);
      load();
    } catch (e) {
      onToast("error", String(e));
    }
  };

  const handleRestore = async (b: BackupFile) => {
    try {
      const msg = await api.restoreDatabase(b.db_name, b.path);
      onToast("success", msg);
    } catch (e) {
      onToast("error", String(e));
    }
  };

  const handleDrop = async (name: string) => {
    try {
      const msg = await api.dropDatabase(name);
      onToast("success", msg);
      setConfirmDrop(null);
      load();
    } catch (e) {
      onToast("error", String(e));
    }
  };

  const handleOpenSqlClient = async (dbName: string) => {
    try {
      const msg = await api.openDatabaseInClient(dbName);
      onToast("info", msg);
    } catch (e) {
      onToast("error", String(e));
    }
  };

  const handleOpenInPma = (dbName: string) => {
    const base = phpmyadminUrl.replace(/\/$/, "");
    openUrl(`${base}/index.php?route=/database/structure&db=${encodeURIComponent(dbName)}`);
  };

  const isSys = (n: string) =>
    ["mysql", "information_schema", "performance_schema", "sys"].includes(n.toLowerCase());

  const shownDbs = overview?.running
    ? overview.live_databases
    : overview?.offline_databases ?? [];

  return (
    <div className="space-y-4">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div className="flex items-center gap-3">
          <BrandIcon id="mysql" engine={overview?.engine} className="h-9 w-9 shrink-0" />
          <div>
            <h1 className="text-lg font-bold tracking-tight">Databases & Snapshots</h1>
            <p className="text-xs opacity-65">
              Default engine:{" "}
              <span className="font-mono font-semibold uppercase text-[var(--accent)]">
                {overview?.engine || "mariadb"} {overview?.version}
              </span>{" "}
              • Data dir: <span className="font-mono">{overview?.data_dir ?? "—"}</span>
            </p>
          </div>
        </div>
        <div className="flex flex-wrap items-center gap-2">
          {!overview?.running && (
            <button
              onClick={onStartMysql}
              className="btn-accent rounded-xl px-3.5 py-1.5 text-xs font-semibold"
            >
              Start {overview?.engine === "mysql" ? "MySQL" : "MariaDB"}
            </button>
          )}
          <button
            onClick={() => openUrl(phpmyadminUrl)}
            className="btn-surface inline-flex items-center gap-1.5 rounded-xl px-3 py-1.5 text-xs font-semibold"
            title={`Open ${phpmyadminUrl}`}
          >
            <BrandIcon id="phpmyadmin" className="h-4 w-4" />
            <span>Open phpMyAdmin</span>
            <ExternalLink className="h-3 w-3 opacity-60" />
          </button>
          <button
            onClick={load}
            className="btn-surface inline-flex items-center gap-1.5 rounded-xl px-3 py-1.5 text-xs font-medium"
          >
            <RefreshCw className={`h-3.5 w-3.5 ${loading ? "animate-spin" : ""}`} /> Refresh
          </button>
        </div>
      </div>

      {/* Create DB bar */}
      <form onSubmit={handleCreate} className="flex max-w-md gap-2">
        <input
          value={newDb}
          onChange={(e) => setNewDb(e.target.value)}
          placeholder="new_database_name"
          className="flex-1 rounded-xl border px-3 py-2 font-mono text-xs outline-none focus:border-[var(--accent)]"
          style={{ backgroundColor: "var(--bg-card)", borderColor: "var(--border-subtle)" }}
        />
        <button
          type="submit"
          disabled={!newDb.trim() || !overview?.running}
          className="btn-accent inline-flex items-center gap-1.5 rounded-xl px-4 py-2 text-xs font-semibold disabled:opacity-45"
        >
          <Plus className="h-3.5 w-3.5" /> Create
        </button>
      </form>

      {overview && !overview.running && overview.offline_databases.length > 0 && (
        <div className="flex items-center gap-2 rounded-xl border border-emerald-500/30 bg-emerald-500/10 p-3 text-xs text-emerald-300">
          <HardDrive className="h-4 w-4 shrink-0" />
          <span>
            Showing <strong>{overview.offline_databases.length}</strong> migrated database folder(s) detected on disk. Start MariaDB/MySQL to query, snapshot, or restore them.
          </span>
        </div>
      )}

      {overview && !overview.running && overview.error && overview.offline_databases.length === 0 && (
        <div className="rounded-xl border border-amber-500/35 bg-amber-500/10 p-3 text-xs text-amber-400">
          {overview.error}
        </div>
      )}

      <div className="grid grid-cols-1 gap-4 lg:grid-cols-2">
        <div
          className="overflow-hidden rounded-2xl border"
          style={{ backgroundColor: "var(--bg-card)", borderColor: "var(--border-subtle)" }}
        >
          <div
            className="flex items-center justify-between border-b px-4 py-3 text-xs font-semibold"
            style={{ borderColor: "var(--border-subtle)" }}
          >
            <span>Databases ({shownDbs.length})</span>
            <span
              className={`rounded-full px-2 py-0.5 text-[10px] font-semibold ${
                overview?.running
                  ? "bg-emerald-500/15 text-emerald-400"
                  : "bg-amber-500/15 text-amber-400"
              }`}
            >
              {overview?.running ? "Live Server" : "On Disk"}
            </span>
          </div>
          <div className="max-h-[420px] divide-y overflow-y-auto" style={{ borderColor: "var(--border-subtle)" }}>
            {shownDbs.map((db) => (
              <div
                key={db}
                className="flex flex-wrap items-center justify-between gap-2 px-4 py-2.5 text-xs transition hover:bg-[var(--accent-soft)]/40"
                style={{ borderColor: "var(--border-subtle)" }}
              >
                <div className="flex min-w-0 items-center gap-2 font-mono font-semibold">
                  <Database className="h-3.5 w-3.5 shrink-0 text-[var(--accent)]" />
                  <span className="truncate">{db}</span>
                </div>
                {overview?.running && (
                  <div className="flex items-center gap-1">
                    <button
                      onClick={() => handleOpenInPma(db)}
                      className="btn-surface inline-flex items-center gap-1 rounded-lg px-2 py-1 text-[11px] font-medium"
                      title={`Open ${db} in phpMyAdmin`}
                    >
                      <BrandIcon id="phpmyadmin" className="h-3.5 w-3.5" />
                      <span>phpMyAdmin</span>
                    </button>
                    <button
                      onClick={() => handleOpenSqlClient(db)}
                      className="btn-surface inline-flex items-center gap-1 rounded-lg px-2 py-1 text-[11px] font-medium"
                      title={`Open ${db} in SQL Client (HeidiSQL / CLI)`}
                    >
                      <TerminalSquare className="h-3.5 w-3.5" />
                      <span>SQL</span>
                    </button>
                    <button
                      onClick={() => handleBackup(db)}
                      className="icon-btn"
                      title={`Save .sql Snapshot of ${db}`}
                    >
                      <Archive className="h-3.5 w-3.5" />
                    </button>
                    {!isSys(db) && (
                      <button
                        onClick={() => setConfirmDrop(db)}
                        className="rounded-lg p-1.5 opacity-60 transition hover:bg-rose-500/15 hover:text-rose-400 hover:opacity-100"
                        title={`Delete database ${db}`}
                      >
                        <Trash2 className="h-3.5 w-3.5" />
                      </button>
                    )}
                  </div>
                )}
              </div>
            ))}
            {shownDbs.length === 0 && (
              <div className="p-8 text-center text-xs opacity-60">
                No databases found yet. Start MariaDB/MySQL or migrate from Laragon.
              </div>
            )}
          </div>
        </div>

        <div
          className="overflow-hidden rounded-2xl border"
          style={{ backgroundColor: "var(--bg-card)", borderColor: "var(--border-subtle)" }}
        >
          <div
            className="border-b px-4 py-3 text-xs font-semibold"
            style={{ borderColor: "var(--border-subtle)" }}
          >
            Saved Snapshots ({backups.length})
          </div>
          <div className="max-h-[420px] divide-y overflow-y-auto" style={{ borderColor: "var(--border-subtle)" }}>
            {backups.map((b) => (
              <div
                key={b.path}
                className="flex items-center justify-between gap-2 px-4 py-2.5 text-xs transition hover:bg-[var(--accent-soft)]/40"
                style={{ borderColor: "var(--border-subtle)" }}
              >
                <div className="min-w-0">
                  <div className="truncate font-mono font-medium">{b.file_name}</div>
                  <div className="text-[11px] opacity-60">
                    DB: {b.db_name} • {formatBytes(b.size_bytes)}
                  </div>
                </div>
                <button
                  disabled={!overview?.running}
                  onClick={() => handleRestore(b)}
                  className="btn-surface inline-flex shrink-0 items-center gap-1 rounded-lg px-2.5 py-1 text-[11px] font-medium disabled:opacity-40"
                >
                  <RotateCcw className="h-3 w-3" /> Restore
                </button>
              </div>
            ))}
            {backups.length === 0 && (
              <div className="p-8 text-center text-xs opacity-60">
                No SQL snapshots saved yet.
              </div>
            )}
          </div>
        </div>
      </div>

      {/* Delete DB Confirmation Modal */}
      {confirmDrop && (
        <div
          className="fixed inset-0 z-50 flex items-center justify-center bg-black/65 p-4 backdrop-blur-xs"
          onClick={() => setConfirmDrop(null)}
        >
          <div
            onClick={(e) => e.stopPropagation()}
            className="w-full max-w-sm rounded-2xl border p-5 shadow-2xl"
            style={{ backgroundColor: "var(--bg-card)", borderColor: "rgba(239,68,68,0.45)" }}
          >
            <h3 className="text-sm font-bold text-rose-400">Delete Database?</h3>
            <p className="mt-2 text-xs opacity-80">
              Permanently drop database{" "}
              <span className="font-mono font-semibold">{confirmDrop}</span>? Consider saving a
              snapshot first.
            </p>
            <div className="mt-4 flex justify-end gap-2">
              <button
                onClick={() => setConfirmDrop(null)}
                className="btn-surface rounded-xl px-3.5 py-1.5 text-xs font-medium"
              >
                Cancel
              </button>
              <button
                onClick={() => handleDrop(confirmDrop)}
                className="rounded-xl bg-rose-600 px-3.5 py-1.5 text-xs font-semibold text-white hover:bg-rose-500"
              >
                Drop Database
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
