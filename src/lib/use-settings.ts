import { useCallback, useEffect, useState } from "react";
import {
  loadSettings,
  parseSettings,
  saveSettings,
  SETTINGS_STORAGE_KEY,
  type Settings,
} from "./settings";

export function useSettings() {
  const [settings, setSettings] = useState(loadSettings);

  useEffect(() => {
    const receive = (event: StorageEvent) => {
      if (event.key === SETTINGS_STORAGE_KEY || event.key === null) setSettings(loadSettings());
    };
    window.addEventListener("storage", receive);
    return () => window.removeEventListener("storage", receive);
  }, []);

  const updateSettings = useCallback((patch: Partial<Settings>) => {
    setSettings((current) => {
      const next = parseSettings({ ...current, ...patch });
      saveSettings(next);
      return next;
    });
  }, []);

  useEffect(() => {
    document.documentElement.style.fontSize = `${(settings.uiScale / 100) * 16}px`;
  }, [settings.uiScale]);

  return { settings, updateSettings };
}
