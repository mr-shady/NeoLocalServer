import type { ThemeMode } from "./types";

export interface ThemeDefinition {
  id: ThemeMode;
  label: string;
  isDark: boolean;
  canvas: string;
  card: string;
  accent: string;
  description: string;
}

export const THEMES: ThemeDefinition[] = [
  {
    id: "cobalt",
    label: "Obsidian Cobalt",
    isDark: true,
    canvas: "#080a10",
    card: "#10131c",
    accent: "#3b82f6",
    description: "Machined obsidian with electric cobalt",
  },
  {
    id: "titanium",
    label: "Graphite Amber",
    isDark: true,
    canvas: "#0c0d10",
    card: "#15171c",
    accent: "#f59e0b",
    description: "Brushed dark steel with warm amber",
  },
  {
    id: "nord",
    label: "Nord Frost",
    isDark: true,
    canvas: "#242933",
    card: "#2e3440",
    accent: "#88c0d0",
    description: "Calm arctic slate with frost cyan",
  },
  {
    id: "tokyo",
    label: "Tokyo Indigo",
    isDark: true,
    canvas: "#16161e",
    card: "#1f2335",
    accent: "#7aa2f7",
    description: "Crisp night-coding indigo palette",
  },
  {
    id: "light",
    label: "Studio Light",
    isDark: false,
    canvas: "#f5f7fb",
    card: "#ffffff",
    accent: "#2563eb",
    description: "Clean bright cobalt workstation",
  },
  {
    id: "paper",
    label: "Alabaster Slate",
    isDark: false,
    canvas: "#f4f3ef",
    card: "#ffffff",
    accent: "#334155",
    description: "Minimal monochrome light workspace",
  },
];

export function isThemeDark(theme: string): boolean {
  if (theme === "system") {
    return window.matchMedia("(prefers-color-scheme: dark)").matches;
  }
  const found = THEMES.find((t) => t.id === theme);
  return found ? found.isDark : true;
}

const AVATAR_PALETTES = [
  { bg: "rgba(59, 130, 246, 0.16)", fg: "#60a5fa", border: "rgba(59, 130, 246, 0.34)" },
  { bg: "rgba(99, 102, 241, 0.16)", fg: "#818cf8", border: "rgba(99, 102, 241, 0.34)" },
  { bg: "rgba(245, 158, 11, 0.16)", fg: "#fbbf24", border: "rgba(245, 158, 11, 0.34)" },
  { bg: "rgba(236, 72, 153, 0.16)", fg: "#f472b6", border: "rgba(236, 72, 153, 0.34)" },
  { bg: "rgba(14, 165, 233, 0.16)", fg: "#38bdf8", border: "rgba(14, 165, 233, 0.34)" },
  { bg: "rgba(249, 115, 22, 0.16)", fg: "#fb923c", border: "rgba(249, 115, 22, 0.34)" },
  { bg: "rgba(168, 85, 247, 0.16)", fg: "#c084fc", border: "rgba(168, 85, 247, 0.34)" },
  { bg: "rgba(100, 116, 139, 0.2)", fg: "#cbd5e1", border: "rgba(148, 163, 184, 0.35)" },
];

export function siteAvatarStyle(name: string) {
  let hash = 0;
  for (let i = 0; i < name.length; i++) {
    hash = (hash * 31 + name.charCodeAt(i)) >>> 0;
  }
  return AVATAR_PALETTES[hash % AVATAR_PALETTES.length];
}

export interface StackBadgeStyle {
  bg: string;
  fg: string;
  border: string;
  dot: string;
}

const STACK_STYLES: Record<string, StackBadgeStyle> = {
  wordpress: {
    bg: "rgba(14, 165, 233, 0.14)",
    fg: "#38bdf8",
    border: "rgba(14, 165, 233, 0.34)",
    dot: "#0ea5e9",
  },
  laravel: {
    bg: "rgba(244, 63, 94, 0.14)",
    fg: "#fb7185",
    border: "rgba(244, 63, 94, 0.34)",
    dot: "#f43f5e",
  },
  dle: {
    bg: "rgba(139, 92, 246, 0.15)",
    fg: "#a78bfa",
    border: "rgba(139, 92, 246, 0.36)",
    dot: "#8b5cf6",
  },
  symfony: {
    bg: "rgba(6, 182, 212, 0.14)",
    fg: "#22d3ee",
    border: "rgba(6, 182, 212, 0.34)",
    dot: "#06b6d4",
  },
  codeigniter: {
    bg: "rgba(249, 115, 22, 0.14)",
    fg: "#fb923c",
    border: "rgba(249, 115, 22, 0.34)",
    dot: "#f97316",
  },
  drupal: {
    bg: "rgba(59, 130, 246, 0.15)",
    fg: "#60a5fa",
    border: "rgba(59, 130, 246, 0.35)",
    dot: "#3b82f6",
  },
  joomla: {
    bg: "rgba(236, 72, 153, 0.14)",
    fg: "#f472b6",
    border: "rgba(236, 72, 153, 0.34)",
    dot: "#ec4899",
  },
  magento: {
    bg: "rgba(234, 88, 12, 0.15)",
    fg: "#fb923c",
    border: "rgba(234, 88, 12, 0.35)",
    dot: "#ea580c",
  },
  node: {
    bg: "rgba(16, 185, 129, 0.14)",
    fg: "#34d399",
    border: "rgba(16, 185, 129, 0.34)",
    dot: "#10b981",
  },
  "node.js": {
    bg: "rgba(16, 185, 129, 0.14)",
    fg: "#34d399",
    border: "rgba(16, 185, 129, 0.34)",
    dot: "#10b981",
  },
  vite: {
    bg: "rgba(168, 85, 247, 0.14)",
    fg: "#c084fc",
    border: "rgba(168, 85, 247, 0.34)",
    dot: "#a855f7",
  },
  php: {
    bg: "rgba(99, 102, 241, 0.15)",
    fg: "#818cf8",
    border: "rgba(99, 102, 241, 0.35)",
    dot: "#6366f1",
  },
  static: {
    bg: "rgba(245, 158, 11, 0.14)",
    fg: "#fbbf24",
    border: "rgba(245, 158, 11, 0.34)",
    dot: "#f59e0b",
  },
};

export function stackBadgeStyle(framework: string): StackBadgeStyle {
  const key = framework.trim().toLowerCase();
  if (STACK_STYLES[key]) return STACK_STYLES[key];
  for (const [k, v] of Object.entries(STACK_STYLES)) {
    if (key.includes(k)) return v;
  }
  const av = siteAvatarStyle(key || "site");
  return { bg: av.bg, fg: av.fg, border: av.border, dot: av.fg };
}
