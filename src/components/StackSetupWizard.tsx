import { useEffect, useState } from "react";
import {
  X,
  Download,
  HardDriveDownload,
  CheckCircle2,
  AlertCircle,
  Loader2,
  Sparkles,
  Play,
} from "lucide-react";
import { listen } from "@tauri-apps/api/event";
import { api } from "../api";
import type { CatalogItem, InstallProgress, MigrationSource } from "../types";

interface StackSetupWizardProps {
  laragonDetected: MigrationSource | null;
  onFinished: (startNow: boolean) => void;
  onClose: () => void;
  onToast: (kind: "success" | "error" | "info", msg: string) => void;
}

type ItemState = "idle" | "queued" | "running" | "done" | "error";

const LARAGON_CATS = [
  { id: "php", label: "PHP (2 latest versions)", note: "Auto-enables extensions & php.ini" },
  { id: "mysql", label: "MariaDB (Latest)", note: "Default database engine + my.ini" },
  { id: "apache", label: "Apache 2.4 + mod_fcgid", note: "HTTPS + auto virtual hosts" },
  { id: "nginx", label: "Nginx", note: "Lightweight FastCGI web server" },
  { id: "mailpit", label: "Mailpit", note: "Local SMTP catcher (:1025 / :8025)" },
  { id: "memcached", label: "Memcached", note: "Memory cache (:11211)" },
  { id: "phpmyadmin", label: "phpMyAdmin", note: "Web DB UI at /phpmyadmin" },
];

export function StackSetupWizard({
  laragonDetected,
  onFinished,
  onClose,
  onToast,
}: StackSetupWizardProps) {
  const [mode, setMode] = useState<"online" | "laragon">(
    laragonDetected ? "laragon" : "online"
  );
  const [catalog, setCatalog] = useState<CatalogItem[]>([]);
  const [selectedIds, setSelectedIds] = useState<string[]>([]);
  const [laragonCats, setLaragonCats] = useState<string[]>(
    LARAGON_CATS.map((c) => c.id)
  );
  const [running, setRunning] = useState(false);
  const [completed, setCompleted] = useState(false);
  const [itemStates, setItemStates] = useState<Record<string, ItemState>>({});
  const [itemMsgs, setItemMsgs] = useState<Record<string, string>>({});
  const [activeProgress, setActiveProgress] = useState<InstallProgress | null>(null);

  useEffect(() => {
    api
      .getRuntimeCatalog()
      .then((list) => {
        setCatalog(list);
        setSelectedIds(list.filter((i) => i.recommended).map((i) => i.id));
      })
      .catch(() => {});

    const unlisten = listen<InstallProgress>("runtime-progress", (e) => {
      const p = e.payload;
      setActiveProgress(p);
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
      unlisten.then((f) => f());
    };
  }, []);

  const toggleId = (id: string) => {
    setSelectedIds((prev) =>
      prev.includes(id) ? prev.filter((x) => x !== id) : [...prev, id]
    );
  };

  const toggleLaragonCat = (id: string) => {
    setLaragonCats((prev) =>
      prev.includes(id) ? prev.filter((x) => x !== id) : [...prev, id]
    );
  };

  const runOnlineInstall = async () => {
    const queue = catalog.filter((i) => selectedIds.includes(i.id));
    if (queue.length === 0) return;
    setRunning(true);
    setCompleted(false);
    const initial: Record<string, ItemState> = {};
    queue.forEach((i) => (initial[i.id] = "queued"));
    setItemStates(initial);

    let okCount = 0;
    let errCount = 0;
    for (const item of queue) {
      setItemStates((prev) => ({ ...prev, [item.id]: "running" }));
      try {
        await api.downloadRuntime(item.category, item.url, item.folder_name, item.id);
        setItemStates((prev) => ({ ...prev, [item.id]: "done" }));
        setItemMsgs((prev) => ({ ...prev, [item.id]: "Installed & configured ✓" }));
        okCount++;
      } catch (e) {
        setItemStates((prev) => ({ ...prev, [item.id]: "error" }));
        setItemMsgs((prev) => ({ ...prev, [item.id]: String(e) }));
        errCount++;
      }
    }

    await api.markSetupWizardDone().catch(() => {});
    setRunning(false);
    setCompleted(true);
    if (errCount === 0) {
      onToast("success", `Installed & configured ${okCount} component(s) ready to use!`);
    } else {
      onToast("error", `Installed ${okCount}, failed ${errCount}. You can retry failed items or import offline.`);
    }
  };

  const runLaragonImport = async () => {
    if (!laragonDetected || laragonCats.length === 0) return;
    setRunning(true);
    setCompleted(false);
    try {
      const imported = await api.importStackFromLaragon(laragonDetected.path, laragonCats);
      setCompleted(true);
      onToast("success", `Imported & configured ${imported.length} module(s) from Laragon!`);
    } catch (e) {
      onToast("error", String(e));
    } finally {
      setRunning(false);
    }
  };

  const skipWizard = async () => {
    await api.markSetupWizardDone().catch(() => {});
    onClose();
  };

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-black/70 p-4 backdrop-blur-xs"
      onClick={() => !running && skipWizard()}
    >
      <div
        onClick={(e) => e.stopPropagation()}
        className="flex max-h-[88vh] w-full max-w-2xl flex-col overflow-hidden rounded-2xl border shadow-2xl"
        style={{ backgroundColor: "var(--bg-card)", borderColor: "var(--border-strong)" }}
      >
        <div
          className="flex items-center justify-between border-b px-5 py-4"
          style={{ borderColor: "var(--border-subtle)" }}
        >
          <div className="flex items-center gap-2.5">
            <Sparkles className="h-5 w-5" style={{ color: "var(--accent)" }} />
            <div>
              <h3 className="text-sm font-semibold">Stack Setup Wizard</h3>
              <p className="text-[11px] opacity-65">
                Install and auto-configure ready-to-use runtimes in <span className="font-mono">C:\NeoLocalServer</span>.
              </p>
            </div>
          </div>
          <button
            disabled={running}
            onClick={skipWizard}
            className="rounded-md p-1 opacity-60 hover:opacity-100 disabled:opacity-30"
          >
            <X className="h-4 w-4" />
          </button>
        </div>

        {/* Mode selector */}
        {laragonDetected && (
          <div className="flex gap-1.5 border-b px-5 py-2.5" style={{ borderColor: "var(--border-subtle)" }}>
            <button
              disabled={running}
              onClick={() => setMode("laragon")}
              className={`flex-1 rounded-lg px-3 py-2 text-xs font-semibold transition ${
                mode === "laragon" ? "btn-accent" : "opacity-75 hover:opacity-100"
              }`}
              style={{
                backgroundColor: mode === "laragon" ? undefined : "var(--bg-elevated)",
              }}
            >
              <HardDriveDownload className="mr-1.5 inline h-3.5 w-3.5" />
              Instant Offline Import ({laragonDetected.path})
            </button>
            <button
              disabled={running}
              onClick={() => setMode("online")}
              className={`flex-1 rounded-lg px-3 py-2 text-xs font-semibold transition ${
                mode === "online" ? "btn-accent" : "opacity-75 hover:opacity-100"
              }`}
              style={{
                backgroundColor: mode === "online" ? undefined : "var(--bg-elevated)",
              }}
            >
              <Download className="mr-1.5 inline h-3.5 w-3.5" />
              Download Latest Online
            </button>
          </div>
        )}

        {/* Active Progress Banner */}
        {activeProgress && (running || completed) && (
          <div
            className="border-b px-5 py-3 text-xs"
            style={{ backgroundColor: "var(--bg-elevated)", borderColor: "var(--border-subtle)" }}
          >
            <div className="mb-1.5 flex items-center justify-between gap-2">
              <span className="truncate font-medium">{activeProgress.message}</span>
              <span className="font-mono font-semibold tabular-nums">{activeProgress.percent}%</span>
            </div>
            <div className="h-1.5 overflow-hidden rounded-full bg-zinc-700/40">
              <div
                className="h-full transition-all duration-300"
                style={{ width: `${activeProgress.percent}%`, backgroundColor: "var(--accent)" }}
              />
            </div>
          </div>
        )}

        {/* Checklist */}
        <div className="flex-1 overflow-y-auto p-5">
          {mode === "laragon" && laragonDetected ? (
            <div className="space-y-2">
              <p className="mb-3 text-xs opacity-75">
                Copies binaries cleanly (read-only) from <span className="font-mono">{laragonDetected.path}\bin</span> into your workspace and auto-generates ready-to-use configs without touching Laragon.
              </p>
              {LARAGON_CATS.map((c) => {
                const checked = laragonCats.includes(c.id);
                return (
                  <label
                    key={c.id}
                    className="flex cursor-pointer items-center justify-between gap-3 rounded-xl border px-3.5 py-2.5 text-xs transition"
                    style={{
                      backgroundColor: checked ? "var(--accent-soft)" : "var(--bg-elevated)",
                      borderColor: checked ? "var(--accent)" : "var(--border-subtle)",
                    }}
                  >
                    <div className="flex items-center gap-3">
                      <input
                        type="checkbox"
                        disabled={running}
                        checked={checked}
                        onChange={() => toggleLaragonCat(c.id)}
                        className="h-4 w-4 accent-blue-500"
                      />
                      <div>
                        <div className="font-semibold">{c.label}</div>
                        <div className="text-[11px] opacity-65">{c.note}</div>
                      </div>
                    </div>
                  </label>
                );
              })}
            </div>
          ) : (
            <div className="space-y-2">
              <div className="mb-2 flex items-center justify-between text-[11px]">
                <span className="opacity-70">
                  Selected: <strong>{selectedIds.length}</strong> of {catalog.length} component(s)
                </span>
                <div className="flex gap-2">
                  <button
                    disabled={running}
                    onClick={() => setSelectedIds(catalog.filter((i) => i.recommended).map((i) => i.id))}
                    className="hover:underline"
                    style={{ color: "var(--accent)" }}
                  >
                    Recommended
                  </button>
                  <button
                    disabled={running}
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
                  <label
                    key={item.id}
                    className="flex cursor-pointer items-center justify-between gap-3 rounded-xl border px-3.5 py-2.5 text-xs transition"
                    style={{
                      backgroundColor: checked ? "var(--accent-soft)" : "var(--bg-elevated)",
                      borderColor:
                        st === "error"
                          ? "rgba(239,68,68,0.5)"
                          : st === "done"
                          ? "rgba(16,185,129,0.5)"
                          : checked
                          ? "var(--accent)"
                          : "var(--border-subtle)",
                    }}
                  >
                    <div className="flex min-w-0 items-center gap-3">
                      <input
                        type="checkbox"
                        disabled={running}
                        checked={checked}
                        onChange={() => toggleId(item.id)}
                        className="h-4 w-4 shrink-0 accent-blue-500"
                      />
                      <div className="min-w-0">
                        <div className="flex flex-wrap items-center gap-1.5 font-semibold">
                          <span>{item.label}</span>
                          {item.recommended && (
                            <span
                              className="rounded px-1.5 py-0.5 text-[10px]"
                              style={{ backgroundColor: "var(--accent-soft)", color: "var(--accent)" }}
                            >
                              Recommended
                            </span>
                          )}
                          {item.size_hint && (
                            <span className="font-mono text-[10px] opacity-55">{item.size_hint}</span>
                          )}
                        </div>
                        <div className="truncate text-[11px] opacity-65">
                          {itemMsgs[item.id] || item.note}
                        </div>
                      </div>
                    </div>

                    <div className="shrink-0">
                      {st === "running" && <Loader2 className="h-4 w-4 animate-spin" style={{ color: "var(--accent)" }} />}
                      {st === "done" && <CheckCircle2 className="h-4 w-4 text-emerald-500" />}
                      {st === "error" && <AlertCircle className="h-4 w-4 text-rose-500" />}
                      {st === "queued" && <span className="font-mono text-[10px] opacity-60">Queued</span>}
                    </div>
                  </label>
                );
              })}
            </div>
          )}
        </div>

        {/* Footer */}
        <div
          className="flex flex-wrap items-center justify-between gap-2 border-t px-5 py-3.5 text-xs"
          style={{ borderColor: "var(--border-subtle)" }}
        >
          <button
            disabled={running}
            onClick={skipWizard}
            className="rounded-lg border px-3 py-1.5 opacity-80 hover:opacity-100 disabled:opacity-40"
            style={{ borderColor: "var(--border-strong)" }}
          >
            {completed ? "Close" : "Skip for Now"}
          </button>

          {completed ? (
            <button
              onClick={() => onFinished(true)}
              className="btn-accent inline-flex items-center gap-1.5 rounded-lg px-4 py-1.5 font-semibold"
            >
              <Play className="h-3.5 w-3.5 fill-current" /> Finish & Start All
            </button>
          ) : mode === "laragon" && laragonDetected ? (
            <button
              disabled={running || laragonCats.length === 0}
              onClick={runLaragonImport}
              className="btn-accent inline-flex items-center gap-1.5 rounded-lg px-4 py-1.5 font-semibold disabled:opacity-50"
            >
              {running ? (
                <Loader2 className="h-3.5 w-3.5 animate-spin" />
              ) : (
                <HardDriveDownload className="h-3.5 w-3.5" />
              )}
              {running ? "Importing & Configuring…" : `Import Selected (${laragonCats.length})`}
            </button>
          ) : (
            <button
              disabled={running || selectedIds.length === 0}
              onClick={runOnlineInstall}
              className="btn-accent inline-flex items-center gap-1.5 rounded-lg px-4 py-1.5 font-semibold disabled:opacity-50"
            >
              {running ? (
                <Loader2 className="h-3.5 w-3.5 animate-spin" />
              ) : (
                <Download className="h-3.5 w-3.5" />
              )}
              {running ? "Installing & Configuring…" : `Install Selected (${selectedIds.length})`}
            </button>
          )}
        </div>
      </div>
    </div>
  );
}
