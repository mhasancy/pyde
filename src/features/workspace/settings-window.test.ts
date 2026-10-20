import { afterEach, expect, it, vi } from "vite-plus/test";
import { DEFAULT_SETTINGS } from "@/lib/settings";

const effects = vi.hoisted(() => [] as (() => void | (() => void))[]);
const closeWindow = vi.hoisted(() => vi.fn());
vi.mock("react", async (original) => ({
  ...(await original<typeof import("react")>()),
  useEffect: (effect: () => void | (() => void)) => effects.push(effect),
  useState: () => [null, vi.fn()],
}));
vi.mock("@/lib/use-settings", () => ({
  useSettings: () => ({ settings: DEFAULT_SETTINGS, updateSettings: vi.fn() }),
}));
vi.mock("@/lib/backend", () => ({
  backend: { detectPython: vi.fn().mockResolvedValue({ version: "3.14" }), closeWindow },
}));

import { SettingsWindow } from "./settings-window";

afterEach(() => {
  effects.length = 0;
  vi.unstubAllGlobals();
  vi.clearAllMocks();
});

it("lets a menu consume Escape while unhandled Escape and Ctrl+W close Settings", () => {
  const target = new EventTarget();
  vi.stubGlobal("window", target);
  SettingsWindow();
  const cleanups = effects.map((effect) => effect());
  const escape = () => Object.assign(new Event("keydown", { cancelable: true }), { key: "Escape" });
  const menuEscape = escape();
  menuEscape.preventDefault();
  target.dispatchEvent(menuEscape);
  expect(closeWindow).not.toHaveBeenCalled();
  target.dispatchEvent(escape());
  target.dispatchEvent(
    Object.assign(new Event("keydown", { cancelable: true }), { key: "w", ctrlKey: true }),
  );
  expect(closeWindow).toHaveBeenCalledTimes(2);
  cleanups.forEach((cleanup) => cleanup?.());
  target.dispatchEvent(escape());
  expect(closeWindow).toHaveBeenCalledTimes(2);
});
