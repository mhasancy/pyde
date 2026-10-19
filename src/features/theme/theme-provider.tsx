import { useEffect, useMemo, useState, type ReactNode } from "react";
import { ThemeContext } from "./theme-context";
import { backend } from "@/lib/backend";
import {
  applyTheme,
  loadThemeChoice,
  resolveTheme,
  saveThemeChoice,
  systemPrefersDark,
  type ThemeChoice,
  isDark,
  parseThemeChoice,
} from "./themes";

export function ThemeProvider({ children }: { children: ReactNode }) {
  const [choice, setChoiceState] = useState<ThemeChoice>(loadThemeChoice);
  const [systemDark, setSystemDark] = useState(systemPrefersDark);

  // "System" follows the OS live, like VS Code.
  useEffect(() => {
    if (typeof matchMedia !== "function") return;
    const query = matchMedia("(prefers-color-scheme: dark)");
    const onChange = () => setSystemDark(query.matches);
    query.addEventListener("change", onChange);
    return () => query.removeEventListener("change", onChange);
  }, []);

  useEffect(() => {
    const receive = (event: StorageEvent) => {
      if (event.key === "pyde.theme" || event.key === null) setChoiceState(loadThemeChoice());
    };
    window.addEventListener("storage", receive);
    let gone = false;
    let unlisten: (() => void) | undefined;
    void backend
      .onPreferenceChange((change) => {
        if (gone) return;
        if (change.key === "request") {
          void backend
            .publishPreference({ key: "theme", value: loadThemeChoice() })
            .catch(() => {});
        } else if (change.key === "theme") {
          const next = parseThemeChoice(change.value);
          saveThemeChoice(next);
          setChoiceState(next);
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

  const theme = useMemo(() => resolveTheme(choice, systemDark), [choice, systemDark]);
  useEffect(() => {
    applyTheme(theme);
    void backend
      .setWindowTheme(choice.mode === "system" ? null : isDark(theme.flavor) ? "dark" : "light")
      .catch(() => {});
  }, [theme, choice.mode]);

  const value = useMemo(
    () => ({
      theme,
      choice,
      setChoice: (next: ThemeChoice) => {
        saveThemeChoice(next);
        setChoiceState(next);
        void backend.publishPreference({ key: "theme", value: next }).catch(() => {});
      },
    }),
    [theme, choice],
  );
  return <ThemeContext value={value}>{children}</ThemeContext>;
}
