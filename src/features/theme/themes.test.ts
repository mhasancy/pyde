import { describe, expect, it } from "vite-plus/test";
import {
  ACCENTS,
  DEFAULT_THEME,
  FLAVORS,
  isDark,
  parseThemeChoice,
  resolveTheme,
  themeVariables,
} from "./themes";

describe("themeVariables", () => {
  it("covers every flavor and accent combination", () => {
    for (const flavor of FLAVORS) {
      for (const accent of ACCENTS) {
        const vars = themeVariables({ flavor, accent });
        expect(vars["--primary"]).toMatch(/^#[0-9a-f]{6}$/i);
        expect(vars["--primary"]).toBe(vars[`--ctp-${accent}`]);
      }
    }
  });

  it("uses Catppuccin Mocha base colors", () => {
    const vars = themeVariables({ flavor: "mocha", accent: "mauve" });
    expect(vars["--background"]).toBe("#1e1e2e");
    expect(vars["--foreground"]).toBe("#cdd6f4");
    expect(vars["--primary"]).toBe("#cba6f7");
  });

  it("puts dark text on accents in dark flavors and light text in Latte", () => {
    expect(themeVariables({ flavor: "mocha", accent: "blue" })["--primary-foreground"]).toBe(
      "#11111b",
    );
    expect(themeVariables({ flavor: "latte", accent: "blue" })["--primary-foreground"]).toBe(
      "#eff1f5",
    );
  });

  it("knows which flavors are dark", () => {
    expect(FLAVORS.map(isDark)).toEqual([false, true, true, true]);
  });
});

describe("parseThemeChoice", () => {
  it("accepts valid choices", () => {
    expect(parseThemeChoice({ mode: "dark", dark: "frappe", accent: "teal" })).toEqual({
      mode: "dark",
      dark: "frappe",
      accent: "teal",
    });
  });

  it("reads the older one-flavor saves", () => {
    expect(parseThemeChoice({ flavor: "latte", accent: "teal" })).toEqual({
      mode: "light",
      dark: "mocha",
      accent: "teal",
    });
    expect(parseThemeChoice({ flavor: "frappe", accent: "blue" })).toEqual({
      mode: "dark",
      dark: "frappe",
      accent: "blue",
    });
  });

  it("falls back to the default for unknown values", () => {
    expect(parseThemeChoice(null)).toEqual(DEFAULT_THEME);
    expect(parseThemeChoice({ mode: "sepia", dark: "latte", accent: 42 })).toEqual(DEFAULT_THEME);
  });
});

describe("resolveTheme", () => {
  it("is Latte in light mode and the dark flavor in dark mode", () => {
    const choice = { mode: "light", dark: "macchiato", accent: "red" } as const;
    expect(resolveTheme(choice, true)).toEqual({ flavor: "latte", accent: "red" });
    expect(resolveTheme({ ...choice, mode: "dark" }, false).flavor).toBe("macchiato");
  });

  it("follows the computer in system mode", () => {
    const choice = { mode: "system", dark: "mocha", accent: "red" } as const;
    expect(resolveTheme(choice, true).flavor).toBe("mocha");
    expect(resolveTheme(choice, false).flavor).toBe("latte");
  });
});
