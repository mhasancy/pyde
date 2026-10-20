import { flavors, type AccentName, type ColorName, type FlavorName } from "@catppuccin/palette";

export type { FlavorName };

/** Custom surfaces keep Latte/Mocha's syntax colors and the learner's saved palette choices. */
export type Flavor = FlavorName | "macos-light" | "macos-dark" | "pylabs-light" | "pylabs-dark";

const FLAVOR_OVERRIDES: Partial<
  Record<Flavor, { label: string; ctp: FlavorName; colors: Partial<Record<ColorName, string>> }>
> = {
  "macos-light": {
    label: "macOS",
    ctp: "latte",
    colors: {
      base: "#ffffff",
      mantle: "#f5f5f7",
      crust: "#e5e5ea",
      surface0: "#e5e5ea",
      surface1: "#d1d1d6",
      surface2: "#b7b7bd",
      overlay0: "#98989d",
      overlay1: "#8e8e93",
      overlay2: "#76767b",
      subtext0: "#636366",
      subtext1: "#48484a",
      text: "#1d1d1f",
      blue: "#0068da",
    },
  },
  "macos-dark": {
    label: "macOS",
    ctp: "mocha",
    colors: {
      base: "#1e1e1e",
      mantle: "#2b2b2b",
      crust: "#191919",
      surface0: "#353535",
      surface1: "#414141",
      surface2: "#555555",
      overlay0: "#707075",
      overlay1: "#85858a",
      overlay2: "#99999e",
      subtext0: "#b5b5ba",
      subtext1: "#d1d1d6",
      text: "#f5f5f7",
      blue: "#5eabff",
    },
  },
  "pylabs-light": {
    label: "PyLabs",
    ctp: "latte",
    colors: {
      base: "#f8fafc",
      mantle: "#ffffff",
      crust: "#e2e8f0",
      surface0: "#e2e8f0",
      surface1: "#cbd5e1",
      surface2: "#94a3b8",
      overlay0: "#94a3b8",
      overlay1: "#8c8fa1",
      overlay2: "#7c7f93",
      subtext0: "#526174",
      subtext1: "#334155",
      text: "#0f172a",
    },
  },
  "pylabs-dark": {
    label: "PyLabs",
    ctp: "mocha",
    colors: {
      base: "#05050a",
      mantle: "#0d0d18",
      crust: "#05050a",
      surface0: "#24242e",
      surface1: "#33333d",
      surface2: "#4a4a55",
      overlay0: "#52525b",
      overlay1: "#7f849c",
      overlay2: "#9399b2",
      subtext0: "#a1a1aa",
      subtext1: "#d4d4d8",
      text: "#f4f4f5",
    },
  },
};

const ctpFlavor = (flavor: Flavor): FlavorName =>
  FLAVOR_OVERRIDES[flavor]?.ctp ?? (flavor as FlavorName);

/** Light to dark. */
export const FLAVORS: readonly Flavor[] = [
  "macos-light",
  "pylabs-light",
  "latte",
  "macos-dark",
  "frappe",
  "macchiato",
  "mocha",
  "pylabs-dark",
];

/** Catppuccin's own accents, ordered by hue so the picker reads as a spectrum. */
const CTP_ACCENTS: readonly AccentName[] = [
  "red",
  "maroon",
  "peach",
  "yellow",
  "green",
  "teal",
  "sky",
  "sapphire",
  "blue",
  "lavender",
  "mauve",
  "pink",
  "flamingo",
  "rosewater",
];

/** "pylabs" is the PyLabs brand teal (py-labs `--primary`); the rest are Catppuccin's. */
export type Accent = AccentName | "pylabs";
export const ACCENTS: readonly Accent[] = ["pylabs", ...CTP_ACCENTS];
const PYLABS = { light: "#0b6a83", dark: "#22d3ee" };

/** The colors actually on screen: one Catppuccin flavor plus an accent. */
export interface Theme {
  flavor: Flavor;
  accent: Accent;
}

/** Like VS Code: light, dark, or follow the operating system. */
export type ThemeMode = "light" | "dark" | "system";
export const MODES: readonly ThemeMode[] = ["light", "dark", "system"];
export const MODE_LABELS: Record<ThemeMode, string> = {
  light: "Light",
  dark: "Dark",
  system: "System",
};

/** Flavors to pick from for light and for dark mode. */
export const LIGHT_FLAVORS: readonly Flavor[] = ["macos-light", "pylabs-light", "latte"];
export const DARK_FLAVORS: readonly Flavor[] = [
  "macos-dark",
  "pylabs-dark",
  "frappe",
  "macchiato",
  "mocha",
];

/** What the learner picked. `light`/`dark` are the flavors used in each mode. */
export interface ThemeChoice {
  mode: ThemeMode;
  light: Flavor;
  dark: Flavor;
  accent: Accent;
}

export const DEFAULT_THEME: ThemeChoice = {
  mode: "system",
  light: "macos-light",
  dark: "macos-dark",
  accent: "blue",
};

/** Turn the learner's choice into the flavor on screen. */
export function resolveTheme(
  { mode, light, dark, accent }: ThemeChoice,
  systemDark: boolean,
): Theme {
  const useDark = mode === "dark" || (mode === "system" && systemDark);
  return { flavor: useDark ? dark : light, accent };
}

/** Whether the operating system asks for dark colors right now. */
export function systemPrefersDark(): boolean {
  return typeof matchMedia === "function" && matchMedia("(prefers-color-scheme: dark)").matches;
}

const COLOR_NAMES: readonly ColorName[] = [
  ...CTP_ACCENTS,
  "text",
  "subtext1",
  "subtext0",
  "overlay2",
  "overlay1",
  "overlay0",
  "surface2",
  "surface1",
  "surface0",
  "base",
  "mantle",
  "crust",
];

export function flavorLabel(flavor: Flavor): string {
  return FLAVOR_OVERRIDES[flavor]?.label ?? flavors[ctpFlavor(flavor)].name;
}

export function accentLabel(accent: Accent): string {
  if (accent === "pylabs") return "PyLabs";
  return accent.charAt(0).toUpperCase() + accent.slice(1);
}

export function isDark(flavor: Flavor): boolean {
  return flavors[ctpFlavor(flavor)].dark;
}

export function colorHex(flavor: Flavor, color: ColorName): string {
  return FLAVOR_OVERRIDES[flavor]?.colors[color] ?? flavors[ctpFlavor(flavor)].colors[color].hex;
}

export function accentHex(flavor: Flavor, accent: Accent): string {
  if (accent === "pylabs") return isDark(flavor) ? PYLABS.dark : PYLABS.light;
  return colorHex(flavor, accent);
}

export function contrastRatio(first: string, second: string): number {
  const luminance = (hex: string) => {
    const rgb = [1, 3, 5].map((start) => {
      const value = Number.parseInt(hex.slice(start, start + 2), 16) / 255;
      return value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4;
    });
    return rgb[0]! * 0.2126 + rgb[1]! * 0.7152 + rgb[2]! * 0.0722;
  };
  const a = luminance(first);
  const b = luminance(second);
  return (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);
}

/** Keep each hue, bringing small text up to readable contrast on the app's surfaces. */
export function readableHex(flavor: Flavor, hex: string): string {
  const surfaces = ["base", "mantle", "surface0", ...(isDark(flavor) ? ["surface1"] : [])].map(
    (name) => colorHex(flavor, name as ColorName),
  );
  const target = colorHex(flavor, "text");
  for (let step = 0; step <= 20; step++) {
    const mixed = `#${[1, 3, 5]
      .map((start) => {
        const from = Number.parseInt(hex.slice(start, start + 2), 16);
        const to = Number.parseInt(target.slice(start, start + 2), 16);
        return Math.round(from + (to - from) * (step / 20))
          .toString(16)
          .padStart(2, "0");
      })
      .join("")}`;
    if (surfaces.every((surface) => contrastRatio(mixed, surface) >= 4.5)) return mixed;
  }
  return target;
}

/**
 * CSS custom properties for a flavor + accent. They feed the shadcn/ui tokens
 * (`--background`, `--primary`, …) and expose every Catppuccin color as
 * `--ctp-<name>` (Tailwind classes such as `text-ctp-red`).
 */
export function themeVariables({ flavor, accent }: Theme): Record<string, string> {
  const c = (name: ColorName) => colorHex(flavor, name);
  const a = readableHex(flavor, accentHex(flavor, accent));
  const preferredOnColor = isDark(flavor) ? c("crust") : "#ffffff";
  const onColor = contrastRatio(a, preferredOnColor) >= 4.5 ? preferredOnColor : "#11111b";
  const vars: Record<string, string> = {
    "--background": c("base"),
    "--foreground": c("text"),
    "--card": c("mantle"),
    "--card-foreground": c("text"),
    "--popover": c("mantle"),
    "--popover-foreground": c("text"),
    "--primary": a,
    "--primary-foreground": onColor,
    "--chrome": c("mantle"),
    "--settings-background": isDark(flavor) ? c("base") : c("mantle"),
    "--settings-group": isDark(flavor) ? c("mantle") : c("base"),
    "--scrollbar": isDark(flavor) ? "rgb(255 255 255 / 0.3)" : "rgb(0 0 0 / 0.3)",
    "--surface-rim": isDark(flavor)
      ? "inset 0 1px 0 rgb(255 255 255 / 0.14)"
      : "inset 0 1px 0 rgb(255 255 255 / 0.85)",
    "--control": isDark(flavor) ? c("surface1") : "#ffffff",
    "--control-border": isDark(flavor) ? "rgb(255 255 255 / 0.12)" : "rgb(0 0 0 / 0.12)",
    "--overlay": "rgb(0 0 0 / 0.12)",
    "--shadow-control": isDark(flavor)
      ? "inset 0 1px 0 rgb(255 255 255 / 0.08), 0 1px 2px rgb(0 0 0 / 0.3)"
      : "inset 0 1px 0 rgb(255 255 255 / 0.5), 0 1px 2px rgb(0 0 0 / 0.12)",
    "--shadow-popover": isDark(flavor)
      ? "0 8px 32px rgb(0 0 0 / 0.4), 0 0 0 1px rgb(255 255 255 / 0.12)"
      : "0 8px 32px rgb(0 0 0 / 0.18), 0 0 0 1px rgb(0 0 0 / 0.08)",
    "--shadow-dialog": isDark(flavor)
      ? "0 24px 80px rgb(0 0 0 / 0.5), 0 0 0 1px rgb(255 255 255 / 0.14)"
      : "0 24px 80px rgb(0 0 0 / 0.22), 0 0 0 1px rgb(0 0 0 / 0.08)",
    "--secondary": c("surface0"),
    "--secondary-foreground": c("text"),
    "--muted": c("surface0"),
    "--muted-foreground": readableHex(flavor, c("subtext0")),
    "--accent": isDark(flavor) ? c("surface1") : c("surface0"),
    "--accent-foreground": c("text"),
    "--destructive": readableHex(flavor, c("red")),
    "--destructive-foreground":
      contrastRatio(readableHex(flavor, c("red")), preferredOnColor) >= 4.5
        ? preferredOnColor
        : "#11111b",
    "--border": c("surface0"),
    "--input": c("surface1"),
    "--ring": a,
    "--chart-1": a,
    "--chart-2": c("green"),
    "--chart-3": c("peach"),
    "--chart-4": c("sky"),
    "--chart-5": c("pink"),
    "--sidebar": c("mantle"),
    "--sidebar-foreground": c("text"),
    "--sidebar-primary": a,
    "--sidebar-primary-foreground": onColor,
    "--sidebar-accent": c("surface0"),
    "--sidebar-accent-foreground": c("text"),
    "--sidebar-border": c("surface0"),
    "--sidebar-ring": a,
    "--success": c("green"),
    "--warning": c("yellow"),
    "--info": c("blue"),
  };
  for (const name of COLOR_NAMES) {
    vars[`--ctp-${name}`] = CTP_ACCENTS.includes(name as AccentName)
      ? readableHex(flavor, c(name))
      : c(name);
  }
  vars["--ctp-pylabs"] = readableHex(flavor, accentHex(flavor, "pylabs"));
  vars["--success"] = vars["--ctp-green"]!;
  vars["--warning"] = vars["--ctp-yellow"]!;
  vars["--info"] = vars["--ctp-blue"]!;
  vars["--window-close"] = "#ff5f57";
  vars["--window-minimize"] = "#febc2e";
  vars["--window-zoom"] = "#28c840";
  vars["--window-glyph"] = "#11111b";
  return vars;
}

export function parseThemeChoice(raw: unknown): ThemeChoice {
  if (typeof raw !== "object" || raw === null) return DEFAULT_THEME;
  const { mode, light, dark, accent, flavor } = raw as Record<string, unknown>;
  const pick = <T>(list: readonly T[], value: unknown, fallback: T) =>
    list.includes(value as T) ? (value as T) : fallback;
  // Older saves stored one `flavor`: Latte meant light, any other flavor meant dark.
  const legacyMode =
    flavor === "latte" ? "light" : DARK_FLAVORS.includes(flavor as Flavor) ? "dark" : undefined;
  return {
    mode: pick(MODES, mode ?? legacyMode, DEFAULT_THEME.mode),
    light: pick(LIGHT_FLAVORS, light ?? flavor, DEFAULT_THEME.light),
    dark: pick(DARK_FLAVORS, dark ?? flavor, DEFAULT_THEME.dark),
    accent: pick(ACCENTS, accent, DEFAULT_THEME.accent),
  };
}

const STORAGE_KEY = "pyde.theme";

export function loadThemeChoice(): ThemeChoice {
  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    return raw ? parseThemeChoice(JSON.parse(raw)) : DEFAULT_THEME;
  } catch {
    return DEFAULT_THEME;
  }
}

export function saveThemeChoice(choice: ThemeChoice): void {
  try {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(choice));
  } catch {
    // Storage can be unavailable; the theme still applies for this session.
  }
}

/** Apply a theme to the document. Safe to call before React renders. */
export function applyTheme(choice: Theme, root: HTMLElement = document.documentElement): void {
  for (const [name, value] of Object.entries(themeVariables(choice))) {
    root.style.setProperty(name, value);
  }
  const dark = isDark(choice.flavor);
  root.classList.toggle("dark", dark);
  root.dataset.flavor = choice.flavor;
  root.dataset.accent = choice.accent;
  root.style.colorScheme = dark ? "dark" : "light";
}
