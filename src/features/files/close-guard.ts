import type { PyDocument } from "./use-document";

/** What the learner chose in the "Save your changes?" prompt. */
export type UnsavedAnswer = "save" | "discard" | "cancel";

/** What to do about a window-close request. */
export type ClosePlan =
  | { action: "allow" }
  | { action: "ask"; docs: readonly PyDocument[] }
  | { action: "block" };

/** Whether to close right away, ask about the unsaved files first, or do nothing. */
export function planClose(dirtyDocs: readonly PyDocument[], promptOpen: boolean): ClosePlan {
  if (dirtyDocs.length === 0) return { action: "allow" };
  if (promptOpen) return { action: "block" };
  return { action: "ask", docs: dirtyDocs };
}

/**
 * Whether the window may close after the prompt. "Cancel" always keeps it open, and a save that
 * failed or ended in a cancelled "Save as" (`null`) keeps it open too.
 */
export function resolveClose(
  answer: UnsavedAnswer,
  saveResults: readonly (string | null)[],
): boolean {
  if (answer === "cancel") return false;
  if (answer === "discard") return true;
  return saveResults.every((path) => path !== null);
}
