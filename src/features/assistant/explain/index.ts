import { fallbackRule, rules } from "./rules";
import type { ErrorReport, Explanation } from "./types";

export type * from "./types";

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
