import { describe, expect, it } from "vite-plus/test";
import {
  ACCENTS,
  contrastRatio,
  DEFAULT_THEME,
  FLAVORS,
  isDark,
  parseThemeChoice,
  resolveTheme,
  themeVariables,
  readableHex,
  colorHex,
  accentHex,
} from "./themes";

describe("themeVariables", () => {
  it("starts with neutral macOS surfaces while keeping saved theme choices", () => {
    expect(DEFAULT_THEME).toEqual({
      mode: "system",
      light: "macos-light",
      dark: "macos-dark",
      accent: "blue",
    });
    const light = themeVariables({ flavor: "macos-light", accent: "blue" });
    const dark = themeVariables({ flavor: "macos-dark", accent: "blue" });
    expect([light["--background"], light["--foreground"]]).toEqual(["#ffffff", "#1d1d1f"]);
    expect([dark["--background"], dark["--foreground"]]).toEqual(["#1e1e1e", "#f5f5f7"]);
    expect(parseThemeChoice({ light: "pylabs-light", dark: "mocha", accent: "teal" })).toEqual({
      mode: "system",
      light: "pylabs-light",
      dark: "mocha",
      accent: "teal",
    });
  });
  it("keeps selected view labels readable on their highlight", () => {
    for (const flavor of FLAVORS) {
      for (const accent of ACCENTS) {
        const vars = themeVariables({ flavor, accent });
        expect(
          contrastRatio(vars["--primary"]!, vars["--accent"]!),
          `${flavor}/${accent}`,
        ).toBeGreaterThanOrEqual(4.5);
      }
    }
  });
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
    expect(colorHex("mocha", "mauve")).toBe("#cba6f7");
  });

  it("swaps PyLabs surfaces into Latte/Mocha", () => {
    const light = themeVariables({ flavor: "pylabs-light", accent: "pylabs" });
    const dark = themeVariables({ flavor: "pylabs-dark", accent: "pylabs" });
    expect([light["--background"], light["--border"], light["--foreground"]]).toEqual([
      "#f8fafc",
      "#e2e8f0",
      "#0f172a",
    ]);
    expect([dark["--background"], dark["--foreground"], dark["--ctp-green"]]).toEqual([
      "#05050a",
      "#f4f4f5",
      "#a6e3a1",
    ]);
  });

  it("uses the PyLabs brand teal for the PyLabs accent", () => {
    expect(accentHex("latte", "pylabs")).toBe("#0b6a83");
    expect(themeVariables({ flavor: "mocha", accent: "pylabs" })["--primary"]).toBe("#22d3ee");
    expect(parseThemeChoice({ accent: "pylabs" }).accent).toBe("pylabs");
  });

  it("puts readable text on accents in light and dark flavors", () => {
    expect(themeVariables({ flavor: "mocha", accent: "blue" })["--primary-foreground"]).toBe(
      "#11111b",
    );
    expect(themeVariables({ flavor: "latte", accent: "blue" })["--primary-foreground"]).toBe(
      "#ffffff",
    );
  });

  it("keeps controls, secondary text, and syntax readable in every theme", () => {
    expect(contrastRatio("#000000", "#ffffff")).toBe(21);
    expect(contrastRatio("#777777", "#ffffff")).toBeCloseTo(4.478, 3);
    for (const flavor of FLAVORS) {
      for (const accent of ACCENTS) {
        const vars = themeVariables({ flavor, accent });
        expect(
          contrastRatio(vars["--primary"]!, vars["--primary-foreground"]!),
        ).toBeGreaterThanOrEqual(4.5);
        for (const surface of [
          "--background",
          "--card",
          "--muted",
          "--control",
          "--settings-background",
          "--settings-group",
        ]) {
          expect(contrastRatio(vars["--foreground"]!, vars[surface]!)).toBeGreaterThanOrEqual(4.5);
          for (const text of [
            "--primary",
            "--muted-foreground",
            "--destructive",
            "--ctp-green",
            "--ctp-yellow",
          ]) {
            expect(contrastRatio(vars[text]!, vars[surface]!)).toBeGreaterThanOrEqual(4.5);
          }
        }
        expect(
          contrastRatio(readableHex(flavor, colorHex(flavor, "overlay2")), vars["--background"]!),
        ).toBeGreaterThanOrEqual(4.5);
      }
    }
  });

  it("knows which flavors are dark", () => {
    expect(FLAVORS.map(isDark)).toEqual([false, false, false, true, true, true, true, true]);
  });

  it("keeps Run and Stop labels readable when hovered and pressed", () => {
    const composite = (foreground: string, background: string, alpha: number) =>
      `#${[1, 3, 5]
        .map((start) =>
          Math.round(
            Number.parseInt(foreground.slice(start, start + 2), 16) * alpha +
              Number.parseInt(background.slice(start, start + 2), 16) * (1 - alpha),
          )
            .toString(16)
            .padStart(2, "0"),
        )
        .join("")}`;
    for (const flavor of FLAVORS) {
      for (const accent of ACCENTS) {
        const vars = themeVariables({ flavor, accent });
        for (const role of ["primary", "destructive"]) {
          for (const alpha of [1, 0.9]) {
            const background = composite(vars[`--${role}`]!, vars["--card"]!, alpha);
            expect(
              contrastRatio(vars[`--${role}-foreground`]!, background),
              `${flavor}/${accent}/${role}/${alpha}`,
            ).toBeGreaterThanOrEqual(4.5);
          }
        }
      }
    }
  });
});

describe("parseThemeChoice", () => {
  it("accepts valid choices", () => {
    expect(
      parseThemeChoice({ mode: "dark", light: "latte", dark: "frappe", accent: "teal" }),
    ).toEqual({
      mode: "dark",
      light: "latte",
      dark: "frappe",
      accent: "teal",
    });
  });

  it("reads the older one-flavor saves", () => {
    expect(parseThemeChoice({ flavor: "latte", accent: "teal" })).toEqual({
      mode: "light",
      light: "latte",
      dark: "macos-dark",
      accent: "teal",
    });
    expect(parseThemeChoice({ flavor: "frappe", accent: "blue" })).toEqual({
      mode: "dark",
      light: "macos-light",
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
  it("is the light flavor in light mode and the dark flavor in dark mode", () => {
    const choice = { mode: "light", light: "latte", dark: "macchiato", accent: "red" } as const;
    expect(resolveTheme(choice, true)).toEqual({ flavor: "latte", accent: "red" });
    expect(resolveTheme({ ...choice, mode: "dark" }, false).flavor).toBe("macchiato");
  });

  it("follows the computer in system mode", () => {
    const choice = { mode: "system", light: "latte", dark: "mocha", accent: "red" } as const;
    expect(resolveTheme(choice, true).flavor).toBe("mocha");
    expect(resolveTheme(choice, false).flavor).toBe("latte");
  });
});
