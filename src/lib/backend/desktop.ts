import { getVersion } from "@tauri-apps/api/app";
import { Channel, invoke } from "@tauri-apps/api/core";
import { ask, open, save } from "@tauri-apps/plugin-dialog";
import { openUrl } from "@tauri-apps/plugin-opener";
import type { Backend, LocalModelStatus, PythonInfo, RunEvent } from "./types";

const PYTHON_FILES = [{ name: "Python", extensions: ["py", "pyw"] }];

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

  readTextFile: (path) => invoke<string>("read_text_file", { path }),
  writeTextFile: (path, contents) => invoke("write_text_file", { path, contents }),

  async pickFileToOpen() {
    const picked = await open({ multiple: false, directory: false, filters: PYTHON_FILES });
    return typeof picked === "string" ? picked : null;
  },

  pickFileToSave: (suggestedName) => save({ defaultPath: suggestedName, filters: PYTHON_FILES }),

  confirm: (message, title) => ask(message, { title, kind: "warning" }),
  openExternal: (url) => openUrl(url),
  appVersion: () => getVersion(),

  localModelStatus: () => invoke<LocalModelStatus>("local_model_status"),
  localModelGenerate: (model, prompt) => invoke<string>("local_model_generate", { model, prompt }),
};
