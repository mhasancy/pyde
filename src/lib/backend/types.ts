import type { ErrorReport, FrameInfo, ValueInfo } from "@/features/assistant/explain/types";

export type StreamName = "stdout" | "stderr" | "system";

/** How the Run menu wants the program traced: stepping, module lines only, or a value log. */
export type DebugMode = "nice" | "fast" | "trace";

/** One debugger stop, sent while the runner waits at a pause point.
 *  Mirrors the payloads of `Debugger` in python/pyde_runner.py. */
export type DebugEvent =
  | {
      kind: "paused";
      /** 1-based line the program is waiting on. */
      line: number;
      /** Innermost first; `isUser` marks frames from the learner's file. */
      frames: FrameInfo[];
      locals: ValueInfo[];
      /** Values of the names on the current line. */
      values: ValueInfo[];
      /** Thonny-style evaluation of the current line, one innermost part at a time. */
      steps?: string[];
    }
  | { kind: "error"; message: string };

/** One recorded line of the Bird's eye trace (`trace.json`). */
export interface TraceLine {
  line: number;
  values: ValueInfo[];
}

/** Events streamed while a program runs. Mirrors `RunEvent` in src-tauri/src/runner.rs. */
export type RunEvent =
  | { event: "started"; data: { runId: number; python: string; cwd: string } }
  | { event: "output"; data: { stream: StreamName; text: string } }
  | { event: "debug"; data: DebugEvent }
  | {
      event: "exited";
      data: {
        code: number | null;
        stopped: boolean;
        durationMs: number;
        report: ErrorReport | null;
        /** Top-level values from the runner's `variables.json`, for the Variables view. */
        variables: { variables: ValueInfo[] } | null;
        /** Per-line value log from the runner's `trace.json`, for the Bird's eye view. */
        trace: { lines: TraceLine[]; skipped: boolean } | null;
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
  /** Words for the program's `sys.argv` ("Program arguments"). */
  args?: string[] | null;
  /** `nice`/`fast` step in the debugger, `trace` records a value log, omit for a plain run. */
  debug?: DebugMode | null;
  /** The Shell tab: run the code, then keep an interactive prompt on its names. */
  repl?: boolean;
}

/** Facts from the live check (`pyde_runner.py --tool`); the words are made in the editor. */
export type LintFact =
  | {
      kind: "syntax";
      line: number;
      column: number;
      endLine: number | null;
      endColumn: number | null;
      message: string;
    }
  | {
      kind: "undefined";
      name: string;
      suggestion: string | null;
      line: number;
      column: number;
      endLine: number | null;
      endColumn: number | null;
    };

/** One entry of the Files view. */
export interface FileEntry {
  name: string;
  isDir: boolean;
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

/** One installed pip package, for the Tools menu's "Manage packages…". */
export interface PackageInfo {
  name: string;
  version: string;
}

/** Everything the UI needs from the desktop side. */
export interface AppMenuItem {
  id: string;
  text: string;
  shortcut?: string;
  enabled?: boolean;
  checked?: boolean;
  items?: (AppMenuItem | null)[];
}

export interface AppMenu {
  text: string;
  items: (AppMenuItem | null)[];
}

export interface WindowState {
  focused: boolean;
  fullscreen: boolean;
}

export type PreferenceChange = { key: "settings" | "theme"; value: unknown } | { key: "request" };

export interface Backend {
  readonly kind: "desktop" | "browser";
  detectPython(preferred?: string | null): Promise<PythonInfo>;
  /** Starts a program; resolves with its run id once the process is running. */
  run(request: RunRequest, onEvent: (event: RunEvent) => void): Promise<number>;
  sendInput(runId: number, text: string): Promise<void>;
  closeInput(runId: number): Promise<void>;
  stop(runId: number): Promise<void>;
  /** Tells the paused program to continue: "over", "into", "out", "resume" or a line for "run_to". */
  debugCommand(runId: number, action: string, line?: number): Promise<void>;
  /** Live check of unsaved code: parsed by the learner's Python, never run. */
  lint(code: string, python?: string | null): Promise<LintFact[]>;
  /** Public names of a standard-library module, for `math.` completions. */
  moduleMembers(module: string, python?: string | null): Promise<string[]>;
  /** Runs a saved file in its own terminal window, outside PyDE. */
  runInTerminal(script: string, python?: string | null): Promise<void>;
  /** Installed pip packages of the interpreter (Tools > Manage packages…). */
  pipList(python?: string | null): Promise<PackageInfo[]>;
  /** Installs or uninstalls a package with pip, in its own terminal window. */
  pipChange(action: "install" | "uninstall", pkg: string, python?: string | null): Promise<void>;
  /** Opens the operating system's shell in a terminal window (Tools > Open system shell…). */
  openSystemTerminal(): Promise<void>;
  /** Shows the folder PyDE is installed in (Tools > Open PyDE program folder…). */
  revealAppFolder(): Promise<void>;
  readTextFile(path: string): Promise<string>;
  writeTextFile(path: string, contents: string): Promise<void>;
  /** Moves a saved file to a new path ("Move / rename…"). */
  renameFile(path: string, newPath: string): Promise<void>;
  /** The entries of a folder, folders first (Files view). */
  listFiles(dir: string): Promise<FileEntry[]>;
  /** Native "Open" dialog. Resolves null when cancelled. */
  pickFileToOpen(): Promise<string | null>;
  /** Native dialog for any file (a Python executable). Resolves null when cancelled. */
  pickExecutable(): Promise<string | null>;
  /** Native "Save as" dialog. Resolves null when cancelled. */
  pickFileToSave(suggestedName: string): Promise<string | null>;
  /** Files opened with PyDE from the operating system, including those received before startup. */
  onOpenFiles(handler: (paths: string[]) => Promise<void>): Promise<() => void>;
  /** Native yes/no question, e.g. "Discard unsaved changes?". */
  openExternal(url: string): Promise<void>;
  appVersion(): Promise<string>;
  setAppMenu(menus: AppMenu[], onAction: (id: string) => void): Promise<void>;
  openSettings(): Promise<void>;
  publishPreference(change: PreferenceChange): Promise<void>;
  onPreferenceChange(handler: (change: PreferenceChange) => void): Promise<() => void>;
  quitApp(): Promise<void>;
  onWindowState(handler: (state: WindowState) => void): Promise<() => void>;
  /** Title of the OS window, e.g. "PyDE - hello.py". The full path is shown in the status bar. */
  setWindowTitle(title: string): Promise<void>;
  /**
   * Runs when the learner clicks the window's close button. Resolves true to let the window
   * close, false to keep it open. The resolved function stops listening.
   */
  onCloseRequested(handler: () => Promise<boolean>): Promise<() => void>;
  /** Title-bar controls, drawn by the UI because the window has no OS decorations. */
  minimizeWindow(): Promise<void>;
  /** The window starts hidden; the UI shows it after its first paint (no flash of wrong colors). */
  showWindow(): Promise<void>;
  toggleMaximizeWindow(): Promise<void>;
  toggleFullscreenWindow(): Promise<void>;
  setWindowTheme(theme: "light" | "dark" | null): Promise<void>;
  /** Asks to close, so the unsaved-changes guard still runs. */
  closeWindow(): Promise<void>;
  localModelStatus(): Promise<LocalModelStatus>;
  localModelGenerate(model: string, prompt: string): Promise<string>;
}
