import { EditorView } from "@codemirror/view";
import { toast } from "sonner";
import { indentUnit } from "@codemirror/language";

/** The doc text with every tab expanded to the editor's indent unit. */
export function expandTabs(text: string, indent: string): string {
  return text.replaceAll("\t", indent);
}

/** Edit menu's "Replace tabs with spaces": the whole document, undoable like any edit. */
export function replaceTabsWithSpaces(view: EditorView): boolean {
  const state = view.state;
  const dispatch = view.dispatch.bind(view);
  const text = state.doc.toString();
  if (!text.includes("\t")) return false;
  dispatch(
    state.update({
      changes: { from: 0, to: state.doc.length, insert: expandTabs(text, state.facet(indentUnit)) },
      scrollIntoView: true,
    }),
  );
  return true;
}

/**
 * The signature the cursor sits in: an identifier just before the cursor (or a
 * `(` the learner just typed), looked up among the `def`s in this file.
 * shortcut: builtins and imported functions are unknown here, upgrade to
 * asking the running Python once a shell exists.
 */ export function signatureAtCursor(view: EditorView): string | null {
  const { head } = view.state.selection.main;
  const before = view.state.doc.sliceString(Math.max(0, head - 200), head);
  const call = before.match(/([\w.]+)\s*\($/) ?? before.match(/([\w.]+)$/);
  if (!call || call[1] === "def" || call[1] === undefined) return null;
  return signatureFor(view.state.doc.toString(), call[1]);
}

/** The `def <name>(...)` header for `name`, spanning lines until the parens close. */
export function signatureFor(doc: string, name: string): string | null {
  const definitions = /^[ \t]*(?:async[ \t]+)?def[ \t]+(\w+)/gm;
  let match: RegExpExecArray | null;
  while ((match = definitions.exec(doc))) {
    if (match[1] !== name) continue;
    let depth = 0;
    for (let end = definitions.lastIndex; end < doc.length; end += 1) {
      const ch = doc[end]!;
      if (ch === "(") depth += 1;
      else if (ch === ")") {
        depth -= 1;
        if (depth === 0) {
          // Include a trailing colon, but not a one-line body.
          let after = end + 1;
          while (doc[after] === " " || doc[after] === "\t") after += 1;
          const stop = doc[after] === ":" ? after : end;
          return doc
            .slice(match.index, stop + 1)
            .replaceAll(/[\s]+/g, " ")
            .trim();
        }
      }
    }
    return doc.slice(match.index, definitions.lastIndex).trim();
  }
  return null;
}

/** Edit menu's "Show parameter info": show the signature as a notification. */
export function showParameterInfo(view: EditorView): boolean {
  const signature = signatureAtCursor(view);
  if (signature === null) {
    toast("Put the cursor inside a function call to see its parameters.");
  } else {
    toast(signature);
  }
  return true;
}

/** Jump the caret to a 1-based line and center it on screen. */
export function showLine(view: EditorView, line: number): boolean {
  if (line < 1 || line > view.state.doc.lines) return false;
  const target = view.state.doc.line(line);
  view.focus();
  view.dispatch({
    selection: { anchor: target.from },
    scrollIntoView: true,
    userEvent: "select.jump",
  });
  return true;
}

// The system clipboard through the web: works from a menu click when the menu
// closes and focus returns to the editor. shortcut: WebView2 has no Tauri
// clipboard plugin wired up yet, so a refused paste says to press Ctrl+V.

/** Cut: put the selection on the clipboard and delete it, like Ctrl+X. */
export async function cutSelection(view: EditorView): Promise<void> {
  const selection = view.state.selection.main;
  if (selection.empty) return;
  await navigator.clipboard
    .writeText(view.state.sliceDoc(selection.from, selection.to))
    .catch(() => toast.error("The clipboard is not available. Select the text and press Ctrl+X."));
  view.focus();
  view.dispatch({
    changes: { from: selection.from, to: selection.to, insert: "" },
    selection: { anchor: selection.from },
    userEvent: "delete.cut",
  });
}

/** Copy: put the selection on the clipboard, like Ctrl+C. */
export async function copySelection(view: EditorView): Promise<void> {
  const selection = view.state.selection.main;
  if (selection.empty) return;
  await navigator.clipboard
    .writeText(view.state.sliceDoc(selection.from, selection.to))
    .catch(() => toast.error("The clipboard is not available. Copy with Ctrl+C in the editor."));
  view.focus();
}

/** Paste: insert the clipboard text in place of the selection, like Ctrl+V. */
export async function pasteClipboard(view: EditorView): Promise<void> {
  let text: string;
  try {
    text = await navigator.clipboard.readText();
  } catch {
    toast.error("Reading the clipboard is not allowed here. Press Ctrl+V in the editor instead.");
    return;
  }
  view.focus();
  view.dispatch({
    ...view.state.replaceSelection(text),
    scrollIntoView: true,
    userEvent: "input.paste",
  });
}
