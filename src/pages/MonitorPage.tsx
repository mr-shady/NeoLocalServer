import { useEffect, useState } from "react";
import { RefreshCw, AlertTriangle, Skull, Activity } from "lucide-react";
import { api, formatUptime } from "../api";
import { SparklineChart } from "../components/SparklineChart";
import { BrandIcon } from "../components/BrandIcons";
import type { ActivePort, ServiceStatus, SystemMetrics } from "../types";

interface MonitorPageProps {
  metrics: SystemMetrics | null;
  cpuHistory: number[];
  ramHistory: number[];
  services: ServiceStatus[];
  onToast: (kind: "success" | "error" | "info", msg: string) => void;
}

export function MonitorPage({
  metrics,
  cpuHistory,
  ramHistory,
  services,
  onToast,
}: MonitorPageProps) {
  const [ports, setPorts] = useState<ActivePort[]>([]);
  const [onlyConflicts, setOnlyConflicts] = useState(false);
  const [loadingPorts, setLoadingPorts] = useState(false);

  const loadPorts = async () => {
    setLoadingPorts(true);
    try {
      setPorts(await api.getActivePorts());
    } catch (e) {
      onToast("error", String(e));
    } finally {
      setLoadingPorts(false);
    }
  };

  useEffect(() => {
    loadPorts();
  }, []);

  const handleKill = async (p: ActivePort) => {
    try {
      const msg = await api.killProcess(p.pid);
      onToast("success", msg);
      loadPorts();
    } catch (e) {
      onToast("error", String(e));
    }
  };

  const shownPorts = onlyConflicts
    ? ports.filter((p) => p.conflict_service)
    : ports;
  const activeServices = services.filter((s) => s.running).length;
  const diskPct =
    metrics && metrics.disk_total_gb > 0
      ? (metrics.disk_used_gb / metrics.disk_total_gb) * 100
      : 0;

  return (
    <div className="space-y-5">
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-lg font-semibold tracking-tight">Server Monitor</h1>
          <p className="text-xs opacity-65">
            Real-time resource telemetry updating every 1.5s • App RSS:{" "}
            <span className="font-mono font-semibold text-emerald-500">
              {metrics ? `${metrics.app_memory_mb.toFixed(1)} MB` : "—"}
            </span>
          </p>
        </div>
        <span className="inline-flex items-center gap-1.5 rounded-full bg-emerald-500/15 px-2.5 py-1 text-[11px] font-medium text-emerald-500">
          <Activity className="h-3 w-3" /> Live
        </span>
      </div>

      {/* 4 KPI Cards with Sparklines */}
      <div className="grid grid-cols-1 gap-3 sm:grid-cols-2 xl:grid-cols-4">
        <div
          className="rounded-xl border p-4"
          style={{ backgroundColor: "var(--bg-card)", borderColor: "var(--border-subtle)" }}
        >
          <div className="text-xs opacity-65">CPU Usage</div>
          <div className="mt-1 font-mono text-2xl font-semibold tabular-nums">
            {metrics ? `${metrics.cpu_percent.toFixed(1)}%` : "—"}
          </div>
          <div className="mt-2">
            <SparklineChart data={cpuHistory} color="#3b82f6" />
          </div>
        </div>

        <div
          className="rounded-xl border p-4"
          style={{ backgroundColor: "var(--bg-card)", borderColor: "var(--border-subtle)" }}
        >
          <div className="text-xs opacity-65">RAM Usage</div>
          <div className="mt-1 font-mono text-2xl font-semibold tabular-nums">
            {metrics ? `${metrics.memory_percent.toFixed(1)}%` : "—"}
          </div>
          <div className="mt-2">
            <SparklineChart data={ramHistory} color="#10b981" />
          </div>
          <div className="mt-1 font-mono text-[10px] opacity-60 tabular-nums">
            {metrics
              ? `${(metrics.memory_used_mb / 1024).toFixed(1)} / ${(metrics.memory_total_mb / 1024).toFixed(1)} GB`
              : ""}
          </div>
        </div>

        <div
          className="rounded-xl border p-4"
          style={{ backgroundColor: "var(--bg-card)", borderColor: "var(--border-subtle)" }}
        >
          <div className="text-xs opacity-65">Disk ({metrics?.disk_label ?? "C:\\"})</div>
          <div className="mt-1 font-mono text-2xl font-semibold tabular-nums">
            {metrics ? `${(metrics.disk_total_gb - metrics.disk_used_gb).toFixed(0)} GB` : "—"}
          </div>
          <div className="mt-3 h-2 overflow-hidden rounded-full bg-zinc-700/40">
            <div
              className="h-full bg-amber-500 transition-all"
              style={{ width: `${Math.min(100, diskPct)}%` }}
            />
          </div>
          <div className="mt-2 font-mono text-[10px] opacity-60 tabular-nums">
            {metrics
              ? `${metrics.disk_used_gb.toFixed(0)} / ${metrics.disk_total_gb.toFixed(0)} GB used`
              : ""}
          </div>
        </div>

        <div
          className="rounded-xl border p-4"
          style={{ backgroundColor: "var(--bg-card)", borderColor: "var(--border-subtle)" }}
        >
          <div className="text-xs opacity-65">Active Services</div>
          <div className="mt-1 font-mono text-2xl font-semibold tabular-nums">
            {activeServices}
            <span className="text-sm opacity-50"> / {services.length}</span>
          </div>
          <div className="mt-3 font-mono text-xs opacity-70">
            LAN: {metrics?.lan_ip ?? "—"}
          </div>
          <div className="mt-1 font-mono text-[10px] opacity-55">
            Host: {metrics?.hostname ?? "—"}
          </div>
        </div>
      </div>

      {/* Per-service Breakdown */}
      <div
        className="overflow-hidden rounded-xl border"
        style={{ backgroundColor: "var(--bg-card)", borderColor: "var(--border-subtle)" }}
      >
        <div className="border-b px-4 py-2.5 text-xs font-semibold" style={{ borderColor: "var(--border-subtle)" }}>
          Per-Service Resource Usage
        </div>
        <div className="overflow-x-auto">
          <table className="w-full text-left text-xs">
            <thead>
              <tr className="border-b text-[11px] uppercase opacity-55" style={{ borderColor: "var(--border-subtle)" }}>
                <th className="px-4 py-2">Service</th>
                <th className="px-3 py-2">Status</th>
                <th className="px-3 py-2">PID</th>
                <th className="px-3 py-2">CPU</th>
                <th className="px-3 py-2">Memory</th>
                <th className="px-3 py-2">Uptime</th>
                <th className="px-4 py-2">Port(s)</th>
              </tr>
            </thead>
            <tbody className="divide-y font-mono tabular-nums" style={{ borderColor: "var(--border-subtle)" }}>
              {services.map((svc) => {
                const m = metrics?.service_metrics.find((x) => x.id === svc.id);
                return (
                  <tr key={svc.id} style={{ borderColor: "var(--border-subtle)" }}>
                    <td className="px-4 py-2 font-sans font-medium">
                      <span className="inline-flex items-center gap-2">
                        <BrandIcon id={svc.id} engine={svc.engine} className="h-5 w-5" />
                        {svc.name}
                      </span>
                    </td>
                    <td className="px-3 py-2 font-sans">
                      <span
                        className={`inline-flex items-center gap-1.5 rounded-full px-2 py-0.5 text-[10px] font-semibold ${
                          svc.running
                            ? "bg-emerald-500/15 text-emerald-500"
                            : "bg-zinc-500/15 opacity-60"
                        }`}
                      >
                        <span className={`h-1.5 w-1.5 rounded-full ${svc.running ? "bg-emerald-500" : "bg-zinc-500"}`} />
                        {svc.running ? (svc.external ? "External" : "Running") : "Stopped"}
                      </span>
                    </td>
                    <td className="px-3 py-2 opacity-75">{svc.pid ?? "—"}</td>
                    <td className="px-3 py-2">{m && svc.running ? `${m.cpu_percent.toFixed(1)}%` : "—"}</td>
                    <td className="px-3 py-2">{m && svc.running ? `${m.memory_mb.toFixed(1)} MB` : "—"}</td>
                    <td className="px-3 py-2 opacity-75">{formatUptime(svc.uptime_secs)}</td>
                    <td className="px-4 py-2 opacity-75">
                      {svc.port}
                      {svc.ssl_port && svc.ssl_enabled ? ` / ${svc.ssl_port}` : ""}
                      {svc.ui_port ? ` / ${svc.ui_port}` : ""}
                    </td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        </div>
      </div>

      {/* Port Inspector */}
      <div
        className="overflow-hidden rounded-xl border"
        style={{ backgroundColor: "var(--bg-card)", borderColor: "var(--border-subtle)" }}
      >
        <div
          className="flex flex-wrap items-center justify-between gap-2 border-b px-4 py-2.5"
          style={{ borderColor: "var(--border-subtle)" }}
        >
          <div className="flex items-center gap-2 text-xs font-semibold">
            <span>Listening TCP Ports</span>
            <span className="rounded bg-amber-500/15 px-1.5 py-0.5 text-[10px] text-amber-500">
              {ports.filter((p) => p.conflict_service).length} matching service port(s)
            </span>
          </div>
          <div className="flex items-center gap-2">
            <label className="flex cursor-pointer items-center gap-1.5 text-xs opacity-80">
              <input
                type="checkbox"
                checked={onlyConflicts}
                onChange={(e) => setOnlyConflicts(e.target.checked)}
                className="accent-amber-500"
              />
              Service Ports Only
            </label>
            <button
              onClick={loadPorts}
              className="inline-flex items-center gap-1 rounded-md border px-2.5 py-1 text-xs"
              style={{ borderColor: "var(--border-strong)" }}
            >
              <RefreshCw className={`h-3 w-3 ${loadingPorts ? "animate-spin" : ""}`} />
              Refresh
            </button>
          </div>
        </div>
        <div className="max-h-72 overflow-y-auto">
          <table className="w-full text-left text-xs">
            <thead className="sticky top-0" style={{ backgroundColor: "var(--bg-elevated)" }}>
              <tr className="text-[11px] uppercase opacity-60">
                <th className="px-4 py-2">Port</th>
                <th className="px-3 py-2">Address</th>
                <th className="px-3 py-2">PID</th>
                <th className="px-3 py-2">Process</th>
                <th className="px-3 py-2">Match</th>
                <th className="px-4 py-2 text-right">Action</th>
              </tr>
            </thead>
            <tbody className="divide-y font-mono" style={{ borderColor: "var(--border-subtle)" }}>
              {shownPorts.map((p) => (
                <tr
                  key={`${p.port}-${p.pid}`}
                  className={p.conflict_service ? "bg-amber-500/5" : ""}
                  style={{ borderColor: "var(--border-subtle)" }}
                >
                  <td className="px-4 py-1.5 font-semibold tabular-nums">{p.port}</td>
                  <td className="px-3 py-1.5 opacity-70">{p.local_address}</td>
                  <td className="px-3 py-1.5 opacity-70 tabular-nums">{p.pid}</td>
                  <td className="px-3 py-1.5 font-sans">{p.process_name}</td>
                  <td className="px-3 py-1.5 font-sans">
                    {p.conflict_service ? (
                      <span className="inline-flex items-center gap-1 text-[11px] font-medium text-amber-500">
                        <AlertTriangle className="h-3 w-3" />
                        {p.conflict_service}
                      </span>
                    ) : (
                      <span className="opacity-35">—</span>
                    )}
                  </td>
                  <td className="px-4 py-1.5 text-right">
                    <button
                      onClick={() => handleKill(p)}
                      disabled={p.pid <= 4}
                      className="inline-flex items-center gap-1 rounded px-2 py-0.5 font-sans text-[11px] text-rose-500 hover:bg-rose-500/15 disabled:opacity-30"
                    >
                      <Skull className="h-3 w-3" />
                      Kill
                    </button>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </div>
    </div>
  );
}
