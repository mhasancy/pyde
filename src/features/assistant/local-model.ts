import type { ErrorReport, Explanation } from "./explain";

const MAX_CODE_LINES = 120;

/** An installed model is available only after the learner explicitly chooses it. */
export function selectedTutorModel(model: string, installed: readonly string[]): string {
  return installed.includes(model) ? model : "";
}

/** Show the code with line numbers, trimmed around the error line for long files. */
export function numberedCode(code: string, focusLine: number | null): string {
  const lines = code.split(/\r?\n/);
  let start = 0;
  let end = lines.length;
  if (lines.length > MAX_CODE_LINES) {
    const center = (focusLine ?? 1) - 1;
    start = Math.max(0, center - MAX_CODE_LINES / 2);
    end = Math.min(lines.length, start + MAX_CODE_LINES);
  }
  const width = String(end).length;
  return lines
    .slice(start, end)
    .map((line, index) => `${String(start + index + 1).padStart(width)} | ${line}`)
    .join("\n");
}

/**
 * Prompt for a small local model. It asks for a tutor-style answer: explain and
 * hint, but do not hand over a full solution, because learners should fix it themselves.
 */
export function buildTutorPrompt(
  code: string,
  report: ErrorReport,
  explanation: Explanation,
): string {
  const values = report.values.map((v) => `- ${v.name} = ${v.repr} (${v.type})`).join("\n");
  return [
    "You are a patient Python tutor helping a beginner. Answer in simple English, in under 150 words.",
    "Explain what the error means and why it happened in THIS program, then give one hint for fixing it.",
    "Do not rewrite the whole program and do not give the complete corrected code. A one-line example is fine.",
    "",
    "Program:",
    "```python",
    numberedCode(code, report.line),
    "```",
    "",
    `Error: ${report.type}: ${report.message}`,
    report.line
      ? `Line: ${report.line}${report.sourceLine ? ` → ${report.sourceLine.trim()}` : ""}`
      : "",
    values ? `Values on that line when it crashed:\n${values}` : "",
    "",
    `PyDE's built-in hint (you may build on it): ${explanation.title}. ${explanation.summary}`,
  ]
    .filter((part, index, all) => part !== "" || all[index - 1] !== "")
    .join("\n")
    .trim();
}
