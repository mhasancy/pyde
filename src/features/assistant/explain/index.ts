import { fallbackRule, rules } from "./rules";
import type { ErrorReport, Explanation } from "./types";

export type * from "./types";

/** Built-in exceptions with a section on docs.python.org/3/library/exceptions.html. */
const DOCUMENTED = new Set([
  "ArithmeticError",
  "AssertionError",
  "AttributeError",
  "EOFError",
  "FileExistsError",
  "FileNotFoundError",
  "ImportError",
  "IndexError",
  "IsADirectoryError",
  "KeyError",
  "KeyboardInterrupt",
  "LookupError",
  "MemoryError",
  "ModuleNotFoundError",
  "NameError",
  "NotADirectoryError",
  "NotImplementedError",
  "OSError",
  "OverflowError",
  "PermissionError",
  "RecursionError",
  "RuntimeError",
  "StopIteration",
  "TypeError",
  "UnboundLocalError",
  "UnicodeDecodeError",
  "UnicodeEncodeError",
  "ValueError",
  "ZeroDivisionError",
]);

const SYNTAX_TYPES = new Set(["SyntaxError", "IndentationError", "TabError"]);

/** "Learn more" for an error type: the tutorial for syntax, the reference for the rest. */
export function learnMoreFor(type: string): Explanation["learnMore"] {
  if (SYNTAX_TYPES.has(type)) {
    return {
      label: "Syntax errors in the Python tutorial",
      url: "https://docs.python.org/3/tutorial/errors.html#syntax-errors",
    };
  }
  if (!DOCUMENTED.has(type)) return undefined;
  return {
    label: `${type} in the Python documentation`,
    url: `https://docs.python.org/3/library/exceptions.html#${type}`,
  };
}

/** Turn a runner error report into a beginner-friendly explanation. Never throws. */
export function explainError(report: ErrorReport): Explanation {
  for (const rule of [...rules, fallbackRule]) {
    try {
      if (!rule.test(report)) continue;
      return {
        ruleId: rule.id,
        errorType: report.type,
        message: report.message,
        line: report.line,
        learnMore: learnMoreFor(report.type),
        ...rule.explain(report),
      };
    } catch {
      // A broken rule must not hide the error; try the next one.
    }
  }
  return {
    ruleId: "none",
    errorType: report.type,
    message: report.message,
    line: report.line,
    title: report.type,
    summary: report.message,
    steps: [],
  };
}
