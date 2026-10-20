import { getVersion } from "@tauri-apps/api/app";
import { Channel, invoke } from "@tauri-apps/api/core";
import { emit, listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { open, save } from "@tauri-apps/plugin-dialog";
import { openUrl } from "@tauri-apps/plugin-opener";
import type {
  Backend,
  FileEntry,
  LintFact,
  LocalModelStatus,
  PreferenceChange,
  PythonInfo,
  RunEvent,
} from "./types";
import { setAppMenu } from "./desktop-menu";
import { IS_MAC } from "../platform";

const PYTHON_FILES = [{ name: "Python", extensions: ["py", "pyw"] }];

/** Set once the learner has answered the close prompt, so the window may close for real. */
let closing = false;
let closePending = false;

/** Backend implemented by the Tauri commands in src-tauri/src. */
export const desktopBackend: Backend = {
  kind: "desktop",

  detectPython: (preferred) =>
    invoke<PythonInfo>("detect_python", { preferred: preferred ?? null }),

  run(request, onEvent) {
    const channel = new Channel<RunEvent>();
    channel.onmessage = onEvent;
    return invoke<number>("run_program", { request, onEvent: channel });
  },

  sendInput: (runId, text) => invoke("send_input", { runId, text }),
  closeInput: (runId) => invoke("close_input", { runId }),
  stop: (runId) => invoke("stop_program", { runId }),
  debugCommand: (runId, action, line) =>
    invoke("debug_command", { runId, command: { action, line: line ?? null } }),
  lint: (code, python) =>
    invoke<LintFact[]>("python_tool_request", {
      python: python ?? null,
      request: { kind: "lint", code },
    }),
  moduleMembers: (module, python) =>
    invoke<string[]>("python_tool_request", {
      python: python ?? null,
      request: { kind: "members", module },
    }),
  runInTerminal: (script, python) => invoke("run_in_terminal", { script, python: python ?? null }),
  pipList: (python) => invoke("pip_list", { python: python ?? null }),
  pipChange: (action, pkg, python) =>
    invoke("pip_change", { action, package: pkg, python: python ?? null }),
  openSystemTerminal: () => invoke("open_system_terminal"),
  revealAppFolder: () => invoke("reveal_app_folder"),

  readTextFile: (path) => invoke<string>("read_text_file", { path }),
  writeTextFile: (path, contents) => invoke("write_text_file", { path, contents }),
  renameFile: (path, newPath) => invoke("rename_file", { old: path, new: newPath }),
  listFiles: (dir) => invoke<FileEntry[]>("list_files", { dir }),

  async pickFileToOpen() {
    const picked = await open({ multiple: false, directory: false, filters: PYTHON_FILES });
    return typeof picked === "string" ? picked : null;
  },

  async pickExecutable() {
    const picked = await open({ multiple: false, directory: false });
    return typeof picked === "string" ? picked : null;
  },

  pickFileToSave: (suggestedName) => save({ defaultPath: suggestedName, filters: PYTHON_FILES }),

  async onOpenFiles(handler) {
    const receive = async () => handler(await invoke<string[]>("take_open_files"));
    const unlisten = await listen("pyde:open-files", () => void receive());
    try {
      await receive();
      return unlisten;
    } catch (error) {
      unlisten();
      throw error;
    }
  },

  openExternal: (url) => openUrl(url),
  appVersion: () => getVersion(),
  setAppMenu,
  openSettings: () => invoke("open_settings"),
  publishPreference: (change) => emit("pyde:preference-changed", change),
  async onPreferenceChange(handler) {
    const label = getCurrentWindow().label;
    const off = await listen<PreferenceChange>("pyde:preference-changed", ({ payload }) => {
      if (payload.key !== "request" || label === "main") handler(payload);
    });
    try {
      if (label === "settings") await emit("pyde:preference-changed", { key: "request" });
      return off;
    } catch (error) {
      off();
      throw error;
    }
  },
  quitApp: () => invoke("request_app_quit"),
  async onWindowState(handler) {
    const window = getCurrentWindow();
    let revision = 0;
    let active = true;
    const refresh = async () => {
      const current = ++revision;
      const [focused, fullscreen] = await Promise.all([window.isFocused(), window.isFullscreen()]);
      if (active && current === revision) handler({ focused, fullscreen });
    };
    const passiveRefresh = () => void refresh().catch(() => {});
    const unlistenFocus = await window.onFocusChanged(passiveRefresh);
    let unlistenResize: (() => void) | undefined;
    try {
      unlistenResize = await window.onResized(passiveRefresh);
      await refresh();
      return () => {
        active = false;
        unlistenFocus();
        unlistenResize?.();
      };
    } catch (error) {
      active = false;
      unlistenFocus();
      unlistenResize?.();
      throw error;
    }
  },

  setWindowTitle: (title) => getCurrentWindow().setTitle(title),

  async onCloseRequested(handler) {
    const window = getCurrentWindow();
    const check = async (quit: boolean) => {
      if (closePending || closing) return;
      closePending = true;
      try {
        if (!(await handler().catch(() => false))) return;
        if (quit || !IS_MAC) {
          closing = true;
          try {
            await invoke("finish_app_quit");
          } catch (error) {
            closing = false;
            throw error;
          }
        } else {
          await invoke("hide_main_window");
        }
      } finally {
        closePending = false;
      }
    };
    const unlistenClose = await window.onCloseRequested(async (event) => {
      if (closing) return;
      event.preventDefault();
      await check(false);
    });
    try {
      const unlistenQuit = await listen("pyde:quit-requested", () => void check(true));
      return () => {
        unlistenClose();
        unlistenQuit();
      };
    } catch (error) {
      unlistenClose();
      throw error;
    }
  },

  minimizeWindow: () => getCurrentWindow().minimize(),
  showWindow: () => getCurrentWindow().show(),
  toggleMaximizeWindow: () => getCurrentWindow().toggleMaximize(),
  toggleFullscreenWindow: async () => {
    const window = getCurrentWindow();
    await window.setFullscreen(!(await window.isFullscreen()));
  },
  closeWindow: () => getCurrentWindow().close(),
  setWindowTheme: (theme) => getCurrentWindow().setTheme(theme),

  localModelStatus: () => invoke<LocalModelStatus>("local_model_status"),
  localModelGenerate: (model, prompt) => invoke<string>("local_model_generate", { model, prompt }),
};
