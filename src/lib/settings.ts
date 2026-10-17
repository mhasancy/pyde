/**
 * Learner preferences. Stored in localStorage for now; moving to
 * @tauri-apps/plugin-store is tracked in docs/TASKS.md.
 */
export interface Settings {
  fontSize: number;
  /** Interpreter path; empty means auto-detect. */
  pythonPath: string;
  /** Ollama model used by "Ask the local tutor"; empty means not chosen yet. */
  localModel: string;
}

export const DEFAULT_SETTINGS: Settings = { fontSize: 15, pythonPath: "", localModel: "" };
export const FONT_SIZES = { min: 11, max: 28 } as const;

const STORAGE_KEY = "pyde.settings";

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
    pythonPath:
      typeof value.pythonPath === "string" ? value.pythonPath : DEFAULT_SETTINGS.pythonPath,
    localModel:
      typeof value.localModel === "string" ? value.localModel : DEFAULT_SETTINGS.localModel,
  };
}

export function loadSettings(): Settings {
  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    return raw ? parseSettings(JSON.parse(raw)) : DEFAULT_SETTINGS;
  } catch {
    return DEFAULT_SETTINGS;
  }
}

export function saveSettings(settings: Settings): void {
  try {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(settings));
  } catch {
    // Not fatal: settings still apply for this session.
  }
}
