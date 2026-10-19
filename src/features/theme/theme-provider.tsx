import { useEffect, useMemo, useState, type ReactNode } from "react";
import { ThemeContext } from "./theme-context";
import {
  applyTheme,
  loadThemeChoice,
  resolveTheme,
  saveThemeChoice,
  systemPrefersDark,
  type ThemeChoice,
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
    return () => window.removeEventListener("storage", receive);
  }, []);

  const theme = useMemo(() => resolveTheme(choice, systemDark), [choice, systemDark]);
  useEffect(() => applyTheme(theme), [theme]);

  const value = useMemo(
    () => ({
      theme,
      choice,
      setChoice: (next: ThemeChoice) => {
        saveThemeChoice(next);
        setChoiceState(next);
      },
    }),
    [theme, choice],
  );
  return <ThemeContext value={value}>{children}</ThemeContext>;
}
