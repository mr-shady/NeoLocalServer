import { useEffect, useState } from "react";
import { Database, Plus, Archive, RotateCcw, Trash2, RefreshCw, HardDrive } from "lucide-react";
import { api, formatBytes } from "../api";
import type { BackupFile, DatabaseOverview, ServiceStatus } from "../types";

interface DatabasesPageProps {
  services: ServiceStatus[];
  onStartMysql: () => void;
  onToast: (kind: "success" | "error" | "info", msg: string) => void;
}

export function DatabasesPage({ services, onStartMysql, onToast }: DatabasesPageProps) {
  const [overview, setOverview] = useState<DatabaseOverview | null>(null);
  const [backups, setBackups] = useState<BackupFile[]>([]);
  const [newDb, setNewDb] = useState("");
  const [loading, setLoading] = useState(false);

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
      load();
    } catch (e) {
      onToast("error", String(e));
    }
  };

  const isSys = (n: string) =>
    ["mysql", "information_schema", "performance_schema", "sys"].includes(n.toLowerCase());

  const shownDbs = overview?.running
    ? overview.live_databases
    : overview?.offline_databases ?? [];

  return (
    <div className="space-y-4">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h1 className="text-lg font-semibold tracking-tight">Databases & Snapshots</h1>
          <p className="text-xs opacity-65">
            Default engine:{" "}
            <span className="font-mono font-semibold uppercase text-emerald-400">
              {overview?.engine || "mariadb"} {overview?.version}
            </span>{" "}
            • Data dir: <span className="font-mono">{overview?.data_dir ?? "—"}</span>
          </p>
        </div>
        <div className="flex items-center gap-2">
          {!overview?.running && (
            <button
              onClick={onStartMysql}
              className="rounded-lg bg-emerald-600 px-3 py-1.5 text-xs font-semibold text-white hover:bg-emerald-500"
            >
              Start {overview?.engine === "mysql" ? "MySQL" : "MariaDB"}
            </button>
          )}
          <button
            onClick={load}
            className="inline-flex items-center gap-1.5 rounded-lg border px-3 py-1.5 text-xs font-medium"
            style={{ borderColor: "var(--border-strong)" }}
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
          className="flex-1 rounded-lg border px-3 py-1.5 font-mono text-xs outline-none focus:border-emerald-500"
          style={{ backgroundColor: "var(--bg-card)", borderColor: "var(--border-subtle)" }}
        />
        <button
          type="submit"
          disabled={!newDb.trim() || !overview?.running}
          className="inline-flex items-center gap-1.5 rounded-lg bg-emerald-600 px-3.5 py-1.5 text-xs font-semibold text-white hover:bg-emerald-500 disabled:opacity-45"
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
          className="overflow-hidden rounded-xl border"
          style={{ backgroundColor: "var(--bg-card)", borderColor: "var(--border-subtle)" }}
        >
          <div
            className="flex items-center justify-between border-b px-4 py-2.5 text-xs font-semibold"
            style={{ borderColor: "var(--border-subtle)" }}
          >
            <span>Databases ({shownDbs.length})</span>
            <span
              className={`rounded px-1.5 py-0.5 text-[10px] font-medium ${
                overview?.running
                  ? "bg-emerald-500/15 text-emerald-400"
                  : "bg-amber-500/15 text-amber-400"
              }`}
            >
              {overview?.running ? "Live Server" : "On Disk"}
            </span>
          </div>
          <div className="max-h-96 divide-y overflow-y-auto" style={{ borderColor: "var(--border-subtle)" }}>
            {shownDbs.map((db) => (
              <div
                key={db}
                className="flex items-center justify-between px-4 py-2.5 text-xs"
                style={{ borderColor: "var(--border-subtle)" }}
              >
                <div className="flex items-center gap-2 font-mono font-medium">
                  <Database className="h-3.5 w-3.5 text-emerald-500" />
                  <span>{db}</span>
                </div>
                {overview?.running && (
                  <div className="flex items-center gap-1.5">
                    <button
                      onClick={() => handleBackup(db)}
                      className="inline-flex items-center gap-1 rounded border px-2 py-1 text-[11px] hover:border-emerald-500/50 hover:text-emerald-400"
                      style={{ borderColor: "var(--border-strong)" }}
                    >
                      <Archive className="h-3 w-3" /> Snapshot
                    </button>
                    {!isSys(db) && (
                      <button
                        onClick={() => handleDrop(db)}
                        className="rounded p-1.5 opacity-60 hover:bg-rose-500/15 hover:text-rose-500 hover:opacity-100"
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
          className="overflow-hidden rounded-xl border"
          style={{ backgroundColor: "var(--bg-card)", borderColor: "var(--border-subtle)" }}
        >
          <div className="border-b px-4 py-2.5 text-xs font-semibold" style={{ borderColor: "var(--border-subtle)" }}>
            Saved Snapshots ({backups.length})
          </div>
          <div className="max-h-96 divide-y overflow-y-auto" style={{ borderColor: "var(--border-subtle)" }}>
            {backups.map((b) => (
              <div
                key={b.path}
                className="flex items-center justify-between gap-2 px-4 py-2.5 text-xs"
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
                  className="inline-flex shrink-0 items-center gap-1 rounded border px-2.5 py-1 text-[11px] font-medium hover:border-emerald-500/60 hover:text-emerald-400 disabled:opacity-40"
                  style={{ borderColor: "var(--border-strong)" }}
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
    </div>
  );
}
