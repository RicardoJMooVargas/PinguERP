import { computed, reactive } from "vue";

export type ThemeColorMode = "light" | "dark" | "system";
export type ThemePresetId =
  | "pingu-blue"
  | "emerald"
  | "violet"
  | "amber"
  | "rose"
  | "custom";

export interface ThemePreset {
  id: ThemePresetId;
  name: string;
  swatch: string;
  lightAccent: string;
  lightStrong: string;
  darkAccent: string;
  darkStrong: string;
}

export interface ThemeState {
  mode: ThemeColorMode;
  preset: ThemePresetId;
  customHex: string;
}

export const THEME_PRESETS: ThemePreset[] = [
  {
    id: "pingu-blue",
    name: "Azul Pingu",
    swatch: "#7FA7E0",
    lightAccent: "#7FA7E0",
    lightStrong: "#4C7CC4",
    darkAccent: "#6E9EE8",
    darkStrong: "#9ABFFD",
  },
  {
    id: "emerald",
    name: "Esmeralda",
    swatch: "#4FA87C",
    lightAccent: "#58B084",
    lightStrong: "#2D8259",
    darkAccent: "#4CC38A",
    darkStrong: "#7EE0B0",
  },
  {
    id: "violet",
    name: "Lavanda",
    swatch: "#957BE5",
    lightAccent: "#957BE5",
    lightStrong: "#6849C6",
    darkAccent: "#9B82F3",
    darkStrong: "#C2B0FF",
  },
  {
    id: "amber",
    name: "Ámbar",
    swatch: "#E09648",
    lightAccent: "#E09648",
    lightStrong: "#B5681B",
    darkAccent: "#E8A254",
    darkStrong: "#FFC788",
  },
  {
    id: "rose",
    name: "Coral",
    swatch: "#DE7897",
    lightAccent: "#DE7897",
    lightStrong: "#B84568",
    darkAccent: "#E67597",
    darkStrong: "#FFA6C0",
  },
];

const STORAGE_KEY = "pingu.theme.v1";

function normalizeHex(hex: string): string {
  const clean = hex.trim().replace(/^#/, "");
  if (/^[0-9a-fA-F]{3}$/.test(clean)) {
    return (
      "#" +
      clean
        .split("")
        .map((c) => c + c)
        .join("")
        .toUpperCase()
    );
  }
  if (/^[0-9a-fA-F]{6}$/.test(clean)) {
    return "#" + clean.toUpperCase();
  }
  return "#7FA7E0";
}

function hexToRgb(hex: string): [number, number, number] {
  const norm = normalizeHex(hex).slice(1);
  return [
    parseInt(norm.slice(0, 2), 16),
    parseInt(norm.slice(2, 4), 16),
    parseInt(norm.slice(4, 6), 16),
  ];
}

function rgbToHex(r: number, g: number, b: number): string {
  const clamp = (n: number) =>
    Math.max(0, Math.min(255, Math.round(n)))
      .toString(16)
      .padStart(2, "0");
  return `#${clamp(r)}${clamp(g)}${clamp(b)}`.toUpperCase();
}

export function mixHex(hexA: string, hexB: string, weightA: number): string {
  const w = Math.max(0, Math.min(1, weightA));
  const [r1, g1, b1] = hexToRgb(hexA);
  const [r2, g2, b2] = hexToRgb(hexB);
  return rgbToHex(
    r1 * w + r2 * (1 - w),
    g1 * w + g2 * (1 - w),
    b1 * w + b2 * (1 - w),
  );
}

function loadStoredState(): ThemeState {
  const fallback: ThemeState = {
    mode: "light",
    preset: "pingu-blue",
    customHex: "#7FA7E0",
  };
  if (typeof window === "undefined") return fallback;
  try {
    const raw = window.localStorage.getItem(STORAGE_KEY);
    if (!raw) return fallback;
    const parsed = JSON.parse(raw) as Partial<ThemeState>;
    const mode: ThemeColorMode =
      parsed.mode === "light" || parsed.mode === "dark" || parsed.mode === "system"
        ? parsed.mode
        : fallback.mode;
    const validPreset =
      parsed.preset === "custom" ||
      THEME_PRESETS.some((p) => p.id === parsed.preset);
    return {
      mode,
      preset: validPreset ? (parsed.preset as ThemePresetId) : fallback.preset,
      customHex: parsed.customHex ? normalizeHex(parsed.customHex) : fallback.customHex,
    };
  } catch {
    return fallback;
  }
}

const state = reactive<ThemeState>(loadStoredState());

const systemDark = reactive({
  matches:
    typeof window !== "undefined" &&
    typeof window.matchMedia === "function" &&
    window.matchMedia("(prefers-color-scheme: dark)").matches,
});

let mediaListening = false;

function buildCssVariables(resolvedMode: "light" | "dark"): string {
  const isDark = resolvedMode === "dark";
  let accent: string;
  let accentStrong: string;

  if (state.preset === "custom") {
    const norm = normalizeHex(state.customHex);
    accent = isDark ? mixHex(norm, "#FFFFFF", 0.85) : norm;
    accentStrong = isDark ? mixHex(norm, "#FFFFFF", 0.62) : mixHex(norm, "#000000", 0.72);
  } else {
    const preset = THEME_PRESETS.find((p) => p.id === state.preset) ?? THEME_PRESETS[0];
    accent = isDark ? preset.darkAccent : preset.lightAccent;
    accentStrong = isDark ? preset.darkStrong : preset.lightStrong;
  }

  if (isDark) {
    return `:root {
  color-scheme: dark;
  --pc-bg: #191B20;
  --pc-sidebar: ${mixHex(accent, "#20232A", 0.06)};
  --pc-hover: ${mixHex(accent, "#2A2E37", 0.14)};
  --pc-active: ${mixHex(accent, "#323743", 0.26)};
  --pc-border: ${mixHex(accent, "#2E333E", 0.10)};
  --pc-text: #ECEFF5;
  --pc-text-muted: #A2AAB8;
  --pc-text-faint: #6E7787;
  --pc-accent: ${accent};
  --pc-accent-strong: ${accentStrong};
  --pc-accent-soft: ${mixHex(accent, "#191B20", 0.22)};
  --pc-ink: #ECEFF5;
  --pc-ink-fg: #16181D;
  --pc-ink-hover: #FFFFFF;
  --pc-led-spark: #FFFFFF;
  --pc-success-bg: #183526;
  --pc-success: #67D494;
  --pc-warn-bg: #3A2C14;
  --pc-warn: #F0BC5E;
  --pc-danger-bg: #3B1B1E;
  --pc-danger: #F28080;
}`;
  }

  return `:root {
  color-scheme: light;
  --pc-bg: #FFFFFF;
  --pc-sidebar: ${mixHex(accent, "#F5F7FB", 0.08)};
  --pc-hover: ${mixHex(accent, "#EBEEF5", 0.16)};
  --pc-active: ${mixHex(accent, "#E2E7F2", 0.28)};
  --pc-border: ${mixHex(accent, "#E3E7EF", 0.10)};
  --pc-text: #1F2430;
  --pc-text-muted: #6B7385;
  --pc-text-faint: #9AA3B5;
  --pc-accent: ${accent};
  --pc-accent-strong: ${accentStrong};
  --pc-accent-soft: ${mixHex(accent, "#FFFFFF", 0.16)};
  --pc-ink: #2B2F3A;
  --pc-ink-fg: #FFFFFF;
  --pc-ink-hover: #1B1E26;
  --pc-led-spark: #FFFFFF;
  --pc-success-bg: #DDF1E4;
  --pc-success: #2F7A4D;
  --pc-warn-bg: #FBEFD5;
  --pc-warn: #8A6116;
  --pc-danger-bg: #F8DCDC;
  --pc-danger: #B34747;
}`;
}

export function applyTheme(): void {
  if (typeof document === "undefined") return;
  const resolved: "light" | "dark" =
    state.mode === "system" ? (systemDark.matches ? "dark" : "light") : state.mode;

  let styleEl = document.getElementById("pc-dynamic-theme") as HTMLStyleElement | null;
  if (!styleEl) {
    styleEl = document.createElement("style");
    styleEl.id = "pc-dynamic-theme";
    document.head.appendChild(styleEl);
  }
  styleEl.textContent = buildCssVariables(resolved);
  document.documentElement.dataset.colorMode = resolved;
}

function saveState(): void {
  if (typeof window === "undefined") return;
  try {
    window.localStorage.setItem(STORAGE_KEY, JSON.stringify(state));
  } catch {
    // Ignore storage quota errors
  }
}

export function initTheme(): void {
  if (typeof window !== "undefined" && !mediaListening && typeof window.matchMedia === "function") {
    mediaListening = true;
    const mq = window.matchMedia("(prefers-color-scheme: dark)");
    systemDark.matches = mq.matches;
    mq.addEventListener("change", (ev) => {
      systemDark.matches = ev.matches;
      if (state.mode === "system") {
        applyTheme();
      }
    });
  }
  applyTheme();
}

export function useTheme() {
  const resolvedMode = computed<"light" | "dark">(() =>
    state.mode === "system" ? (systemDark.matches ? "dark" : "light") : state.mode,
  );

  const activeSwatch = computed(() => {
    if (state.preset === "custom") return normalizeHex(state.customHex);
    return (THEME_PRESETS.find((p) => p.id === state.preset) ?? THEME_PRESETS[0]).swatch;
  });

  function setMode(mode: ThemeColorMode) {
    state.mode = mode;
    saveState();
    applyTheme();
  }

  function toggleDarkLight() {
    setMode(resolvedMode.value === "dark" ? "light" : "dark");
  }

  function setPreset(preset: ThemePresetId) {
    state.preset = preset;
    saveState();
    applyTheme();
  }

  function setCustomHex(hex: string) {
    state.customHex = normalizeHex(hex);
    state.preset = "custom";
    saveState();
    applyTheme();
  }

  return {
    state,
    resolvedMode,
    activeSwatch,
    presets: THEME_PRESETS,
    setMode,
    toggleDarkLight,
    setPreset,
    setCustomHex,
  };
}
