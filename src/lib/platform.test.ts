import { describe, expect, it } from "vite-plus/test";
import { shortcutLabel } from "./platform";

describe("shortcutLabel", () => {
  it("uses platform conventions for common commands", () => {
    expect(shortcutLabel("CmdOrCtrl+Shift+Z", true)).toBe("⇧⌘Z");
    expect(shortcutLabel("CmdOrCtrl+Shift+Z", false)).toBe("Ctrl+Shift+Z");
    expect(shortcutLabel("CmdOrCtrl+Alt+S", true)).toBe("⌥⌘S");
    expect(shortcutLabel("CmdOrCtrl+,", true)).toBe("⌘,");
    expect(shortcutLabel("Ctrl+Cmd+F", true)).toBe("⌃⌘F");
    expect(shortcutLabel("F5", true)).toBe("F5");
    expect(shortcutLabel("CmdOrCtrl++", true)).toBe("⌘+");
  });
});
