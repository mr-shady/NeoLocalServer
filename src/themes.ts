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
