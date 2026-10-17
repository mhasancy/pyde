import { useCallback, useMemo, useState, type ReactNode } from "react";
import { ThemeContext } from "./theme-context";
import { applyTheme, loadThemeChoice, saveThemeChoice, type ThemeChoice } from "./themes";

export function ThemeProvider({ children }: { children: ReactNode }) {
  const [theme, setThemeState] = useState<ThemeChoice>(loadThemeChoice);

  const setTheme = useCallback((choice: ThemeChoice) => {
    applyTheme(choice);
    saveThemeChoice(choice);
    setThemeState(choice);
  }, []);

  const value = useMemo(() => ({ theme, setTheme }), [theme, setTheme]);
  return <ThemeContext value={value}>{children}</ThemeContext>;
}
