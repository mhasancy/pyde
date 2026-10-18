import { indentLess, indentMore } from "@codemirror/commands";
import { indentUnit } from "@codemirror/language";
import type { EditorState, Transaction } from "@codemirror/state";
import type { KeyBinding } from "@codemirror/view";

type CommandProps = { state: EditorState; dispatch: (transaction: Transaction) => void };

// CodeMirror's default Tab (indentMore) indents the whole line even when the
// cursor sits after text, so the gap appears at the start of the line instead
// of where the learner types. Tab in PyDE instead inserts one indent unit at
// the cursor and reserves line indenting for selections (Shift-Tab dedents).
const insertIndentAtCursor = ({ state, dispatch }: CommandProps): boolean => {
  if (state.readOnly) return false;
  if (state.selection.ranges.some((range) => !range.empty)) {
    return indentMore({ state, dispatch });
  }
  dispatch(
    state.update(state.replaceSelection(state.facet(indentUnit)), {
      scrollIntoView: true,
      userEvent: "input",
    }),
  );
  return true;
};

/** Same command reused by the Edit menu's "Indent selected lines". */
export { insertIndentAtCursor as indentAtCursor };

export const indentTab: KeyBinding = {
  key: "Tab",
  run: insertIndentAtCursor,
  shift: indentLess,
};
