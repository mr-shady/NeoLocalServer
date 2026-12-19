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
    id: "obsidian",
    label: "Obsidian",
    isDark: true,
    canvas: "#09090b",
    card: "#111113",
    accent: "#10b981",
    description: "Deep neutral zinc with emerald accents",
  },
  {
    id: "emerald",
    label: "Midnight Emerald",
    isDark: true,
    canvas: "#061311",
    card: "#0c1f1c",
    accent: "#34d399",
    description: "Signature NeoLocalServer dark forest",
  },
  {
    id: "nord",
    label: "Nord Frost",
    isDark: true,
    canvas: "#242933",
    card: "#2e3440",
    accent: "#88c0d0",
    description: "Calm arctic slate with frost blue",
  },
  {
    id: "tokyo",
    label: "Tokyo Night",
    isDark: true,
    canvas: "#16161e",
    card: "#1f2335",
    accent: "#7aa2f7",
    description: "Crisp indigo night coding palette",
  },
  {
    id: "light",
    label: "Clean Light",
    isDark: false,
    canvas: "#f8fafc",
    card: "#ffffff",
    accent: "#059669",
    description: "High-contrast daytime workspace",
  },
  {
    id: "paper",
    label: "Warm Paper",
    isDark: false,
    canvas: "#f5f2eb",
    card: "#fffdf9",
    accent: "#0f766e",
    description: "Soft warm stone with teal accents",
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
  { bg: "rgba(16, 185, 129, 0.18)", fg: "#34d399", border: "rgba(16, 185, 129, 0.35)" },
  { bg: "rgba(59, 130, 246, 0.18)", fg: "#60a5fa", border: "rgba(59, 130, 246, 0.35)" },
  { bg: "rgba(168, 85, 247, 0.18)", fg: "#c084fc", border: "rgba(168, 85, 247, 0.35)" },
  { bg: "rgba(245, 158, 11, 0.18)", fg: "#fbbf24", border: "rgba(245, 158, 11, 0.35)" },
  { bg: "rgba(236, 72, 153, 0.18)", fg: "#f472b6", border: "rgba(236, 72, 153, 0.35)" },
  { bg: "rgba(6, 182, 212, 0.18)", fg: "#22d3ee", border: "rgba(6, 182, 212, 0.35)" },
  { bg: "rgba(249, 115, 22, 0.18)", fg: "#fb923c", border: "rgba(249, 115, 22, 0.35)" },
  { bg: "rgba(99, 102, 241, 0.18)", fg: "#818cf8", border: "rgba(99, 102, 241, 0.35)" },
];

export function siteAvatarStyle(name: string) {
  let hash = 0;
  for (let i = 0; i < name.length; i++) {
    hash = (hash * 31 + name.charCodeAt(i)) >>> 0;
  }
  return AVATAR_PALETTES[hash % AVATAR_PALETTES.length];
}
