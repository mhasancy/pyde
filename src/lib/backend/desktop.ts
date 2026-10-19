import { getVersion } from "@tauri-apps/api/app";
import { Channel, invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { ask, open, save } from "@tauri-apps/plugin-dialog";
import { openUrl } from "@tauri-apps/plugin-opener";
import type { Backend, FileEntry, LintFact, LocalModelStatus, PythonInfo, RunEvent } from "./types";

const PYTHON_FILES = [{ name: "Python", extensions: ["py", "pyw"] }];

/** Set once the learner has answered the close prompt, so the window may close for real. */
let closing = false;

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

  confirm: (message, title) => ask(message, { title, kind: "warning" }),
  openExternal: (url) => openUrl(url),
  appVersion: () => getVersion(),

  setWindowTitle: (title) => getCurrentWindow().setTitle(title),

  onCloseRequested(handler) {
    return getCurrentWindow().onCloseRequested(async (event) => {
      if (closing) return; // Our own close call: let it through.
      // Hold the close until the handler answers (it may wait for the learner), then close by hand.
      event.preventDefault();
      if (await handler().catch(() => true)) {
        // destroy, not close: with a close-requested listener registered, close() just
        // asks again and Tauri's own wrapper ends the flow with destroy() anyway.
        closing = true;
        await getCurrentWindow().destroy();
      }
    });
  },

  minimizeWindow: () => getCurrentWindow().minimize(),
  showWindow: () => getCurrentWindow().show(),
  toggleMaximizeWindow: () => getCurrentWindow().toggleMaximize(),
  closeWindow: () => getCurrentWindow().close(),

  localModelStatus: () => invoke<LocalModelStatus>("local_model_status"),
  localModelGenerate: (model, prompt) => invoke<string>("local_model_generate", { model, prompt }),
};
