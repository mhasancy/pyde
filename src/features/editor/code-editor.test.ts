import { beforeEach, expect, it, vi } from "vite-plus/test";
import { EditorState, StateEffect, type TransactionSpec } from "@codemirror/state";
import { indentUnit } from "@codemirror/language";
import { undo, undoDepth } from "@codemirror/commands";
import type { EditorView } from "@codemirror/view";
import type { ComponentProps, ReactElement, RefObject } from "react";

const hooks = vi.hoisted(() => ({
  refs: [] as { current: unknown }[],
  effects: [] as { deps?: unknown[]; cleanup?: () => void }[],
  pending: [] as (() => void)[],
  refIndex: 0,
  effectIndex: 0,
}));

vi.mock("react", () => ({
  useRef(initial: unknown) {
    const slot = hooks.refIndex++;
    return (hooks.refs[slot] ??= { current: initial });
  },
  useEffect(effect: () => (() => void) | void, deps: unknown[]) {
    const slot = hooks.effectIndex++;
    const previous = hooks.effects[slot];
    if (previous?.deps?.every((value, index) => Object.is(value, deps[index]))) return;
    hooks.pending.push(() => {
      previous?.cleanup?.();
      hooks.effects[slot] = { deps, cleanup: effect() || undefined };
    });
  },
}));

// Keep real CodeMirror states and commands; replace only the DOM view.
vi.mock("@codemirror/view", async (importOriginal) => {
  const original = await importOriginal<typeof import("@codemirror/view")>();
  const scroll = StateEffect.define<number>();
  class View {
    static scrollIntoView() {
      return scroll.of(-1);
    }
    state: EditorState;
    scrollTop = 0;
    constructor({ state }: { state: EditorState }) {
      this.state = state;
    }
    setState(state: EditorState) {
      this.state = state;
      this.scrollTop = 0;
    }
    dispatch = (spec: TransactionSpec) => {
      this.state = this.state.update(spec).state;
      const effects = spec.effects ? [spec.effects].flat() : [];
      for (const effect of effects) if (effect.is(scroll)) this.scrollTop = effect.value;
    };
    scrollSnapshot() {
      return scroll.of(this.scrollTop);
    }
    focus() {}
    destroy() {}
  }
  Object.setPrototypeOf(View, original.EditorView);
  return { ...original, EditorView: View };
});

import { CodeEditor } from "./code-editor";

let props: ComponentProps<typeof CodeEditor>;
let view: EditorView & { scrollTop: number };
function render(patch: Partial<typeof props> = {}) {
  props = { ...props, ...patch };
  hooks.refIndex = hooks.effectIndex = 0;
  const element = CodeEditor(props) as ReactElement<{ ref: RefObject<unknown> }>;
  element.props.ref.current = {};
  for (const effect of hooks.pending.splice(0)) effect();
}

beforeEach(() => {
  hooks.refs = [];
  hooks.effects = [];
  hooks.pending = [];
  vi.stubGlobal("document", { activeElement: null });
  props = {
    documentId: 1,
    documentIds: [1, 2],
    initialValue: "first\nsecond",
    theme: { flavor: "mocha", accent: "blue" },
    fontSize: 15,
    tabSize: 4,
    errorLine: null,
    debugLine: null,
    onChange: vi.fn(),
    onCursorChange: vi.fn(),
    onViewSet: (editor) => {
      view = editor as typeof view;
    },
  };
});

it("restores independent undo, selection and scroll, with current settings and no stale highlights", () => {
  render({ errorLine: 1, debugLine: 2 });
  view.dispatch({ changes: { from: 0, insert: "# " }, selection: { anchor: 9 } });
  render({ errorLine: 2, debugLine: 1 });
  view.scrollTop = 240;
  render({ documentId: 2, initialValue: "other", errorLine: null, debugLine: null });
  expect(undoDepth(view.state)).toBe(0);
  view.dispatch({ changes: { from: 5, insert: "!" } });
  render({ tabSize: 8, fontSize: 20, theme: { flavor: "latte", accent: "green" } });
  render({ documentId: 1, initialValue: "# first\nsecond" });
  expect(view.state.doc.toString()).toBe("# first\nsecond");
  expect(view.state.selection.main.head).toBe(9);
  expect(view.scrollTop).toBe(240);
  expect(props.onCursorChange).toHaveBeenLastCalledWith({ line: 2, column: 2 });
  expect(view.state.facet(EditorState.tabSize)).toBe(8);
  expect(view.state.facet(indentUnit)).toBe("        ");
  const decorations = view.state.facet((view.constructor as typeof EditorView).decorations);
  const classes: string[] = [];
  for (const value of decorations) {
    if (typeof value !== "function")
      value.between(0, view.state.doc.length, (_from, _to, mark) => {
        classes.push(String(mark.spec.class));
      });
  }
  expect(classes).not.toContain("cm-pyde-error-line");
  expect(classes).not.toContain("cm-pyde-debug-line");
  expect(undoDepth(view.state)).toBe(1);
  expect(undo(view)).toBe(true);
  expect(view.state.doc.toString()).toBe("first\nsecond");
  render({ documentId: 2, initialValue: "other!" });
  expect(undoDepth(view.state)).toBe(1);
  expect(undo(view)).toBe(true);
  expect(view.state.doc.toString()).toBe("other");
});

it("releases closed tab state instead of restoring its old content and history", () => {
  render();
  view.dispatch({ changes: { from: 0, insert: "old " } });
  render({ documentId: 2, documentIds: [2], initialValue: "other" });
  render({ documentId: 1, documentIds: [1, 2], initialValue: "new" });
  expect(view.state.doc.toString()).toBe("new");
  expect(undoDepth(view.state)).toBe(0);
});

it("restores the viewport even when an old error and debug highlight are still present", () => {
  render({ errorLine: 1, debugLine: 2 });
  view.scrollTop = 300;
  render({ documentId: 2, initialValue: "other", errorLine: null, debugLine: null });
  render({ documentId: 1, initialValue: "first\nsecond", errorLine: 1, debugLine: 2 });
  expect(view.scrollTop).toBe(300);
});
