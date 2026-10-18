import { indentUnit } from "@codemirror/language";
import { EditorState, type Transaction } from "@codemirror/state";
import type { EditorView } from "@codemirror/view";
import { describe, expect, it } from "vite-plus/test";
import { indentTab } from "./tab";

// The command only touches `state` and `dispatch`, same as CM's own commands,
// so a record-and-replay stub stands in for a real EditorView.
function stubView(doc: string, from: number, to: number) {
  const state = EditorState.create({
    doc,
    selection: { anchor: from, head: to },
    extensions: [indentUnit.of("    ")],
  });
  const transactions: Transaction[] = [];
  const view = {
    state,
    dispatch: (transaction: Transaction) => transactions.push(transaction),
  } as unknown as EditorView;
  return {
    run: () => indentTab.run!(view),
    after: () => transactions.at(-1)!.state.doc.toString(),
  };
}

describe("indentTab", () => {
  it("inserts spaces at the cursor after text, not at the line start", () => {
    const tab = stubView("print(1)", 8, 8);
    expect(tab.run()).toBe(true);
    expect(tab.after()).toBe("print(1)    ");
  });

  it("inserts spaces in the middle of a line", () => {
    const tab = stubView("ab", 1, 1);
    expect(tab.run()).toBe(true);
    expect(tab.after()).toBe("a    b");
  });

  it("indents selected lines instead of inserting single spaces", () => {
    const tab = stubView("a\nb", 0, 3);
    expect(tab.run()).toBe(true);
    expect(tab.after()).toBe("    a\n    b");
  });
});
