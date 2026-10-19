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
        data: {
          code: null,
          stopped: false,
          durationMs: 0,
          report: null,
          variables: null,
          trace: null,
        },
      });
    });
    return Promise.resolve(1);
  },
  sendInput: () => Promise.resolve(),
  closeInput: () => Promise.resolve(),
  stop: () => Promise.resolve(),
  debugCommand: () => Promise.resolve(),
  lint: () => Promise.resolve([]),
  moduleMembers: () => Promise.resolve([]),
  runInTerminal: () => Promise.reject(new Error(DESKTOP_ONLY)),
  pipList: () => Promise.reject(new Error(DESKTOP_ONLY)),
  pipChange: () => Promise.reject(new Error(DESKTOP_ONLY)),
  openSystemTerminal: () => Promise.reject(new Error(DESKTOP_ONLY)),
  revealAppFolder: () => Promise.reject(new Error(DESKTOP_ONLY)),
  readTextFile: () => Promise.reject(new Error(DESKTOP_ONLY)),
  writeTextFile: () => Promise.reject(new Error(DESKTOP_ONLY)),
  renameFile: () => Promise.reject(new Error(DESKTOP_ONLY)),
  listFiles: () => Promise.reject(new Error(DESKTOP_ONLY)),
  pickFileToOpen: () => Promise.reject(new Error(DESKTOP_ONLY)),
  pickFileToSave: () => Promise.reject(new Error(DESKTOP_ONLY)),
  onOpenFiles: () => Promise.resolve(() => {}),
  confirm: (message) => Promise.resolve(window.confirm(message)),
  openExternal: (url) => {
    window.open(url, "_blank", "noopener,noreferrer");
    return Promise.resolve();
  },
  appVersion: () => Promise.resolve("dev (browser preview)"),
  setAppMenu: () => Promise.resolve(),
  openSettings: () => Promise.resolve(),
  publishPreference: () => Promise.resolve(),
  onPreferenceChange: () => Promise.resolve(() => {}),
  quitApp: () => Promise.resolve(),
  onWindowState: (handler) => {
    const receive = () =>
      handler({ focused: document.hasFocus(), fullscreen: document.fullscreenElement !== null });
    window.addEventListener("focus", receive);
    window.addEventListener("blur", receive);
    document.addEventListener("fullscreenchange", receive);
    receive();
    return Promise.resolve(() => {
      window.removeEventListener("focus", receive);
      window.removeEventListener("blur", receive);
      document.removeEventListener("fullscreenchange", receive);
    });
  },
  setWindowTitle: (title) => {
    document.title = title;
    return Promise.resolve();
  },
  /** Nothing to close here; the desktop window owns this. */
  onCloseRequested: () => Promise.resolve(() => {}),
  minimizeWindow: () => Promise.resolve(),
  showWindow: () => Promise.resolve(),
  toggleMaximizeWindow: () => Promise.resolve(),
  setWindowTheme: () => Promise.resolve(),
  toggleFullscreenWindow: () =>
    document.fullscreenElement
      ? document.exitFullscreen()
      : document.documentElement.requestFullscreen(),
  /** A browser tab is closed by the browser, not by this button. */
  closeWindow: () => Promise.resolve(),
  localModelStatus: () => Promise.resolve({ available: false, models: [], error: DESKTOP_ONLY }),
  localModelGenerate: () => Promise.reject(new Error(DESKTOP_ONLY)),
};
