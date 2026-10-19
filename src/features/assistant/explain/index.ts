import { fallbackRule, rules } from "./rules";
import type { ErrorReport, Explanation } from "./types";

export type * from "./types";

/** Turn a runner error report into a beginner-friendly explanation. Never throws. */
export function explainError(report: ErrorReport): Explanation {
  for (const rule of [...rules, fallbackRule]) {
    try {
      if (!rule.test(report)) continue;
      return withThreadNote(report, {
        ruleId: rule.id,
        errorType: report.type,
        message: report.message,
        line: report.line,
        ...rule.explain(report),
      });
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

/** A crash in a background thread does not stop the program, which surprises learners. */
function withThreadNote(report: ErrorReport, explanation: Explanation): Explanation {
  if (!("thread" in report.details)) return explanation;
  const name = report.details.thread ? ` \`${report.details.thread}\`` : "";
  return {
    ...explanation,
    summary: `${explanation.summary} It happened in the background thread${name}, so only that thread stopped and the rest of your program kept going.`,
  };
}
