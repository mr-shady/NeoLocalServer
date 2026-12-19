import { useEffect, useRef } from "react";
import {
  Globe,
  Database,
  RefreshCw,
  Terminal,
  FolderOpen,
  FileText,
  ShieldCheck,
} from "lucide-react";

export interface ContextMenuPos {
  x: number;
  y: number;
}

interface AppContextMenuProps {
  pos: ContextMenuPos;
  onClose: () => void;
  onOpenLocalhost: () => void;
  onOpenPhpMyAdmin: () => void;
  onRefresh: () => void;
  onOpenTerminal: () => void;
  onOpenWww: () => void;
  onOpenHosts: () => void;
  onSyncSites: () => void;
}

export function AppContextMenu({
  pos,
  onClose,
  onOpenLocalhost,
  onOpenPhpMyAdmin,
  onRefresh,
  onOpenTerminal,
  onOpenWww,
  onOpenHosts,
  onSyncSites,
}: AppContextMenuProps) {
  const ref = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const dismiss = () => onClose();
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") onClose();
    };
    window.addEventListener("click", dismiss);
    window.addEventListener("blur", dismiss);
    window.addEventListener("keydown", onKey);
    return () => {
      window.removeEventListener("click", dismiss);
      window.removeEventListener("blur", dismiss);
      window.removeEventListener("keydown", onKey);
    };
  }, [onClose]);

  const left = Math.min(pos.x, window.innerWidth - 220);
  const top = Math.min(pos.y, window.innerHeight - 285);

  const items = [
    { label: "Open localhost", icon: Globe, action: onOpenLocalhost },
    { label: "Open phpMyAdmin", icon: Database, action: onOpenPhpMyAdmin },
    { divider: true as const },
    { label: "Refresh Workspace", icon: RefreshCw, action: onRefresh },
    { label: "Sync Sites, Hosts & SSL", icon: ShieldCheck, action: onSyncSites },
    { divider: true as const },
    { label: "Open Terminal", icon: Terminal, action: onOpenTerminal },
    { label: "Open WWW Folder", icon: FolderOpen, action: onOpenWww },
    { label: "Edit Windows Hosts", icon: FileText, action: onOpenHosts },
  ];

  return (
    <div
      ref={ref}
      onClick={(e) => e.stopPropagation()}
      onContextMenu={(e) => e.preventDefault()}
      className="fixed z-50 w-52 overflow-hidden rounded-xl border py-1.5 shadow-2xl backdrop-blur-md"
      style={{
        left,
        top,
        backgroundColor: "var(--bg-card)",
        borderColor: "var(--border-strong)",
      }}
    >
      {items.map((item, i) =>
        "divider" in item ? (
          <div
            key={`div-${i}`}
            className="my-1 border-t"
            style={{ borderColor: "var(--border-subtle)" }}
          />
        ) : (
          <button
            key={item.label}
            onClick={() => {
              onClose();
              item.action();
            }}
            className="flex w-full items-center gap-2.5 px-3 py-1.5 text-left text-xs font-medium transition hover:bg-[var(--accent-soft)] hover:text-[var(--accent)]"
          >
            <item.icon className="h-3.5 w-3.5 opacity-80" />
            <span>{item.label}</span>
          </button>
        )
      )}
    </div>
  );
}
