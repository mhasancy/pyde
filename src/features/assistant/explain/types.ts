/**
 * Error report written by python/pyde_runner.py. Keep in sync with
 * `base_report` / `runtime_report` / `syntax_report` there.
 */
export interface ErrorReport {
  version: 1;
  kind: "syntax" | "runtime" | "internal";
  /** Exception class name, e.g. "NameError". */
  type: string;
  message: string;
  file?: string;
  /** 1-based line in the learner's file, if the error happened there. */
  line: number | null;
  column: number | null;
  endLine: number | null;
  endColumn: number | null;
  sourceLine: string | null;
  frames: FrameInfo[];
  /** Variables used on the error line, with their values at the moment of the crash. */
  values: ValueInfo[];
  /** Variables of the innermost learner frame. */
  locals: ValueInfo[];
  details: ErrorDetails;
  python?: string;
}

export interface FrameInfo {
  file: string;
  line: number;
  function: string;
  code: string | null;
  isUser: boolean;
}

export interface ValueInfo {
  name: string;
  type: string;
  repr: string;
  length?: number;
  /** First keys (as repr) when the value is a dict. */
  keys?: string[];
}

export interface ErrorDetails {
  /** Missing name (NameError), attribute (AttributeError) or module (ImportError). */
  name?: string | null;
  /** Closest existing name / attribute / file. */
  suggestion?: string | null;
  objectType?: string;
  /** KeyError key, as repr. */
  key?: string | null;
  filename?: string;
  cwd?: string;
  /** Function that recursed (RecursionError). */
  function?: string;
  /** Line before a syntax error; the real mistake is often there. */
  previousLine?: string | null;
  /** A learner file that hides a standard-library module, e.g. "random". */
  shadowedModule?: string;
  shadowPath?: string;
  /** Name of the background thread the error happened in; absent for the main program. */
  thread?: string | null;
}

/**
 * What the assistant shows. Text may contain `backtick code` spans; the panel
 * renders them as inline code.
 */
export interface Explanation {
  ruleId: string;
  errorType: string;
  message: string;
  line: number | null;
  /** Short headline in plain words. */
  title: string;
  /** One or two sentences: what happened. */
  summary: string;
  /** Things to check or try, most likely first. */
  steps: string[];
  example?: { wrong: string; right: string };
  /** Python's own documentation for this kind of error; opens in the browser. */
  learnMore?: { label: string; url: string };
}

export type RuleOutput = Pick<Explanation, "title" | "summary" | "steps" | "example">;

export interface Rule {
  id: string;
  test: (report: ErrorReport) => boolean;
  explain: (report: ErrorReport) => RuleOutput;
}
