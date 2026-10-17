import { flavors, type AccentName, type ColorName, type FlavorName } from "@catppuccin/palette";

export type { AccentName, FlavorName };

/** Light to dark, the order Catppuccin uses. */
export const FLAVORS: readonly FlavorName[] = ["latte", "frappe", "macchiato", "mocha"];

export const ACCENTS: readonly AccentName[] = [
  "rosewater",
  "flamingo",
  "pink",
  "mauve",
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
];

export interface ThemeChoice {
  flavor: FlavorName;
  accent: AccentName;
}

export const DEFAULT_THEME: ThemeChoice = { flavor: "mocha", accent: "mauve" };

const COLOR_NAMES: readonly ColorName[] = [
  ...ACCENTS,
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

export function flavorLabel(flavor: FlavorName): string {
  return flavors[flavor].name;
}

export function accentLabel(accent: AccentName): string {
  return accent.charAt(0).toUpperCase() + accent.slice(1);
}

export function isDark(flavor: FlavorName): boolean {
  return flavors[flavor].dark;
}

export function colorHex(flavor: FlavorName, color: ColorName): string {
  return flavors[flavor].colors[color].hex;
}

/**
 * CSS custom properties for a flavor + accent. They feed the shadcn/ui tokens
 * (`--background`, `--primary`, …) and expose every Catppuccin color as
 * `--ctp-<name>` (Tailwind classes such as `text-ctp-red`).
 */
export function themeVariables({ flavor, accent }: ThemeChoice): Record<string, string> {
  const c = (name: ColorName) => colorHex(flavor, name);
  const onColor = isDark(flavor) ? c("crust") : c("base");
  const vars: Record<string, string> = {
    "--background": c("base"),
    "--foreground": c("text"),
    "--card": c("mantle"),
    "--card-foreground": c("text"),
    "--popover": c("mantle"),
    "--popover-foreground": c("text"),
    "--primary": c(accent),
    "--primary-foreground": onColor,
    "--secondary": c("surface0"),
    "--secondary-foreground": c("text"),
    "--muted": c("surface0"),
    "--muted-foreground": c("subtext0"),
    "--accent": c("surface1"),
    "--accent-foreground": c("text"),
    "--destructive": c("red"),
    "--border": c("surface0"),
    "--input": c("surface1"),
    "--ring": c(accent),
    "--chart-1": c(accent),
    "--chart-2": c("green"),
    "--chart-3": c("peach"),
    "--chart-4": c("sky"),
    "--chart-5": c("pink"),
    "--sidebar": c("mantle"),
    "--sidebar-foreground": c("text"),
    "--sidebar-primary": c(accent),
    "--sidebar-primary-foreground": onColor,
    "--sidebar-accent": c("surface0"),
    "--sidebar-accent-foreground": c("text"),
    "--sidebar-border": c("surface0"),
    "--sidebar-ring": c(accent),
    "--success": c("green"),
    "--warning": c("yellow"),
    "--info": c("blue"),
  };
  for (const name of COLOR_NAMES) vars[`--ctp-${name}`] = c(name);
  return vars;
}

export function parseThemeChoice(raw: unknown): ThemeChoice {
  if (typeof raw !== "object" || raw === null) return DEFAULT_THEME;
  const { flavor, accent } = raw as Partial<Record<keyof ThemeChoice, unknown>>;
  return {
    flavor: FLAVORS.includes(flavor as FlavorName) ? (flavor as FlavorName) : DEFAULT_THEME.flavor,
    accent: ACCENTS.includes(accent as AccentName) ? (accent as AccentName) : DEFAULT_THEME.accent,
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
export function applyTheme(
  choice: ThemeChoice,
  root: HTMLElement = document.documentElement,
): void {
  for (const [name, value] of Object.entries(themeVariables(choice))) {
    root.style.setProperty(name, value);
  }
  const dark = isDark(choice.flavor);
  root.classList.toggle("dark", dark);
  root.dataset.flavor = choice.flavor;
  root.dataset.accent = choice.accent;
  root.style.colorScheme = dark ? "dark" : "light";
}
