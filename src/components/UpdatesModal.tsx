import { useEffect, useState } from "react";
import { X, RefreshCw, Download, CheckCircle2, ExternalLink, Sparkles, History } from "lucide-react";
import { listen } from "@tauri-apps/api/event";
import { openUrl } from "@tauri-apps/plugin-opener";
import { api, formatBytes } from "../api";
import type { ReleaseEntry, UpdateCheckResult, UpdateProgress } from "../types";

interface UpdatesModalProps {
  currentVersion: string;
  initialResult?: UpdateCheckResult | null;
  justUpdated?: boolean;
  onClose: () => void;
  onToast: (kind: "success" | "error" | "info", msg: string) => void;
}

export function UpdatesModal({
  currentVersion,
  initialResult,
  justUpdated = false,
  onClose,
  onToast,
}: UpdatesModalProps) {
  const [tab, setTab] = useState<"status" | "history">(justUpdated ? "history" : "status");
  const [result, setResult] = useState<UpdateCheckResult | null>(initialResult ?? null);
  const [changelog, setChangelog] = useState<ReleaseEntry[]>(initialResult?.releases ?? []);
  const [checking, setChecking] = useState(false);
  const [downloading, setDownloading] = useState(false);
  const [progress, setProgress] = useState<UpdateProgress | null>(null);

  const checkNow = async () => {
    setChecking(true);
    try {
      const res = await api.checkForUpdates();
      setResult(res);
      setChangelog(res.releases);
    } catch (e) {
      onToast("error", String(e));
    } finally {
      setChecking(false);
    }
  };

  useEffect(() => {
    if (changelog.length === 0) {
      api.getChangelog().then(setChangelog).catch(() => {});
    }
    if (!initialResult && !justUpdated) {
      checkNow();
    }
    const unlisten = listen<UpdateProgress>("update-progress", (e) => {
      setProgress(e.payload);
    });
    return () => {
      unlisten.then((f) => f());
    };
  }, []);

  const handleInstall = async () => {
    if (!result?.download_url) return;
    setDownloading(true);
    try {
      await api.downloadAndInstallUpdate(result.download_url);
      onToast("success", "Update installer launched — restarting…");
    } catch (e) {
      onToast("error", String(e));
      setDownloading(false);
    }
  };

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-black/65 p-4 backdrop-blur-xs"
      onClick={() => !downloading && onClose()}
    >
      <div
        onClick={(e) => e.stopPropagation()}
        className="flex max-h-[84vh] w-full max-w-2xl flex-col overflow-hidden rounded-2xl border shadow-2xl"
        style={{ backgroundColor: "var(--bg-card)", borderColor: "var(--border-strong)" }}
      >
        <div
          className="flex items-center justify-between border-b px-5 py-4"
          style={{ borderColor: "var(--border-subtle)" }}
        >
          <div className="flex items-center gap-2.5">
            {justUpdated ? (
              <Sparkles className="h-4 w-4" style={{ color: "var(--accent)" }} />
            ) : (
              <History className="h-4 w-4" style={{ color: "var(--accent)" }} />
            )}
            <div>
              <h3 className="text-sm font-semibold">
                {justUpdated
                  ? `Welcome to NeoLocalServer v${currentVersion}`
                  : "Software Updates & Release Notes"}
              </h3>
              <p className="font-mono text-[11px] opacity-60">
                Installed: v{currentVersion} • GitHub Releases
              </p>
            </div>
          </div>
          <button
            disabled={downloading}
            onClick={onClose}
            className="rounded-md p-1 opacity-65 hover:opacity-100"
          >
            <X className="h-4 w-4" />
          </button>
        </div>

        <div className="flex gap-1 border-b px-5 pt-2.5" style={{ borderColor: "var(--border-subtle)" }}>
          <button
            onClick={() => setTab("status")}
            className={`rounded-t-md px-3 py-1.5 text-xs font-medium transition ${
              tab === "status" ? "border-b-2 font-semibold" : "opacity-65 hover:opacity-100"
            }`}
            style={{ borderColor: tab === "status" ? "var(--accent)" : "transparent" }}
          >
            Update Status
          </button>
          <button
            onClick={() => setTab("history")}
            className={`rounded-t-md px-3 py-1.5 text-xs font-medium transition ${
              tab === "history" ? "border-b-2 font-semibold" : "opacity-65 hover:opacity-100"
            }`}
            style={{ borderColor: tab === "history" ? "var(--accent)" : "transparent" }}
          >
            Version History ({changelog.length})
          </button>
        </div>

        <div className="flex-1 overflow-y-auto p-5 text-xs">
          {tab === "status" ? (
            <div className="space-y-4">
              {progress && (
                <div className="rounded-xl border p-3.5" style={{ borderColor: "var(--border-subtle)", backgroundColor: "var(--bg-elevated)" }}>
                  <div className="mb-1.5 flex justify-between font-medium">
                    <span>{progress.message}</span>
                    <span className="font-mono">{progress.percent}%</span>
                  </div>
                  <div className="h-1.5 overflow-hidden rounded-full bg-zinc-700/40">
                    <div
                      className="h-full transition-all"
                      style={{ width: `${progress.percent}%`, backgroundColor: "var(--accent)" }}
                    />
                  </div>
                </div>
              )}

              <div
                className="flex flex-wrap items-center justify-between gap-3 rounded-xl border p-4"
                style={{ backgroundColor: "var(--bg-elevated)", borderColor: "var(--border-subtle)" }}
              >
                <div className="flex items-center gap-3">
                  {result?.has_update ? (
                    <Download className="h-6 w-6" style={{ color: "var(--accent)" }} />
                  ) : (
                    <CheckCircle2 className="h-6 w-6 text-emerald-500" />
                  )}
                  <div>
                    <div className="text-sm font-semibold">
                      {checking
                        ? "Checking GitHub Releases…"
                        : result?.has_update
                        ? `New version available: v${result.latest_version}`
                        : `You are up to date (v${currentVersion})`}
                    </div>
                    <div className="mt-0.5 text-[11px] opacity-65">
                      {result?.error
                        ? result.error
                        : "Checks mr-shady/NeoLocalServer Releases on GitHub."}
                    </div>
                  </div>
                </div>

                <div className="flex items-center gap-2">
                  <button
                    disabled={checking || downloading}
                    onClick={checkNow}
                    className="inline-flex items-center gap-1.5 rounded-lg border px-3 py-1.5 text-xs font-medium disabled:opacity-50"
                    style={{ borderColor: "var(--border-strong)" }}
                  >
                    <RefreshCw className={`h-3.5 w-3.5 ${checking ? "animate-spin" : ""}`} />
                    Check Now
                  </button>
                  {result?.has_update && result.download_url && (
                    <button
                      disabled={downloading}
                      onClick={handleInstall}
                      className="btn-accent inline-flex items-center gap-1.5 rounded-lg px-3.5 py-1.5 text-xs font-semibold disabled:opacity-50"
                    >
                      <Download className="h-3.5 w-3.5" />
                      Download & Install
                    </button>
                  )}
                </div>
              </div>

              {result?.release_notes && (
                <div>
                  <div className="mb-1.5 font-semibold opacity-80">
                    Release Notes (v{result.latest_version})
                  </div>
                  <pre
                    className="whitespace-pre-wrap rounded-xl border p-4 font-mono text-[11px] leading-relaxed opacity-90"
                    style={{ backgroundColor: "var(--bg-elevated)", borderColor: "var(--border-subtle)" }}
                  >
                    {result.release_notes}
                  </pre>
                </div>
              )}
            </div>
          ) : (
            <div className="space-y-3">
              {changelog.map((rel) => (
                <div
                  key={rel.version}
                  className="rounded-xl border p-4"
                  style={{ backgroundColor: "var(--bg-elevated)", borderColor: "var(--border-subtle)" }}
                >
                  <div className="mb-2 flex flex-wrap items-center justify-between gap-2">
                    <div className="flex items-center gap-2">
                      <span className="font-mono text-sm font-bold">v{rel.version}</span>
                      {rel.version === currentVersion && (
                        <span
                          className="rounded px-1.5 py-0.5 text-[10px] font-semibold"
                          style={{ backgroundColor: "var(--accent-soft)", color: "var(--accent)" }}
                        >
                          Current
                        </span>
                      )}
                      {rel.published_at && (
                        <span className="font-mono text-[10px] opacity-55">{rel.published_at}</span>
                      )}
                      {rel.asset_size && (
                        <span className="font-mono text-[10px] opacity-55">
                          ({formatBytes(rel.asset_size)})
                        </span>
                      )}
                    </div>
                    <button
                      onClick={() => openUrl(rel.html_url)}
                      className="inline-flex items-center gap-1 text-[11px] opacity-70 hover:opacity-100"
                    >
                      GitHub <ExternalLink className="h-3 w-3" />
                    </button>
                  </div>
                  <div className="space-y-1 text-[11.5px] leading-relaxed opacity-85">
                    {rel.notes.split("\n").map((line, i) => (
                      <div key={i}>{line}</div>
                    ))}
                  </div>
                </div>
              ))}
            </div>
          )}
        </div>

        <div
          className="flex justify-end border-t px-5 py-3"
          style={{ borderColor: "var(--border-subtle)" }}
        >
          <button
            disabled={downloading}
            onClick={onClose}
            className="btn-accent rounded-lg px-4 py-1.5 text-xs font-semibold"
          >
            {justUpdated ? "Got it, Let's Go" : "Close"}
          </button>
        </div>
      </div>
    </div>
  );
}
