import { useEffect, useState } from "react";
import QRCode from "qrcode";
import { X, Smartphone, ExternalLink } from "lucide-react";
import { openUrl } from "@tauri-apps/plugin-opener";

interface QrModalProps {
  siteName: string;
  url: string;
  lanUrl: string;
  onClose: () => void;
}

export function QrModal({ siteName, url, lanUrl, onClose }: QrModalProps) {
  const [svg, setSvg] = useState("");
  const [target, setTarget] = useState<"lan" | "local">("lan");
  const activeUrl = target === "lan" ? lanUrl : url;

  useEffect(() => {
    QRCode.toString(activeUrl, {
      type: "svg",
      margin: 1,
      width: 220,
      color: { dark: "#09090b", light: "#ffffff" },
    })
      .then(setSvg)
      .catch(() => setSvg(""));
  }, [activeUrl]);

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-black/60 p-4 backdrop-blur-xs"
      onClick={onClose}
    >
      <div
        className="w-full max-w-sm rounded-xl border p-5 shadow-2xl"
        style={{
          backgroundColor: "var(--bg-card)",
          borderColor: "var(--border-strong)",
        }}
        onClick={(e) => e.stopPropagation()}
      >
        <div className="mb-4 flex items-center justify-between">
          <div className="flex items-center gap-2">
            <Smartphone className="h-4 w-4 text-blue-500" />
            <h3 className="text-sm font-semibold">Mobile Preview — {siteName}</h3>
          </div>
          <button
            onClick={onClose}
            className="rounded-md p-1 opacity-70 hover:opacity-100"
          >
            <X className="h-4 w-4" />
          </button>
        </div>

        <div className="mb-3 flex gap-1 rounded-lg border p-1" style={{ borderColor: "var(--border-subtle)" }}>
          <button
            onClick={() => setTarget("lan")}
            className={`flex-1 rounded-md px-2 py-1 text-xs font-medium transition ${
              target === "lan"
                ? "bg-blue-600 text-white"
                : "opacity-70 hover:opacity-100"
            }`}
          >
            LAN IP URL
          </button>
          <button
            onClick={() => setTarget("local")}
            className={`flex-1 rounded-md px-2 py-1 text-xs font-medium transition ${
              target === "local"
                ? "bg-blue-600 text-white"
                : "opacity-70 hover:opacity-100"
            }`}
          >
            .test Domain
          </button>
        </div>

        <div className="mx-auto mb-3 flex h-[236px] w-[236px] items-center justify-center rounded-lg bg-white p-2 shadow-inner">
          {svg ? (
            <div dangerouslySetInnerHTML={{ __html: svg }} />
          ) : (
            <span className="text-xs text-zinc-500">Generating QR…</span>
          )}
        </div>

        <p
          className="mb-3 truncate rounded-md px-2.5 py-1.5 text-center font-mono text-xs"
          style={{ backgroundColor: "var(--bg-elevated)" }}
        >
          {activeUrl}
        </p>

        <div className="flex justify-end gap-2">
          <button
            onClick={() => openUrl(url)}
            className="inline-flex items-center gap-1.5 rounded-md border px-3 py-1.5 text-xs font-medium hover:opacity-90"
            style={{ borderColor: "var(--border-strong)" }}
          >
            <ExternalLink className="h-3.5 w-3.5" />
            Open Locally
          </button>
          <button
            onClick={onClose}
            className="rounded-md bg-blue-600 px-3 py-1.5 text-xs font-medium text-white hover:bg-blue-500"
          >
            Done
          </button>
        </div>
      </div>
    </div>
  );
}
