import type { ErrorReport } from "@/features/assistant/explain/types";

export type StreamName = "stdout" | "stderr" | "system";

/** Events streamed while a program runs. Mirrors `RunEvent` in src-tauri/src/runner.rs. */
export type RunEvent =
  | { event: "started"; data: { runId: number; python: string; cwd: string } }
  | { event: "output"; data: { stream: StreamName; text: string } }
  | {
      event: "exited";
      data: {
        code: number | null;
        stopped: boolean;
        durationMs: number;
        report: ErrorReport | null;
      };
    };

export interface RunRequest {
  /** Saved file to run. */
  path?: string | null;
  /** Source of an unsaved document. */
  code?: string | null;
  /** Name shown in tracebacks for unsaved code. */
  displayName?: string;
  /** Interpreter path from settings; omit to auto-detect. */
  python?: string | null;
}

export interface PythonInfo {
  executable: string;
  version: string;
}

export interface LocalModelStatus {
  available: boolean;
  models: string[];
  error: string | null;
}

/** Everything the UI needs from the desktop side. */
export interface Backend {
  readonly kind: "desktop" | "browser";
  detectPython(preferred?: string | null): Promise<PythonInfo>;
  /** Starts a program; resolves with its run id once the process is running. */
  run(request: RunRequest, onEvent: (event: RunEvent) => void): Promise<number>;
  sendInput(runId: number, text: string): Promise<void>;
  closeInput(runId: number): Promise<void>;
  stop(runId: number): Promise<void>;
  readTextFile(path: string): Promise<string>;
  writeTextFile(path: string, contents: string): Promise<void>;
  /** Native "Open" dialog. Resolves null when cancelled. */
  pickFileToOpen(): Promise<string | null>;
  /** Native "Save as" dialog. Resolves null when cancelled. */
  pickFileToSave(suggestedName: string): Promise<string | null>;
  /** Native yes/no question, e.g. "Discard unsaved changes?". */
  confirm(message: string, title: string): Promise<boolean>;
  openExternal(url: string): Promise<void>;
  appVersion(): Promise<string>;
  localModelStatus(): Promise<LocalModelStatus>;
  localModelGenerate(model: string, prompt: string): Promise<string>;
}
