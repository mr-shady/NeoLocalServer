import { useEffect, useState } from "react";
import { X, Save, RefreshCw, ExternalLink } from "lucide-react";
import { api } from "../api";

interface HostsModalProps {
  onClose: () => void;
  onToast: (kind: "success" | "error" | "info", msg: string) => void;
}

export function HostsModal({ onClose, onToast }: HostsModalProps) {
  const [content, setContent] = useState("");
  const [path, setPath] = useState("C:\\Windows\\System32\\drivers\\etc\\hosts");
  const [managedCount, setManagedCount] = useState(0);
  const [loading, setLoading] = useState(true);
  const [saving, setSaving] = useState(false);

  const load = async () => {
    setLoading(true);
    try {
      const info = await api.getHostsInfo();
      setContent(info.raw_content);
      setPath(info.path);
      setManagedCount(info.managed_domains.length);
    } catch (e) {
      onToast("error", String(e));
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    load();
  }, []);

  const handleSave = async () => {
    setSaving(true);
    try {
      const msg = await api.saveRawHosts(content);
      onToast("success", msg);
      await load();
    } catch (e) {
      onToast("error", String(e));
    } finally {
      setSaving(false);
    }
  };

  const handleSync = async () => {
    setSaving(true);
    try {
      const msg = await api.syncHosts();
      onToast("success", msg);
      await load();
    } catch (e) {
      onToast("error", String(e));
    } finally {
      setSaving(false);
    }
  };

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-black/60 p-4 backdrop-blur-xs"
      onClick={onClose}
    >
      <div
        onClick={(e) => e.stopPropagation()}
        className="flex max-h-[85vh] w-full max-w-3xl flex-col rounded-xl border shadow-2xl"
        style={{ backgroundColor: "var(--bg-card)", borderColor: "var(--border-strong)" }}
      >
        <div
          className="flex items-center justify-between border-b px-5 py-3.5"
          style={{ borderColor: "var(--border-subtle)" }}
        >
          <div>
            <h3 className="text-sm font-semibold">Windows Hosts Editor</h3>
            <p className="font-mono text-[11px] opacity-60">
              {path} • {managedCount} managed domain(s)
            </p>
          </div>
          <div className="flex items-center gap-2">
            <button
              onClick={() => api.openHostsEditor().catch((e) => onToast("error", String(e)))}
              className="inline-flex items-center gap-1 rounded-md border px-2.5 py-1 text-xs hover:opacity-90"
              style={{ borderColor: "var(--border-strong)" }}
            >
              <ExternalLink className="h-3.5 w-3.5" /> External Editor
            </button>
            <button onClick={onClose} className="rounded p-1 opacity-65 hover:opacity-100">
              <X className="h-4 w-4" />
            </button>
          </div>
        </div>

        <div className="flex-1 overflow-hidden p-4">
          {loading ? (
            <div className="py-16 text-center text-xs opacity-60">Loading hosts file…</div>
          ) : (
            <textarea
              value={content}
              onChange={(e) => setContent(e.target.value)}
              spellCheck={false}
              className="h-[420px] w-full resize-none rounded-lg border p-3 font-mono text-xs leading-relaxed outline-none focus:border-emerald-500"
              style={{
                backgroundColor: "var(--bg-elevated)",
                borderColor: "var(--border-subtle)",
                color: "var(--text-primary)",
              }}
            />
          )}
        </div>

        <div
          className="flex flex-wrap items-center justify-between gap-2 border-t px-5 py-3"
          style={{ borderColor: "var(--border-subtle)" }}
        >
          <span className="text-[11px] opacity-60">
            Saving may request Windows UAC elevation if not running as Administrator.
          </span>
          <div className="flex items-center gap-2">
            <button
              disabled={saving}
              onClick={handleSync}
              className="inline-flex items-center gap-1.5 rounded-lg border px-3 py-1.5 text-xs font-medium disabled:opacity-50"
              style={{ borderColor: "var(--border-strong)" }}
            >
              <RefreshCw className="h-3.5 w-3.5" /> Auto-Sync Sites
            </button>
            <button
              disabled={saving || loading}
              onClick={handleSave}
              className="inline-flex items-center gap-1.5 rounded-lg bg-emerald-600 px-3.5 py-1.5 text-xs font-semibold text-white hover:bg-emerald-500 disabled:opacity-50"
            >
              <Save className="h-3.5 w-3.5" /> Save Hosts
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}
