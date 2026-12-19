import { CheckCircle2, AlertCircle, Info, X } from "lucide-react";

export interface ToastItem {
  id: number;
  kind: "success" | "error" | "info";
  message: string;
}

export function ToastContainer({
  toasts,
  onDismiss,
}: {
  toasts: ToastItem[];
  onDismiss: (id: number) => void;
}) {
  if (toasts.length === 0) return null;
  return (
    <div className="fixed right-4 bottom-4 z-50 flex max-w-sm flex-col gap-2">
      {toasts.map((t) => (
        <div
          key={t.id}
          className="flex items-start gap-2.5 rounded-lg border px-3.5 py-2.5 text-xs shadow-lg backdrop-blur-md"
          style={{
            backgroundColor: "var(--bg-card)",
            borderColor:
              t.kind === "error"
                ? "rgba(239,68,68,0.45)"
                : t.kind === "success"
                ? "rgba(16,185,129,0.45)"
                : "var(--border-strong)",
          }}
        >
          {t.kind === "success" && (
            <CheckCircle2 className="mt-0.5 h-3.5 w-3.5 shrink-0 text-emerald-500" />
          )}
          {t.kind === "error" && (
            <AlertCircle className="mt-0.5 h-3.5 w-3.5 shrink-0 text-rose-500" />
          )}
          {t.kind === "info" && (
            <Info className="mt-0.5 h-3.5 w-3.5 shrink-0 text-blue-500" />
          )}
          <span className="flex-1 leading-relaxed break-words">{t.message}</span>
          <button
            onClick={() => onDismiss(t.id)}
            className="opacity-60 hover:opacity-100"
          >
            <X className="h-3.5 w-3.5" />
          </button>
        </div>
      ))}
    </div>
  );
}
