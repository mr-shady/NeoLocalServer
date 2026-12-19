import { useEffect, useState } from "react";
import { X, Save, FileCode2, Lock } from "lucide-react";
import { api } from "../api";
import type { ApacheConfigFile } from "../types";

interface VhostModalProps {
  initialDomain?: string | null;
  onClose: () => void;
  onToast: (kind: "success" | "error" | "info", msg: string) => void;
}

export function VhostModal({ initialDomain, onClose, onToast }: VhostModalProps) {
  const [files, setFiles] = useState<ApacheConfigFile[]>([]);
  const [active, setActive] = useState<ApacheConfigFile | null>(null);
  const [content, setContent] = useState("");
  const [saving, setSaving] = useState(false);

  const loadFiles = async () => {
    const list = await api.listApacheConfigs();
    setFiles(list);
    if (list.length > 0) {
      const target =
        (initialDomain &&
          list.find((f) => f.name.toLowerCase().includes(initialDomain.toLowerCase()))) ||
        list[0];
      selectFile(target);
    }
  };

  const selectFile = async (f: ApacheConfigFile) => {
    setActive(f);
    try {
      setContent(await api.readTextFile(f.path));
    } catch (e) {
      setContent("");
      onToast("error", String(e));
    }
  };

  useEffect(() => {
    loadFiles().catch((e) => onToast("error", String(e)));
  }, []);

  const handleSave = async () => {
    if (!active || !active.editable) return;
    setSaving(true);
    try {
      const msg = await api.saveApacheConfig(active.path, content);
      onToast("success", msg);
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
        className="flex h-[82vh] w-full max-w-5xl flex-col overflow-hidden rounded-xl border shadow-2xl"
        style={{ backgroundColor: "var(--bg-card)", borderColor: "var(--border-strong)" }}
      >
        <div
          className="flex items-center justify-between border-b px-5 py-3"
          style={{ borderColor: "var(--border-subtle)" }}
        >
          <div className="flex items-center gap-2">
            <FileCode2 className="h-4 w-4 text-emerald-500" />
            <h3 className="text-sm font-semibold">Apache Sites & Config Editor</h3>
          </div>
          <button onClick={onClose} className="rounded p-1 opacity-65 hover:opacity-100">
            <X className="h-4 w-4" />
          </button>
        </div>

        <div className="flex min-h-0 flex-1">
          <div
            className="w-64 shrink-0 overflow-y-auto border-r p-2"
            style={{ borderColor: "var(--border-subtle)", backgroundColor: "var(--bg-sidebar)" }}
          >
            {files.map((f) => (
              <button
                key={f.path}
                onClick={() => selectFile(f)}
                className={`mb-0.5 flex w-full items-center justify-between rounded-md px-2.5 py-1.5 text-left font-mono text-[11px] transition ${
                  active?.path === f.path
                    ? "bg-emerald-600 text-white"
                    : "opacity-80 hover:bg-emerald-500/10"
                }`}
              >
                <span className="truncate">{f.name}</span>
                {!f.editable && <Lock className="ml-1 h-3 w-3 shrink-0 opacity-60" />}
              </button>
            ))}
            {files.length === 0 && (
              <div className="p-4 text-xs opacity-60">No Apache config files generated yet.</div>
            )}
          </div>

          <div className="flex min-w-0 flex-1 flex-col p-4">
            {active && (
              <>
                <div className="mb-2 flex items-center justify-between gap-2">
                  <span className="truncate font-mono text-[11px] opacity-65">{active.path}</span>
                  {!active.editable && (
                    <span className="rounded bg-amber-500/15 px-2 py-0.5 text-[10px] font-medium text-amber-400">
                      Read-only (Laragon source)
                    </span>
                  )}
                </div>
                <textarea
                  value={content}
                  readOnly={!active.editable}
                  onChange={(e) => setContent(e.target.value)}
                  spellCheck={false}
                  className="min-h-0 flex-1 resize-none rounded-lg border p-3 font-mono text-xs leading-relaxed outline-none focus:border-emerald-500"
                  style={{
                    backgroundColor: "var(--bg-elevated)",
                    borderColor: "var(--border-subtle)",
                    color: "var(--text-primary)",
                  }}
                />
              </>
            )}
          </div>
        </div>

        <div
          className="flex items-center justify-between border-t px-5 py-3 text-xs"
          style={{ borderColor: "var(--border-subtle)" }}
        >
          <span className="opacity-60">
            Creates a <span className="font-mono">.bak</span> backup and runs <span className="font-mono">httpd -t</span> automatically on save.
          </span>
          <button
            disabled={saving || !active?.editable}
            onClick={handleSave}
            className="inline-flex items-center gap-1.5 rounded-lg bg-emerald-600 px-3.5 py-1.5 font-semibold text-white hover:bg-emerald-500 disabled:opacity-45"
          >
            <Save className="h-3.5 w-3.5" /> Save & Validate
          </button>
        </div>
      </div>
    </div>
  );
}
