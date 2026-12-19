import { useEffect, useState } from "react";
import {
  Save,
  ShieldCheck,
  RefreshCw,
  FolderOpen,
  FileText,
  FileCode2,
  Trash2,
  Plus,
  Check,
  ExternalLink,
} from "lucide-react";
import { open } from "@tauri-apps/plugin-dialog";
import { api } from "../api";
import { THEMES } from "../themes";
import type {
  ApacheConfigFile,
  AppConfig,
  HostsInfo,
  SslStatus,
  ThemeMode,
} from "../types";

interface SettingsPageProps {
  config: AppConfig;
  onConfigSaved: (cfg: AppConfig) => void;
  onOpenHosts: () => void;
  onOpenVhosts: () => void;
  onToast: (kind: "success" | "error" | "info", msg: string) => void;
}

type SettingsTab = "general" | "appearance" | "ports" | "ssl" | "apache" | "profiles";

export function SettingsPage({
  config,
  onConfigSaved,
  onOpenHosts,
  onOpenVhosts,
  onToast,
}: SettingsPageProps) {
  const [tab, setTab] = useState<SettingsTab>("general");
  const [draft, setDraft] = useState<AppConfig>(config);
  const [sslStatus, setSslStatus] = useState<SslStatus | null>(null);
  const [hostsInfo, setHostsInfo] = useState<HostsInfo | null>(null);
  const [apacheFiles, setApacheFiles] = useState<ApacheConfigFile[]>([]);
  const [saving, setSaving] = useState(false);

  const [newProfName, setNewProfName] = useState("");
  const [newProfRoot, setNewProfRoot] = useState("C:\\NeoLocalServer-2");

  useEffect(() => {
    setDraft(config);
  }, [config]);

  const loadSslAndHosts = async () => {
    api.getSslStatus().then(setSslStatus).catch(() => {});
    api.getHostsInfo().then(setHostsInfo).catch(() => {});
  };

  const loadApache = async () => {
    api.listApacheConfigs().then(setApacheFiles).catch(() => {});
  };

  useEffect(() => {
    if (tab === "ssl") loadSslAndHosts();
    if (tab === "apache") loadApache();
  }, [tab]);

  const profIdx = Math.max(
    0,
    draft.profiles.findIndex((p) => p.id === draft.active_profile_id)
  );
  const profile = draft.profiles[profIdx];

  const updateProfile = (patch: Partial<typeof profile>) => {
    const profiles = draft.profiles.map((p, i) =>
      i === profIdx ? { ...p, ...patch } : p
    );
    setDraft({ ...draft, profiles });
  };

  const updateServicePort = (
    svcId: string,
    patch: Partial<(typeof profile.services)[string]>
  ) => {
    updateProfile({
      services: {
        ...profile.services,
        [svcId]: { ...profile.services[svcId], ...patch },
      },
    });
  };

  const pickFolder = async (key: "root_dir" | "document_root" | "data_dir") => {
    const dir = await open({ directory: true, multiple: false });
    if (typeof dir === "string") updateProfile({ [key]: dir });
  };

  const handleSave = async () => {
    setSaving(true);
    try {
      const saved = await api.saveConfig(draft);
      onConfigSaved(saved);
      onToast("success", "Settings saved.");
    } catch (e) {
      onToast("error", String(e));
    } finally {
      setSaving(false);
    }
  };

  const handleSelectTheme = async (theme: ThemeMode) => {
    const next = { ...draft, theme };
    setDraft(next);
    onConfigSaved(next);
    await api.setTheme(theme).catch(() => {});
  };

  const handleCreateProfile = async () => {
    if (!newProfName.trim() || !newProfRoot.trim()) return;
    try {
      const cfg = await api.createStandaloneProfile(newProfName.trim(), newProfRoot.trim());
      onConfigSaved(cfg);
      setNewProfName("");
      onToast("success", "Created new profile.");
    } catch (e) {
      onToast("error", String(e));
    }
  };

  const handleDeleteProfile = async (id: string) => {
    try {
      const cfg = await api.deleteProfile(id);
      onConfigSaved(cfg);
      onToast("success", "Profile removed.");
    } catch (e) {
      onToast("error", String(e));
    }
  };

  return (
    <div className="mx-auto max-w-4xl space-y-4">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h1 className="text-lg font-semibold tracking-tight">Settings</h1>
          <p className="text-xs opacity-65">
            Default workspace: <span className="font-mono">C:\NeoLocalServer</span>
          </p>
        </div>
        <button
          onClick={handleSave}
          disabled={saving}
          className="btn-accent inline-flex items-center gap-1.5 rounded-lg px-4 py-1.5 text-xs font-semibold disabled:opacity-50"
        >
          <Save className="h-3.5 w-3.5" /> Save Settings
        </button>
      </div>

      <div className="flex flex-wrap gap-1 border-b pb-2" style={{ borderColor: "var(--border-subtle)" }}>
        {(
          [
            ["general", "General"],
            ["appearance", "Appearance"],
            ["ports", "Services & Ports"],
            ["ssl", "HTTPS & Hosts"],
            ["apache", "Apache & VHosts"],
            ["profiles", "Profiles"],
          ] as const
        ).map(([id, label]) => (
          <button
            key={id}
            onClick={() => setTab(id)}
            className={`rounded-md px-3 py-1.5 text-xs font-medium transition ${
              tab === id ? "btn-accent" : "opacity-75 hover:opacity-100"
            }`}
          >
            {label}
          </button>
        ))}
      </div>

      {/* GENERAL */}
      {tab === "general" && (
        <div
          className="space-y-4 rounded-xl border p-5 text-xs"
          style={{ backgroundColor: "var(--bg-card)", borderColor: "var(--border-subtle)" }}
        >
          <div className="grid grid-cols-1 gap-3 sm:grid-cols-2">
            <div>
              <label className="mb-1 block font-medium opacity-75">Hostname Template</label>
              <input
                value={profile.hostname_template}
                onChange={(e) => updateProfile({ hostname_template: e.target.value })}
                className="w-full rounded-lg border px-3 py-2 font-mono"
                style={{ backgroundColor: "var(--bg-elevated)", borderColor: "var(--border-subtle)" }}
              />
            </div>
            <div>
              <label className="mb-1 block font-medium opacity-75">MariaDB / MySQL Root Password</label>
              <input
                type="password"
                value={profile.db_root_password ?? ""}
                onChange={(e) => updateProfile({ db_root_password: e.target.value })}
                placeholder="(empty by default)"
                className="w-full rounded-lg border px-3 py-2 font-mono"
                style={{ backgroundColor: "var(--bg-elevated)", borderColor: "var(--border-subtle)" }}
              />
            </div>
          </div>

          {(
            [
              ["root_dir", "Root Directory (contains bin/, www/, data/, etc/)"],
              ["document_root", "Document Root (www/)"],
              ["data_dir", "Database Data Directory (data/)"],
            ] as const
          ).map(([key, label]) => (
            <div key={key}>
              <label className="mb-1 block font-medium opacity-75">{label}</label>
              <div className="flex gap-2">
                <input
                  value={profile[key]}
                  onChange={(e) => updateProfile({ [key]: e.target.value })}
                  className="flex-1 rounded-lg border px-3 py-2 font-mono"
                  style={{ backgroundColor: "var(--bg-elevated)", borderColor: "var(--border-subtle)" }}
                />
                <button
                  onClick={() => pickFolder(key)}
                  className="inline-flex items-center gap-1 rounded-lg border px-3 py-2"
                  style={{ borderColor: "var(--border-strong)" }}
                >
                  <FolderOpen className="h-3.5 w-3.5" /> Browse
                </button>
              </div>
            </div>
          ))}

          <div className="grid grid-cols-1 gap-2 pt-1 sm:grid-cols-2">
            <label className="flex cursor-pointer items-center gap-2 rounded-lg border p-3" style={{ borderColor: "var(--border-subtle)" }}>
              <input
                type="checkbox"
                checked={profile.auto_vhosts}
                onChange={(e) => updateProfile({ auto_vhosts: e.target.checked })}
                className="accent-emerald-500"
              />
              Auto-create Virtual Hosts
            </label>
            <label className="flex cursor-pointer items-center gap-2 rounded-lg border p-3" style={{ borderColor: "var(--border-subtle)" }}>
              <input
                type="checkbox"
                checked={profile.auto_sync_sites ?? true}
                onChange={(e) => updateProfile({ auto_sync_sites: e.target.checked })}
                className="accent-emerald-500"
              />
              Auto-watch www/ & sync new sites
            </label>
            <label className="flex cursor-pointer items-center gap-2 rounded-lg border p-3" style={{ borderColor: "var(--border-subtle)" }}>
              <input
                type="checkbox"
                checked={draft.minimize_to_tray}
                onChange={(e) => setDraft({ ...draft, minimize_to_tray: e.target.checked })}
                className="accent-emerald-500"
              />
              Minimize to System Tray on close
            </label>
            <label className="flex cursor-pointer items-center gap-2 rounded-lg border p-3" style={{ borderColor: "var(--border-subtle)" }}>
              <input
                type="checkbox"
                checked={draft.auto_check_updates ?? true}
                onChange={(e) => setDraft({ ...draft, auto_check_updates: e.target.checked })}
                className="accent-blue-500"
              />
              Check GitHub Releases automatically
            </label>
            <label className="flex cursor-pointer items-center gap-2 rounded-lg border p-3" style={{ borderColor: "var(--border-subtle)" }}>
              <input
                type="checkbox"
                checked={draft.run_at_startup}
                onChange={(e) => setDraft({ ...draft, run_at_startup: e.target.checked })}
                className="accent-blue-500"
              />
              Run when Windows starts
            </label>
          </div>
        </div>
      )}

      {/* APPEARANCE (6 THEMES) */}
      {tab === "appearance" && (
        <div className="grid grid-cols-1 gap-3 sm:grid-cols-2 lg:grid-cols-3">
          {THEMES.map((t) => {
            const active = draft.theme === t.id;
            return (
              <button
                key={t.id}
                onClick={() => handleSelectTheme(t.id)}
                className={`rounded-xl border p-4 text-left transition ${
                  active ? "border-emerald-500 ring-1 ring-emerald-500/40" : "hover:border-emerald-500/40"
                }`}
                style={{
                  backgroundColor: "var(--bg-card)",
                  borderColor: active ? undefined : "var(--border-subtle)",
                }}
              >
                <div className="mb-3 flex h-16 overflow-hidden rounded-lg border border-black/15" style={{ backgroundColor: t.canvas }}>
                  <div className="w-1/4 border-r border-white/10" style={{ backgroundColor: t.card }} />
                  <div className="flex flex-1 flex-col justify-between p-2">
                    <div className="flex items-center justify-between">
                      <div className="h-2 w-12 rounded-full opacity-50" style={{ backgroundColor: t.accent }} />
                      <div className="h-2.5 w-2.5 rounded-full" style={{ backgroundColor: t.accent }} />
                    </div>
                    <div className="grid grid-cols-2 gap-1.5">
                      <div className="h-5 rounded" style={{ backgroundColor: t.card }} />
                      <div className="h-5 rounded" style={{ backgroundColor: t.card }} />
                    </div>
                  </div>
                </div>
                <div className="flex items-center justify-between">
                  <span className="text-sm font-semibold">{t.label}</span>
                  {active && <Check className="h-4 w-4 text-emerald-500" />}
                </div>
                <div className="mt-0.5 text-[11px] opacity-65">{t.description}</div>
              </button>
            );
          })}
        </div>
      )}

      {/* SERVICES & PORTS */}
      {tab === "ports" && (
        <div
          className="divide-y rounded-xl border text-xs"
          style={{ backgroundColor: "var(--bg-card)", borderColor: "var(--border-subtle)" }}
        >
          {["apache", "nginx", "mysql", "postgresql", "redis", "memcached", "mailpit", "mongodb"].map(
            (svcId) => {
              const cfg = profile.services[svcId];
              if (!cfg) return null;
              return (
                <div
                  key={svcId}
                  className="flex flex-wrap items-center justify-between gap-3 px-4 py-3"
                  style={{ borderColor: "var(--border-subtle)" }}
                >
                  <label className="flex w-40 cursor-pointer items-center gap-2.5 font-semibold capitalize">
                    <input
                      type="checkbox"
                      checked={cfg.enabled}
                      onChange={(e) => updateServicePort(svcId, { enabled: e.target.checked })}
                      className="accent-emerald-500"
                    />
                    {svcId === "mysql" ? "MariaDB / MySQL" : svcId}
                  </label>
                  <div className="flex flex-wrap items-center gap-4">
                    <label className="flex items-center gap-2 opacity-80">
                      Port
                      <input
                        type="number"
                        value={cfg.port}
                        onChange={(e) =>
                          updateServicePort(svcId, {
                            port: parseInt(e.target.value, 10) || cfg.port,
                          })
                        }
                        className="w-20 rounded border px-2 py-1 font-mono"
                        style={{ backgroundColor: "var(--bg-elevated)", borderColor: "var(--border-subtle)" }}
                      />
                    </label>
                    {(svcId === "apache" || svcId === "nginx") && (
                      <>
                        <label className="flex items-center gap-2 opacity-80">
                          SSL
                          <input
                            type="number"
                            value={cfg.ssl_port ?? 443}
                            onChange={(e) =>
                              updateServicePort(svcId, {
                                ssl_port: parseInt(e.target.value, 10) || 443,
                              })
                            }
                            className="w-20 rounded border px-2 py-1 font-mono"
                            style={{ backgroundColor: "var(--bg-elevated)", borderColor: "var(--border-subtle)" }}
                          />
                        </label>
                        <label className="flex cursor-pointer items-center gap-1.5">
                          <input
                            type="checkbox"
                            checked={cfg.ssl_enabled}
                            onChange={(e) =>
                              updateServicePort(svcId, { ssl_enabled: e.target.checked })
                            }
                            className="accent-emerald-500"
                          />
                          HTTPS
                        </label>
                      </>
                    )}
                    {svcId === "mailpit" && (
                      <label className="flex items-center gap-2 opacity-80">
                        Web UI
                        <input
                          type="number"
                          value={cfg.ui_port ?? 8025}
                          onChange={(e) =>
                            updateServicePort(svcId, {
                              ui_port: parseInt(e.target.value, 10) || 8025,
                            })
                          }
                          className="w-20 rounded border px-2 py-1 font-mono"
                          style={{ backgroundColor: "var(--bg-elevated)", borderColor: "var(--border-subtle)" }}
                        />
                      </label>
                    )}
                  </div>
                </div>
              );
            }
          )}
        </div>
      )}

      {/* SSL & HOSTS */}
      {tab === "ssl" && (
        <div className="space-y-4">
          <div
            className="rounded-xl border p-5 text-xs"
            style={{ backgroundColor: "var(--bg-card)", borderColor: "var(--border-subtle)" }}
          >
            <div className="flex flex-wrap items-center justify-between gap-3">
              <div className="flex items-center gap-3">
                <ShieldCheck
                  className={`h-8 w-8 ${sslStatus?.ca_trusted ? "text-emerald-500" : "text-amber-500"}`}
                />
                <div>
                  <div className="text-sm font-semibold">
                    Local Root CA —{" "}
                    <span className={sslStatus?.ca_trusted ? "text-emerald-500" : "text-amber-500"}>
                      {sslStatus?.ca_trusted ? "Trusted" : "Not Yet Trusted"}
                    </span>
                  </div>
                  <div className="mt-0.5 font-mono text-[11px] opacity-60">
                    {sslStatus?.ssl_dir ?? "—"}
                  </div>
                </div>
              </div>
              <div className="flex gap-2">
                <button
                  onClick={() =>
                    api
                      .trustRootCa()
                      .then((m) => {
                        onToast("success", m);
                        loadSslAndHosts();
                      })
                      .catch((e) => onToast("error", String(e)))
                  }
                  className="rounded-lg bg-emerald-600 px-3 py-1.5 text-xs font-semibold text-white hover:bg-emerald-500"
                >
                  Generate & Trust CA
                </button>
                <button
                  onClick={() =>
                    api
                      .regenerateSslCerts()
                      .then((m) => {
                        onToast("success", m);
                        loadSslAndHosts();
                      })
                      .catch((e) => onToast("error", String(e)))
                  }
                  className="inline-flex items-center gap-1 rounded-lg border px-3 py-1.5 text-xs"
                  style={{ borderColor: "var(--border-strong)" }}
                >
                  <RefreshCw className="h-3.5 w-3.5" /> Regen Certs
                </button>
              </div>
            </div>
          </div>

          <div
            className="rounded-xl border p-5 text-xs"
            style={{ backgroundColor: "var(--bg-card)", borderColor: "var(--border-subtle)" }}
          >
            <div className="mb-3 flex flex-wrap items-center justify-between gap-2">
              <div className="flex items-center gap-2">
                <FileText className="h-4 w-4 text-emerald-500" />
                <div>
                  <div className="text-sm font-semibold">Windows Hosts File</div>
                  <div className="font-mono text-[11px] opacity-60">
                    {hostsInfo?.managed_domains.length ?? 0} managed domain(s) synced
                  </div>
                </div>
              </div>
              <div className="flex gap-2">
                <button
                  onClick={onOpenHosts}
                  className="rounded-lg border px-3 py-1.5 font-medium"
                  style={{ borderColor: "var(--border-strong)" }}
                >
                  Edit Inline
                </button>
                <button
                  onClick={() =>
                    api.openHostsEditor().catch((e) => onToast("error", String(e)))
                  }
                  className="inline-flex items-center gap-1 rounded-lg border px-3 py-1.5"
                  style={{ borderColor: "var(--border-strong)" }}
                >
                  <ExternalLink className="h-3.5 w-3.5" /> Open File
                </button>
                <button
                  onClick={() =>
                    api
                      .syncHosts()
                      .then((m) => {
                        onToast("success", m);
                        loadSslAndHosts();
                      })
                      .catch((e) => onToast("error", String(e)))
                  }
                  className="rounded-lg bg-emerald-600 px-3 py-1.5 font-semibold text-white hover:bg-emerald-500"
                >
                  Sync Hosts
                </button>
              </div>
            </div>
          </div>
        </div>
      )}

      {/* APACHE & VHOSTS */}
      {tab === "apache" && (
        <div
          className="space-y-3 rounded-xl border p-5 text-xs"
          style={{ backgroundColor: "var(--bg-card)", borderColor: "var(--border-subtle)" }}
        >
          <div className="flex flex-wrap items-center justify-between gap-2">
            <div>
              <h2 className="text-sm font-semibold">Apache Virtual Hosts (`sites-enabled`)</h2>
              <p className="opacity-65">Inspect, edit, validate (`httpd -t`), or regenerate all auto virtual hosts.</p>
            </div>
            <div className="flex gap-2">
              <button
                onClick={onOpenVhosts}
                className="inline-flex items-center gap-1.5 rounded-lg bg-emerald-600 px-3 py-1.5 font-semibold text-white hover:bg-emerald-500"
              >
                <FileCode2 className="h-3.5 w-3.5" /> Open Editor
              </button>
              <button
                onClick={() =>
                  api
                    .resetAutoVhosts()
                    .then((m) => {
                      onToast("success", m);
                      loadApache();
                    })
                    .catch((e) => onToast("error", String(e)))
                }
                className="inline-flex items-center gap-1.5 rounded-lg border px-3 py-1.5"
                style={{ borderColor: "var(--border-strong)" }}
              >
                <RefreshCw className="h-3.5 w-3.5" /> Regenerate All [auto]
              </button>
            </div>
          </div>

          <div className="grid max-h-72 grid-cols-1 gap-1.5 overflow-y-auto sm:grid-cols-2">
            {apacheFiles.map((f) => (
              <button
                key={f.path}
                onClick={onOpenVhosts}
                className="flex items-center justify-between rounded-lg border px-3 py-2 text-left font-mono text-[11px] hover:border-emerald-500/50"
                style={{ backgroundColor: "var(--bg-elevated)", borderColor: "var(--border-subtle)" }}
              >
                <span className="truncate">{f.name}</span>
                <span className="ml-2 shrink-0 text-[10px] opacity-55">
                  {f.editable ? "edit" : "read-only"}
                </span>
              </button>
            ))}
          </div>
        </div>
      )}

      {/* PROFILES */}
      {tab === "profiles" && (
        <div className="space-y-4 text-xs">
          <div
            className="divide-y rounded-xl border"
            style={{ backgroundColor: "var(--bg-card)", borderColor: "var(--border-subtle)" }}
          >
            {draft.profiles.map((p) => {
              const isAct = p.id === draft.active_profile_id;
              return (
                <div
                  key={p.id}
                  className="flex flex-wrap items-center justify-between gap-2 px-4 py-3"
                  style={{ borderColor: "var(--border-subtle)" }}
                >
                  <div>
                    <div className="font-semibold">
                      {p.name}{" "}
                      {isAct && (
                        <span className="ml-1 rounded bg-emerald-500/15 px-1.5 py-0.5 text-[10px] text-emerald-400">
                          Active
                        </span>
                      )}
                    </div>
                    <div className="font-mono text-[11px] opacity-60">{p.root_dir}</div>
                  </div>
                  <div className="flex items-center gap-2">
                    {!isAct && (
                      <button
                        onClick={() =>
                          api
                            .switchProfile(p.id)
                            .then((c) => {
                              onConfigSaved(c);
                              onToast("success", `Switched to ${p.name}`);
                            })
                            .catch((e) => onToast("error", String(e)))
                        }
                        className="rounded-md bg-emerald-600 px-2.5 py-1 text-[11px] font-semibold text-white"
                      >
                        Activate
                      </button>
                    )}
                    {draft.profiles.length > 1 && (
                      <button
                        onClick={() => handleDeleteProfile(p.id)}
                        className="rounded p-1.5 opacity-60 hover:bg-rose-500/15 hover:text-rose-500 hover:opacity-100"
                      >
                        <Trash2 className="h-3.5 w-3.5" />
                      </button>
                    )}
                  </div>
                </div>
              );
            })}
          </div>

          <div
            className="space-y-3 rounded-xl border p-4"
            style={{ backgroundColor: "var(--bg-card)", borderColor: "var(--border-subtle)" }}
          >
            <h3 className="font-semibold">Create Standalone Environment Profile</h3>
            <div className="flex flex-wrap gap-2">
              <input
                value={newProfName}
                onChange={(e) => setNewProfName(e.target.value)}
                placeholder="Work Stack"
                className="flex-1 rounded-lg border px-3 py-1.5"
                style={{ backgroundColor: "var(--bg-elevated)", borderColor: "var(--border-subtle)" }}
              />
              <input
                value={newProfRoot}
                onChange={(e) => setNewProfRoot(e.target.value)}
                placeholder="C:\NeoLocalServer-Work"
                className="flex-1 rounded-lg border px-3 py-1.5 font-mono"
                style={{ backgroundColor: "var(--bg-elevated)", borderColor: "var(--border-subtle)" }}
              />
              <button
                onClick={handleCreateProfile}
                className="inline-flex items-center gap-1 rounded-lg bg-emerald-600 px-3 py-1.5 font-semibold text-white"
              >
                <Plus className="h-3.5 w-3.5" /> Create
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
