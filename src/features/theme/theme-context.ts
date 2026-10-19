import { createContext, use } from "react";
import type { Theme, ThemeChoice } from "./themes";

export interface ThemeContextValue {
  /** The colors on screen right now. */
  theme: Theme;
  /** What the learner picked (light / dark / system, dark flavor, accent). */
  choice: ThemeChoice;
  setChoice: (choice: ThemeChoice) => void;
}

export const ThemeContext = createContext<ThemeContextValue | null>(null);

export function useTheme(): ThemeContextValue {
  const value = use(ThemeContext);
  if (!value) throw new Error("useTheme must be used inside <ThemeProvider>");
  return value;
}
