import { describe, expect, it } from "vite-plus/test";
import { DEFAULT_SETTINGS, parseSettings } from "./settings";

describe("parseSettings", () => {
  it("returns defaults for missing or invalid data", () => {
    expect(parseSettings(null)).toEqual(DEFAULT_SETTINGS);
    expect(parseSettings({ fontSize: "big", pythonPath: 3 })).toEqual(DEFAULT_SETTINGS);
  });

  it("clamps the font size", () => {
    expect(parseSettings({ fontSize: 4 }).fontSize).toBe(11);
    expect(parseSettings({ fontSize: 99 }).fontSize).toBe(28);
    expect(parseSettings({ fontSize: 16.4 }).fontSize).toBe(16);
  });

  it("keeps valid values", () => {
    expect(
      parseSettings({ fontSize: 18, pythonPath: "/usr/bin/python3", localModel: "qwen" }),
    ).toEqual({
      fontSize: 18,
      uiScale: 100,
      pythonPath: "/usr/bin/python3",
      localModel: "qwen",
      tabSize: 4,
      liveCheck: true,
    });
    expect(parseSettings({ tabSize: 2, liveCheck: false })).toMatchObject({
      tabSize: 2,
      liveCheck: false,
    });
    expect(parseSettings({ tabSize: 3 }).tabSize).toBe(4);
  });

  it("keeps supported interface scales and rejects corrupt values", () => {
    expect(parseSettings({ uiScale: 200 }).uiScale).toBe(200);
    expect(parseSettings({ uiScale: 125 }).uiScale).toBe(125);
    expect(parseSettings({ uiScale: "200" }).uiScale).toBe(100);
    expect(parseSettings({ uiScale: -1 }).uiScale).toBe(100);
  });
});
