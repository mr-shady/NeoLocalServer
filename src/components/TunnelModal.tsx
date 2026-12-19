import { useEffect, useState } from "react";
import {
  X,
  Download,
  Copy,
  Check,
  ExternalLink,
  Radio,
  Square,
  Loader2,
  ShieldCheck,
} from "lucide-react";
import QRCode from "qrcode";
import { listen } from "@tauri-apps/api/event";
import { openUrl } from "@tauri-apps/plugin-opener";
import { api } from "../api";
import { BrandIcon } from "./BrandIcons";
import type { ActiveTunnelInfo, SiteInfo, TunnelProgress, TunnelStatus } from "../types";

interface TunnelModalProps {
  site: SiteInfo;
  onClose: () => void;
  onChanged: () => void;
  onToast: (kind: "success" | "error" | "info", msg: string) => void;
}

export function TunnelModal({ site, onClose, onChanged, onToast }: TunnelModalProps) {
  const [status, setStatus] = useState<TunnelStatus | null>(null);
  const [installing, setInstalling] = useState(false);
  const [starting, setStarting] = useState(false);
  const [stopping, setStopping] = useState(false);
  const [progress, setProgress] = useState<TunnelProgress | null>(null);
  const [copied, setCopied] = useState(false);
  const [qrDataUrl, setQrDataUrl] = useState<string>("");

  const active: ActiveTunnelInfo | null =
    status?.active_tunnels.find((t) => t.site_name === site.name) ?? null;

  const load = async () => {
    try {
      const s = await api.getTunnelStatus();
      setStatus(s);
    } catch (e) {
      onToast("error", String(e));
    }
  };

  useEffect(() => {
    load();
    const unlisten = listen<TunnelProgress>("tunnel-progress", (e) => {
      setProgress(e.payload);
    });
    return () => {
      unlisten.then((f) => f());
    };
  }, [site.name]);

  useEffect(() => {
    if (active?.public_url) {
      QRCode.toDataURL(active.public_url, {
        width: 172,
        margin: 1,
        color: { dark: "#0f172a", light: "#ffffff" },
      })
        .then(setQrDataUrl)
        .catch(() => setQrDataUrl(""));
    } else {
      setQrDataUrl("");
    }
  }, [active?.public_url]);

  const handleInstall = async () => {
    setInstalling(true);
    try {
      await api.installCloudflared();
      onToast("success", "Cloudflare Tunnel installed cleanly.");
      await load();
    } catch (e) {
      onToast("error", String(e));
    } finally {
      setInstalling(false);
    }
  };

  const handleStart = async () => {
    setStarting(true);
    try {
      const info = await api.startTunnel(site.name, site.domain);
      onToast("success", `Public tunnel live: ${info.public_url}`);
      await load();
      onChanged();
    } catch (e) {
      onToast("error", String(e));
    } finally {
      setStarting(false);
    }
  };

  const handleStop = async () => {
    setStopping(true);
    try {
      const msg = await api.stopTunnel(site.name);
      onToast("info", msg);
      await load();
      onChanged();
    } catch (e) {
      onToast("error", String(e));
    } finally {
      setStopping(false);
    }
  };

  const copyPublicUrl = () => {
    if (!active) return;
    navigator.clipboard.writeText(active.public_url).catch(() => {});
    setCopied(true);
    setTimeout(() => setCopied(false), 1800);
  };

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-black/65 p-4 backdrop-blur-xs"
      onClick={() => !installing && !starting && onClose()}
    >
      <div
        onClick={(e) => e.stopPropagation()}
        className="w-full max-w-lg overflow-hidden rounded-2xl border shadow-2xl"
        style={{ backgroundColor: "var(--bg-card)", borderColor: "var(--border-strong)" }}
      >
        <div
          className="flex items-center justify-between border-b px-5 py-4"
          style={{ borderColor: "var(--border-subtle)" }}
        >
          <div className="flex items-center gap-3">
            <BrandIcon id="tunnel" className="h-8 w-8" />
            <div>
              <h3 className="text-sm font-semibold">Share Site Online (Public Tunnel)</h3>
              <p className="font-mono text-[11px] opacity-65">
                {site.name} • {site.domain}
              </p>
            </div>
          </div>
          <button
            disabled={installing || starting}
            onClick={onClose}
            className="rounded-lg p-1.5 opacity-60 transition hover:bg-white/10 hover:opacity-100 disabled:opacity-30"
          >
            <X className="h-4 w-4" />
          </button>
        </div>

        <div className="space-y-4 p-5 text-xs">
          {!status?.cloudflared_installed ? (
            <div
              className="space-y-3 rounded-xl border p-4"
              style={{ backgroundColor: "var(--bg-elevated)", borderColor: "var(--border-subtle)" }}
            >
              <div className="text-sm font-semibold">Install Cloudflare Quick Tunnel</div>
              <p className="opacity-75 leading-relaxed">
                Uses official <span className="font-mono">cloudflared.exe</span> to expose{" "}
                <span className="font-mono">{site.domain}</span> over a temporary HTTPS URL (
                <span className="font-mono">https://*.trycloudflare.com</span>). Completely free —
                no account or API token required.
              </p>

              {progress && installing && (
                <div className="space-y-1.5 pt-1">
                  <div className="flex justify-between font-mono text-[11px]">
                    <span className="truncate">{progress.message}</span>
                    <span>{progress.percent}%</span>
                  </div>
                  <div className="h-1.5 overflow-hidden rounded-full bg-zinc-700/40">
                    <div
                      className="h-full transition-all duration-300"
                      style={{ width: `${progress.percent}%`, backgroundColor: "var(--accent)" }}
                    />
                  </div>
                </div>
              )}

              <button
                onClick={handleInstall}
                disabled={installing}
                className="btn-accent inline-flex items-center gap-2 rounded-lg px-4 py-2 text-xs font-semibold disabled:opacity-50"
              >
                {installing ? (
                  <Loader2 className="h-3.5 w-3.5 animate-spin" />
                ) : (
                  <Download className="h-3.5 w-3.5" />
                )}
                {installing ? "Downloading cloudflared…" : "Install Cloudflare Tunnel (1-Click)"}
              </button>
            </div>
          ) : active ? (
            <div className="space-y-4">
              <div className="rounded-xl border border-emerald-500/40 bg-emerald-500/10 p-4">
                <div className="mb-2 flex items-center justify-between">
                  <span className="inline-flex items-center gap-1.5 font-semibold text-emerald-400">
                    <span className="h-2 w-2 animate-pulse rounded-full bg-emerald-400" />
                    Public Tunnel Active
                  </span>
                  <span className="font-mono text-[10px] opacity-70">
                    PID {active.pid} • Started {active.started_at}
                  </span>
                </div>

                <div
                  className="flex items-center gap-2 rounded-lg border p-2"
                  style={{
                    backgroundColor: "var(--bg-card)",
                    borderColor: "var(--border-subtle)",
                  }}
                >
                  <span className="min-w-0 flex-1 truncate font-mono text-xs font-semibold text-[var(--accent)]">
                    {active.public_url}
                  </span>
                  <button
                    onClick={copyPublicUrl}
                    className="btn-surface inline-flex items-center gap-1 rounded-md px-2.5 py-1 text-[11px] font-medium"
                  >
                    {copied ? (
                      <Check className="h-3.5 w-3.5 text-emerald-500" />
                    ) : (
                      <Copy className="h-3.5 w-3.5" />
                    )}
                    {copied ? "Copied" : "Copy"}
                  </button>
                  <button
                    onClick={() => openUrl(active.public_url)}
                    className="btn-accent inline-flex items-center gap-1 rounded-md px-2.5 py-1 text-[11px] font-semibold"
                  >
                    Open <ExternalLink className="h-3 w-3" />
                  </button>
                </div>
              </div>

              {qrDataUrl && (
                <div
                  className="flex items-center gap-4 rounded-xl border p-4"
                  style={{
                    backgroundColor: "var(--bg-elevated)",
                    borderColor: "var(--border-subtle)",
                  }}
                >
                  <img
                    src={qrDataUrl}
                    alt="Tunnel QR Code"
                    className="h-28 w-28 rounded-lg bg-white p-1.5"
                  />
                  <div className="space-y-1.5">
                    <div className="text-xs font-semibold">Scan from any phone or client</div>
                    <p className="text-[11px] opacity-70 leading-relaxed">
                      Works over 4G/5G or any external network with automatic HTTPS termination.
                      Stops automatically when you click Stop or quit NeoLocalServer.
                    </p>
                  </div>
                </div>
              )}

              <div className="flex justify-end gap-2">
                <button
                  onClick={handleStop}
                  disabled={stopping}
                  className="inline-flex items-center gap-1.5 rounded-lg bg-rose-600 px-4 py-2 text-xs font-semibold text-white transition hover:bg-rose-500 disabled:opacity-50"
                >
                  <Square className="h-3.5 w-3.5 fill-current" />
                  {stopping ? "Stopping…" : "Stop Tunnel"}
                </button>
              </div>
            </div>
          ) : (
            <div className="space-y-4">
              <div
                className="flex items-start gap-3 rounded-xl border p-4"
                style={{
                  backgroundColor: "var(--bg-elevated)",
                  borderColor: "var(--border-subtle)",
                }}
              >
                <ShieldCheck className="mt-0.5 h-5 w-5 shrink-0 text-emerald-500" />
                <div className="space-y-1">
                  <div className="font-semibold">Ready to share {site.domain}</div>
                  <p className="text-[11px] opacity-75 leading-relaxed">
                    Starts a temporary encrypted HTTPS tunnel forwarding incoming traffic with{" "}
                    <span className="font-mono">Host: {site.domain}</span> directly to your local
                    web server. Make sure Apache or Nginx is running first.
                  </p>
                </div>
              </div>

              <div className="flex justify-end gap-2">
                <button
                  onClick={onClose}
                  className="btn-surface rounded-lg px-3.5 py-2 text-xs font-medium"
                >
                  Cancel
                </button>
                <button
                  onClick={handleStart}
                  disabled={starting}
                  className="btn-accent inline-flex items-center gap-1.5 rounded-lg px-4 py-2 text-xs font-semibold disabled:opacity-50"
                >
                  {starting ? (
                    <Loader2 className="h-3.5 w-3.5 animate-spin" />
                  ) : (
                    <Radio className="h-3.5 w-3.5" />
                  )}
                  {starting ? "Creating Public URL…" : "Start Public Tunnel"}
                </button>
              </div>
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
