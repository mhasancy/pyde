/**
 * Learner preferences. Stored in localStorage for now; moving to
 * @tauri-apps/plugin-store is tracked in docs/TASKS.md.
 */
export interface Settings {
  fontSize: number;
  uiScale: number;
  /** Interpreter path; empty means auto-detect. */
  pythonPath: string;
  /** Ollama model used by "Ask the local tutor"; empty means not chosen yet. */
  localModel: string;
  /** Spaces per indent level in the editor. */
  tabSize: number;
  /** Underline mistakes while typing (a quick check by local Python; nothing leaves the computer). */
  liveCheck: boolean;
}

export const DEFAULT_SETTINGS: Settings = {
  fontSize: 15,
  uiScale: 100,
  pythonPath: "",
  localModel: "",
  tabSize: 4,
  liveCheck: true,
};
export const TAB_SIZES = [2, 4, 8] as const;
export const FONT_SIZES = { min: 11, max: 28 } as const;
export const UI_SCALES = [100, 125, 150, 175, 200] as const;

export const SETTINGS_STORAGE_KEY = "pyde.settings";

export function parseSettings(raw: unknown): Settings {
  const value =
    typeof raw === "object" && raw !== null
      ? (raw as Partial<Record<keyof Settings, unknown>>)
      : {};
  const fontSize = Number(value.fontSize);
  return {
    fontSize: Number.isFinite(fontSize)
      ? Math.min(FONT_SIZES.max, Math.max(FONT_SIZES.min, Math.round(fontSize)))
      : DEFAULT_SETTINGS.fontSize,
    uiScale: (UI_SCALES as readonly unknown[]).includes(value.uiScale)
      ? (value.uiScale as number)
      : DEFAULT_SETTINGS.uiScale,
    pythonPath:
      typeof value.pythonPath === "string" ? value.pythonPath : DEFAULT_SETTINGS.pythonPath,
    localModel:
      typeof value.localModel === "string" ? value.localModel : DEFAULT_SETTINGS.localModel,
    tabSize: (TAB_SIZES as readonly unknown[]).includes(value.tabSize)
      ? (value.tabSize as number)
      : DEFAULT_SETTINGS.tabSize,
    liveCheck: typeof value.liveCheck === "boolean" ? value.liveCheck : DEFAULT_SETTINGS.liveCheck,
  };
}

export function loadSettings(): Settings {
  try {
    const raw = localStorage.getItem(SETTINGS_STORAGE_KEY);
    return raw ? parseSettings(JSON.parse(raw)) : DEFAULT_SETTINGS;
  } catch {
    return DEFAULT_SETTINGS;
  }
}

export function saveSettings(settings: Settings): void {
  try {
    localStorage.setItem(SETTINGS_STORAGE_KEY, JSON.stringify(settings));
  } catch {
    // Not fatal: settings still apply for this session.
  }
}
