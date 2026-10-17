import type { Backend } from "./types";

const DESKTOP_ONLY = "This needs the desktop app. Start it with `pnpm app:dev`.";

/**
 * Stand-in used when the UI is opened in a normal browser (`pnpm dev`), so the
 * layout and themes can be worked on without Rust. Python cannot run here.
 */
export const browserBackend: Backend = {
  kind: "browser",
  detectPython: () => Promise.reject(new Error(DESKTOP_ONLY)),
  run(_request, onEvent) {
    queueMicrotask(() => {
      onEvent({ event: "started", data: { runId: 1, python: "browser preview", cwd: "" } });
      onEvent({
        event: "output",
        data: {
          stream: "system",
          text: `Python can't run in the browser preview. ${DESKTOP_ONLY}\n`,
        },
      });
      onEvent({
        event: "exited",
        data: { code: null, stopped: false, durationMs: 0, report: null },
      });
    });
    return Promise.resolve(1);
  },
  sendInput: () => Promise.resolve(),
  closeInput: () => Promise.resolve(),
  stop: () => Promise.resolve(),
  readTextFile: () => Promise.reject(new Error(DESKTOP_ONLY)),
  writeTextFile: () => Promise.reject(new Error(DESKTOP_ONLY)),
  pickFileToOpen: () => Promise.reject(new Error(DESKTOP_ONLY)),
  pickFileToSave: () => Promise.reject(new Error(DESKTOP_ONLY)),
  confirm: (message) => Promise.resolve(window.confirm(message)),
  openExternal: (url) => {
    window.open(url, "_blank", "noopener,noreferrer");
    return Promise.resolve();
  },
  appVersion: () => Promise.resolve("dev (browser preview)"),
  localModelStatus: () => Promise.resolve({ available: false, models: [], error: DESKTOP_ONLY }),
  localModelGenerate: () => Promise.reject(new Error(DESKTOP_ONLY)),
};
