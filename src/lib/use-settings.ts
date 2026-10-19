import { useCallback, useEffect, useRef, useState } from "react";
import { backend } from "./backend";
import {
  loadSettings,
  parseSettings,
  saveSettings,
  SETTINGS_STORAGE_KEY,
  type Settings,
} from "./settings";

export function useSettings() {
  const [settings, setSettings] = useState(loadSettings);
  const latest = useRef(settings);

  useEffect(() => {
    const receive = (event: StorageEvent) => {
      if (event.key === SETTINGS_STORAGE_KEY || event.key === null) {
        latest.current = loadSettings();
        setSettings(latest.current);
      }
    };
    window.addEventListener("storage", receive);
    let gone = false;
    let unlisten: (() => void) | undefined;
    void backend
      .onPreferenceChange((change) => {
        if (gone) return;
        if (change.key === "request") {
          void backend
            .publishPreference({ key: "settings", value: loadSettings() })
            .catch(() => {});
        } else if (change.key === "settings") {
          const next = parseSettings(change.value);
          saveSettings(next);
          latest.current = next;
          setSettings(next);
        }
      })
      .then(
        (off) => {
          if (gone) off();
          else unlisten = off;
        },
        () => {},
      );
    return () => {
      gone = true;
      window.removeEventListener("storage", receive);
      unlisten?.();
    };
  }, []);

  const updateSettings = useCallback((patch: Partial<Settings>) => {
    const next = parseSettings({ ...latest.current, ...patch });
    latest.current = next;
    saveSettings(next);
    setSettings(next);
    void backend.publishPreference({ key: "settings", value: next }).catch(() => {});
  }, []);

  useEffect(() => {
    document.documentElement.style.fontSize = `${(settings.uiScale / 100) * 16}px`;
  }, [settings.uiScale]);

  return { settings, updateSettings };
}
