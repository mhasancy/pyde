import { afterEach, beforeEach, expect, it, vi } from "vite-plus/test";

const hooks = vi.hoisted(() => ({
  shown: undefined as unknown,
  effect: undefined as (() => void | (() => void)) | undefined,
}));
vi.mock("react", () => ({
  useState(initial: unknown) {
    if (hooks.shown === undefined) hooks.shown = initial;
    return [
      hooks.shown,
      (value: unknown) => {
        hooks.shown = value;
      },
    ];
  },
  useEffect(effect: () => void | (() => void)) {
    hooks.effect = effect;
  },
}));
import { useExitPresence } from "./use-exit-presence";

beforeEach(() => {
  vi.useFakeTimers();
  hooks.shown = undefined;
  vi.stubGlobal("document", { documentElement: {} });
  vi.stubGlobal("window", { setTimeout, clearTimeout });
  vi.stubGlobal("getComputedStyle", () => ({ getPropertyValue: () => "140ms" }));
});
afterEach(() => {
  vi.useRealTimers();
  vi.unstubAllGlobals();
});

it("keeps the last view until its exit finishes", () => {
  expect(useExitPresence("files")).toBe("files");
  expect(useExitPresence(null)).toBe("files");
  hooks.effect?.();
  vi.advanceTimersByTime(139);
  expect(hooks.shown).toBe("files");
  vi.advanceTimersByTime(1);
  expect(hooks.shown).toBeNull();
});

it("cancels a pending exit when a panel reopens", () => {
  useExitPresence("files");
  useExitPresence(null);
  const cleanup = hooks.effect?.();
  cleanup?.();
  expect(useExitPresence("notes")).toBe("notes");
  vi.runAllTimers();
  expect(hooks.shown).toBe("notes");
});

it("uses the shorter reduced-motion duration from CSS", () => {
  vi.stubGlobal("getComputedStyle", () => ({ getPropertyValue: () => "60ms" }));
  useExitPresence(true);
  useExitPresence(null);
  hooks.effect?.();
  vi.advanceTimersByTime(60);
  expect(hooks.shown).toBeNull();
});
