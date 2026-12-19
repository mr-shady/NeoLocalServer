import { useEffect, useState } from "react";
import {
  ArrowRightLeft,
  FolderSearch,
  Link2,
  Copy,
  CheckCircle2,
  ArrowRight,
  ArrowLeft,
} from "lucide-react";
import { open } from "@tauri-apps/plugin-dialog";
import { listen } from "@tauri-apps/api/event";
import { api, formatBytes } from "../api";
import type {
  MigrationInventory,
  MigrationProgress,
  MigrationSource,
  MigrationSummary,
} from "../types";

interface MigrationPageProps {
  onMigrated: () => void;
  onToast: (kind: "success" | "error" | "info", msg: string) => void;
}

export function MigrationPage({ onMigrated, onToast }: MigrationPageProps) {
  const [step, setStep] = useState<1 | 2 | 3 | 4>(1);
  const [sources, setSources] = useState<MigrationSource[]>([]);
  const [sourcePath, setSourcePath] = useState("");
  const [inventory, setInventory] = useState<MigrationInventory | null>(null);
  const [inspecting, setInspecting] = useState(false);

  const [incRuntimes, setIncRuntimes] = useState(true);
  const [incSites, setIncSites] = useState(true);
  const [incDbs, setIncDbs] = useState(true);
  const [incVhosts, setIncVhosts] = useState(true);

  const [mode, setMode] = useState<"link" | "copy">("link");
  const [destRoot, setDestRoot] = useState("C:\\NeoLocalServer");
  const [profileName, setProfileName] = useState("Laragon (Linked)");

  const [running, setRunning] = useState(false);
  const [progress, setProgress] = useState<MigrationProgress | null>(null);
  const [summary, setSummary] = useState<MigrationSummary | null>(null);

  useEffect(() => {
    api.detectMigrationSources().then(setSources).catch(() => {});
    const unlisten = listen<MigrationProgress>("migration-progress", (e) => {
      setProgress(e.payload);
    });
    return () => {
      unlisten.then((f) => f());
    };
  }, []);

  const inspect = async (path: string) => {
    setInspecting(true);
    setSourcePath(path);
    try {
      const inv = await api.inspectMigrationSource(path);
      setInventory(inv);
      setProfileName(
        mode === "link"
          ? `${inv.kind.toUpperCase()} (Linked)`
          : `${inv.kind.toUpperCase()} (Migrated)`
      );
      setStep(2);
    } catch (e) {
      onToast("error", String(e));
    } finally {
      setInspecting(false);
    }
  };

  const browseSource = async () => {
    const dir = await open({ directory: true, multiple: false });
    if (typeof dir === "string") inspect(dir);
  };

  const browseDest = async () => {
    const dir = await open({ directory: true, multiple: false });
    if (typeof dir === "string") setDestRoot(dir);
  };

  const execute = async () => {
    setStep(4);
    setRunning(true);
    setSummary(null);
    try {
      const res = await api.executeMigration({
        source_path: sourcePath,
        mode,
        destination_root: mode === "copy" ? destRoot : null,
        profile_name: profileName,
        include_runtimes: incRuntimes,
        include_sites: incSites,
        include_databases: incDbs,
        include_vhosts: incVhosts,
      });
      setSummary(res);
      onMigrated();
      onToast("success", "Migration completed and activated!");
    } catch (e) {
      onToast("error", String(e));
    } finally {
      setRunning(false);
    }
  };

  const steps = [
    { n: 1, label: "Detect Source" },
    { n: 2, label: "Select Items" },
    { n: 3, label: "Mode & Target" },
    { n: 4, label: "Migrate" },
  ];

  return (
    <div className="mx-auto max-w-4xl space-y-5">
      <div>
        <h1 className="text-lg font-semibold tracking-tight">Migration Wizard</h1>
        <p className="text-xs opacity-65">
          Migrate from Laragon, WAMP, or XAMPP — either Link In-Place (zero bytes copied) or perform a Safe Copy.
        </p>
      </div>

      {/* Stepper */}
      <div className="grid grid-cols-4 gap-2">
        {steps.map((s) => (
          <div
            key={s.n}
            className={`flex items-center gap-2 rounded-lg border px-3 py-2 text-xs font-medium ${
              step === s.n
                ? "border-blue-500 bg-blue-600/15 text-blue-400"
                : step > s.n
                ? "border-emerald-500/40 bg-emerald-500/10 text-emerald-500"
                : "opacity-55"
            }`}
            style={{ borderColor: step < s.n ? "var(--border-subtle)" : undefined }}
          >
            <span className="flex h-5 w-5 items-center justify-center rounded-full bg-current/15 font-mono text-[11px] font-bold">
              {s.n}
            </span>
            <span className="truncate">{s.label}</span>
          </div>
        ))}
      </div>

      {/* Step 1: Detect */}
      {step === 1 && (
        <div
          className="space-y-4 rounded-xl border p-5"
          style={{ backgroundColor: "var(--bg-card)", borderColor: "var(--border-subtle)" }}
        >
          <div className="flex items-center justify-between">
            <h2 className="text-sm font-semibold">Detected Local Server Installations</h2>
            <button
              onClick={browseSource}
              className="inline-flex items-center gap-1.5 rounded-lg border px-3 py-1.5 text-xs font-medium"
              style={{ borderColor: "var(--border-strong)" }}
            >
              <FolderSearch className="h-3.5 w-3.5" /> Browse Folder…
            </button>
          </div>
          <div className="grid grid-cols-1 gap-3 sm:grid-cols-2">
            {sources.map((src) => (
              <button
                key={src.path}
                disabled={inspecting}
                onClick={() => inspect(src.path)}
                className="flex items-center justify-between rounded-xl border p-4 text-left transition hover:border-blue-500"
                style={{ backgroundColor: "var(--bg-elevated)", borderColor: "var(--border-subtle)" }}
              >
                <div>
                  <div className="text-sm font-semibold">{src.label}</div>
                  <div className="mt-0.5 font-mono text-xs opacity-65">{src.path}</div>
                </div>
                <ArrowRight className="h-4 w-4 text-blue-500" />
              </button>
            ))}
          </div>
          {sources.length === 0 && (
            <p className="py-6 text-center text-xs opacity-60">
              No standard Laragon / WAMP / XAMPP paths detected automatically. Click <strong>Browse Folder</strong> to choose one.
            </p>
          )}
        </div>
      )}

      {/* Step 2: Select Components */}
      {step === 2 && inventory && (
        <div
          className="space-y-4 rounded-xl border p-5"
          style={{ backgroundColor: "var(--bg-card)", borderColor: "var(--border-subtle)" }}
        >
          <div className="flex items-center justify-between">
            <div>
              <h2 className="text-sm font-semibold uppercase">
                Found {inventory.kind} at <span className="font-mono normal-case">{inventory.source_path}</span>
              </h2>
            </div>
          </div>

          <div className="grid grid-cols-1 gap-3 sm:grid-cols-2">
            <label
              className="flex cursor-pointer items-start gap-3 rounded-lg border p-3.5"
              style={{ backgroundColor: "var(--bg-elevated)", borderColor: "var(--border-subtle)" }}
            >
              <input
                type="checkbox"
                checked={incRuntimes}
                onChange={(e) => setIncRuntimes(e.target.checked)}
                className="mt-0.5 accent-blue-500"
              />
              <div className="text-xs">
                <div className="font-semibold">Runtimes & Services</div>
                <div className="mt-1 opacity-70">
                  PHP ({inventory.php_versions.length}) • DB ({inventory.mysql_versions.length}) • Apache ({inventory.apache_versions.length}) • Nginx ({inventory.nginx_versions.length})
                </div>
                {inventory.extra_runtimes.length > 0 && (
                  <div className="mt-0.5 text-[11px] opacity-60">
                    {inventory.extra_runtimes.join(" • ")}
                  </div>
                )}
              </div>
            </label>

            <label
              className="flex cursor-pointer items-start gap-3 rounded-lg border p-3.5"
              style={{ backgroundColor: "var(--bg-elevated)", borderColor: "var(--border-subtle)" }}
            >
              <input
                type="checkbox"
                checked={incSites}
                onChange={(e) => setIncSites(e.target.checked)}
                className="mt-0.5 accent-blue-500"
              />
              <div className="text-xs">
                <div className="font-semibold">Websites ({inventory.sites.length})</div>
                <div className="mt-1 font-mono text-[11px] opacity-70">
                  Total size: {formatBytes(inventory.sites_bytes)}
                </div>
              </div>
            </label>

            <label
              className="flex cursor-pointer items-start gap-3 rounded-lg border p-3.5"
              style={{ backgroundColor: "var(--bg-elevated)", borderColor: "var(--border-subtle)" }}
            >
              <input
                type="checkbox"
                checked={incDbs}
                onChange={(e) => setIncDbs(e.target.checked)}
                className="mt-0.5 accent-blue-500"
              />
              <div className="text-xs">
                <div className="font-semibold">
                  Database Data ({inventory.databases_found?.length ?? inventory.db_dirs.length} DBs)
                </div>
                <div className="mt-1 font-mono text-[11px] opacity-70">
                  {inventory.db_dirs.join(", ") || "None"} • {formatBytes(inventory.db_bytes)}
                </div>
                {inventory.db_engine_running && (
                  <div className="mt-1 text-[11px] font-medium text-amber-400">
                    ⚠ Stop Laragon's MariaDB/MySQL before copy-migrating to avoid locked InnoDB files.
                  </div>
                )}
              </div>
            </label>

            <label
              className="flex cursor-pointer items-start gap-3 rounded-lg border p-3.5"
              style={{ backgroundColor: "var(--bg-elevated)", borderColor: "var(--border-subtle)" }}
            >
              <input
                type="checkbox"
                checked={incVhosts}
                onChange={(e) => setIncVhosts(e.target.checked)}
                className="mt-0.5 accent-blue-500"
              />
              <div className="text-xs">
                <div className="font-semibold">Virtual Hosts & SSL</div>
                <div className="mt-1 opacity-70">
                  {inventory.vhosts_count} vhost file(s) • SSL dir: {inventory.has_ssl ? "Yes" : "No"}
                </div>
              </div>
            </label>
          </div>

          <div className="flex justify-between pt-2">
            <button
              onClick={() => setStep(1)}
              className="inline-flex items-center gap-1 rounded-lg border px-3 py-1.5 text-xs"
              style={{ borderColor: "var(--border-strong)" }}
            >
              <ArrowLeft className="h-3.5 w-3.5" /> Back
            </button>
            <button
              onClick={() => setStep(3)}
              className="inline-flex items-center gap-1 rounded-lg bg-blue-600 px-4 py-1.5 text-xs font-semibold text-white hover:bg-blue-500"
            >
              Continue <ArrowRight className="h-3.5 w-3.5" />
            </button>
          </div>
        </div>
      )}

      {/* Step 3: Mode */}
      {step === 3 && inventory && (
        <div
          className="space-y-4 rounded-xl border p-5"
          style={{ backgroundColor: "var(--bg-card)", borderColor: "var(--border-subtle)" }}
        >
          <h2 className="text-sm font-semibold">Choose Migration Strategy</h2>
          <div className="grid grid-cols-1 gap-3 sm:grid-cols-2">
            <button
              onClick={() => {
                setMode("link");
                setProfileName(`${inventory.kind.toUpperCase()} (Linked)`);
              }}
              className={`rounded-xl border p-4 text-left transition ${
                mode === "link" ? "border-blue-500 bg-blue-500/10" : ""
              }`}
              style={{ borderColor: mode === "link" ? undefined : "var(--border-subtle)" }}
            >
              <div className="flex items-center gap-2 text-sm font-semibold">
                <Link2 className="h-4 w-4 text-blue-500" />
                Link In-Place (Recommended)
              </div>
              <p className="mt-1.5 text-xs opacity-70">
                Zero-copy! Points NeoLocalServer directly to your existing <span className="font-mono">{inventory.source_path}</span> binaries, sites, and databases without touching original configs.
              </p>
            </button>

            <button
              onClick={() => {
                setMode("copy");
                setProfileName(`${inventory.kind.toUpperCase()} (Migrated)`);
              }}
              className={`rounded-xl border p-4 text-left transition ${
                mode === "copy" ? "border-blue-500 bg-blue-500/10" : ""
              }`}
              style={{ borderColor: mode === "copy" ? undefined : "var(--border-subtle)" }}
            >
              <div className="flex items-center gap-2 text-sm font-semibold">
                <Copy className="h-4 w-4 text-emerald-500" />
                Safe Copy Migration
              </div>
              <p className="mt-1.5 text-xs opacity-70">
                Copies selected runtimes, sites, and databases to a brand new folder. Original installation stays completely untouched.
              </p>
            </button>
          </div>

          <div className="grid grid-cols-1 gap-3 sm:grid-cols-2">
            <div>
              <label className="mb-1 block text-xs font-medium opacity-75">New Profile Name</label>
              <input
                value={profileName}
                onChange={(e) => setProfileName(e.target.value)}
                className="w-full rounded-lg border px-3 py-2 text-xs"
                style={{ backgroundColor: "var(--bg-elevated)", borderColor: "var(--border-subtle)" }}
              />
            </div>
            {mode === "copy" && (
              <div>
                <label className="mb-1 block text-xs font-medium opacity-75">Destination Root</label>
                <div className="flex gap-2">
                  <input
                    value={destRoot}
                    onChange={(e) => setDestRoot(e.target.value)}
                    className="flex-1 rounded-lg border px-3 py-2 font-mono text-xs"
                    style={{ backgroundColor: "var(--bg-elevated)", borderColor: "var(--border-subtle)" }}
                  />
                  <button
                    onClick={browseDest}
                    className="rounded-lg border px-3 py-2 text-xs"
                    style={{ borderColor: "var(--border-strong)" }}
                  >
                    Browse
                  </button>
                </div>
              </div>
            )}
          </div>

          <div className="flex justify-between pt-2">
            <button
              onClick={() => setStep(2)}
              className="inline-flex items-center gap-1 rounded-lg border px-3 py-1.5 text-xs"
              style={{ borderColor: "var(--border-strong)" }}
            >
              <ArrowLeft className="h-3.5 w-3.5" /> Back
            </button>
            <button
              onClick={execute}
              className="inline-flex items-center gap-1.5 rounded-lg bg-emerald-600 px-4 py-1.5 text-xs font-semibold text-white hover:bg-emerald-500"
            >
              <ArrowRightLeft className="h-3.5 w-3.5" />
              {mode === "link" ? "Link Now" : "Start Migration"}
            </button>
          </div>
        </div>
      )}

      {/* Step 4: Progress / Summary */}
      {step === 4 && (
        <div
          className="space-y-4 rounded-xl border p-6 text-center"
          style={{ backgroundColor: "var(--bg-card)", borderColor: "var(--border-subtle)" }}
        >
          {running && (
            <>
              <div className="text-sm font-semibold">{progress?.message ?? "Migrating…"}</div>
              <div className="mx-auto h-2 max-w-md overflow-hidden rounded-full bg-zinc-700/40">
                <div
                  className="h-full bg-blue-500 transition-all"
                  style={{ width: `${progress?.percent ?? 10}%` }}
                />
              </div>
              <div className="font-mono text-xs opacity-60">{progress?.percent ?? 0}%</div>
            </>
          )}

          {!running && summary && (
            <div className="space-y-3">
              <CheckCircle2 className="mx-auto h-10 w-10 text-emerald-500" />
              <h2 className="text-base font-semibold">
                {summary.mode === "link" ? "Workspace Linked!" : "Migration Complete!"}
              </h2>
              <p className="text-xs opacity-75">
                Active profile switched to <strong>{summary.profile.name}</strong> (
                <span className="font-mono">{summary.profile.root_dir}</span>).
              </p>
              {summary.mode === "copy" && (
                <div className="font-mono text-xs opacity-70">
                  Copied {summary.items_copied} files ({formatBytes(summary.bytes_copied)}) • Skipped {summary.skipped} lock/temp files
                </div>
              )}
              {summary.warning && (
                <div className="mx-auto max-w-lg rounded-lg border border-amber-500/35 bg-amber-500/10 p-3 text-xs text-amber-400">
                  {summary.warning}
                </div>
              )}
              <button
                onClick={() => setStep(1)}
                className="rounded-lg border px-4 py-1.5 text-xs font-medium"
                style={{ borderColor: "var(--border-strong)" }}
              >
                Run Another Migration
              </button>
            </div>
          )}
        </div>
      )}
    </div>
  );
}
