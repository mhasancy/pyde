import { pythonLanguage } from "@codemirror/lang-python";
import type { CompletionContext, CompletionResult } from "@codemirror/autocomplete";
import { linter, type Diagnostic } from "@codemirror/lint";
import { indentUnit } from "@codemirror/language";
import {
  Compartment,
  EditorState,
  StateEffect,
  StateField,
  type Extension,
} from "@codemirror/state";
import { Decoration, EditorView, keymap, type DecorationSet } from "@codemirror/view";
import { lineComment, lineUncomment, redo, toggleComment } from "@codemirror/commands";
import { basicSetup } from "codemirror";
import { useEffect, useRef } from "react";
import type { Theme } from "@/features/theme/themes";
import { catppuccinEditorTheme } from "./catppuccin-editor-theme";
import { editorPython } from "./python-language";
import { showParameterInfo } from "./edit-commands";
import { indentTab } from "./tab";

/** One problem found by the live check; lines and columns are 1-based. */
export interface CodeProblem {
  line: number;
  column: number;
  endLine?: number | null;
  endColumn?: number | null;
  message: string;
  severity: "error" | "warning";
}

export interface CursorPosition {
  line: number;
  column: number;
}

interface CodeEditorProps {
  /** Each open tab keeps its own history and selection. */
  documentId: number;
  documentIds: readonly number[];
  initialValue: string;
  theme: Theme;
  fontSize: number;
  tabSize: number;
  /** Live check while typing; null turns it off. */
  checkCode?: ((code: string) => Promise<CodeProblem[]>) | null;
  /** Names inside a standard-library module, for `math.` completions. */
  moduleMembers?: (module: string) => Promise<string[]>;
  /** 1-based line to highlight after a crash, or null. */
  errorLine: number | null;
  /** 1-based line the debugger is waiting on, or null. */
  debugLine: number | null;
  onChange: (value: string) => void;
  onCursorChange?: (position: CursorPosition) => void;
  /** The editor hands its CodeMirror view to the parent for menu commands. */
  onViewSet?: (view: EditorView) => void;
}

const setErrorLine = StateEffect.define<number | null>();

const errorLineField = StateField.define<DecorationSet>({
  create: () => Decoration.none,
  update(decorations, transaction) {
    if (transaction.docChanged) return Decoration.none; // editing makes the old error stale
    for (const effect of transaction.effects) {
      if (!effect.is(setErrorLine)) continue;
      const line = effect.value;
      if (line === null || line < 1 || line > transaction.state.doc.lines) return Decoration.none;
      const from = transaction.state.doc.line(line).from;
      return Decoration.set([Decoration.line({ class: "cm-pyde-error-line" }).range(from)]);
    }
    return decorations;
  },
  provide: (field) => EditorView.decorations.from(field),
});

const setDebugLine = StateEffect.define<number | null>();

// A second field, so the debug stop and an error line can be shown at once.
const debugLineField = StateField.define<DecorationSet>({
  create: () => Decoration.none,
  update(decorations, transaction) {
    if (transaction.docChanged) return Decoration.none; // editing moves lines under the stop
    for (const effect of transaction.effects) {
      if (!effect.is(setDebugLine)) continue;
      const line = effect.value;
      if (line === null || line < 1 || line > transaction.state.doc.lines) return Decoration.none;
      const from = transaction.state.doc.line(line).from;
      return Decoration.set([Decoration.line({ class: "cm-pyde-debug-line" }).range(from)]);
    }
    return decorations;
  },
  provide: (field) => EditorView.decorations.from(field),
});

function indentSettings(size: number): Extension {
  return [indentUnit.of(" ".repeat(size)), EditorState.tabSize.of(size)];
}

/** CodeMirror wants offsets; the checker reports 1-based lines and columns. */
function toDiagnostic(view: EditorView, problem: CodeProblem): Diagnostic {
  const doc = view.state.doc;
  const offset = (line: number, column: number) => {
    const at = doc.line(Math.min(Math.max(line, 1), doc.lines));
    return Math.min(at.from + Math.max(column - 1, 0), at.to);
  };
  const from = offset(problem.line, problem.column);
  let to =
    problem.endLine != null && problem.endColumn != null
      ? offset(problem.endLine, problem.endColumn)
      : from;
  if (to <= from) to = Math.min(from + 1, doc.lineAt(from).to);
  return { from, to: Math.max(to, from), severity: problem.severity, message: problem.message };
}

function fontTheme(size: number): Extension {
  return EditorView.theme({
    "&": { fontSize: `${size}px` },
    ".cm-scroller": {
      fontFamily: "var(--font-mono)",
      lineHeight: "1.6",
      // Keep ==, <=, >= as the plain characters learners type.
      fontVariantLigatures: "none",
      fontFeatureSettings: '"liga" 0, "calt" 0',
    },
  });
}

/** CodeMirror 6 Python editor. Uncontrolled: the parent only hears about changes. */
export function CodeEditor({
  documentId,
  documentIds,
  initialValue,
  theme,
  fontSize,
  tabSize,
  checkCode = null,
  moduleMembers,
  errorLine,
  debugLine,
  onChange,
  onCursorChange,
  onViewSet,
}: CodeEditorProps) {
  const host = useRef<HTMLDivElement>(null);
  const view = useRef<EditorView | null>(null);
  const documents = useRef(new Map<number, { state: EditorState; scroll: StateEffect<unknown> }>());
  const openIds = useRef(documentIds);
  openIds.current = documentIds;
  const themeCompartment = useRef(new Compartment());
  const fontCompartment = useRef(new Compartment());
  const indentCompartment = useRef(new Compartment());
  const lintCompartment = useRef(new Compartment());
  const tools = useRef<ToolsRef["current"]>({ checkCode, moduleMembers });
  tools.current = { checkCode, moduleMembers };
  const callbacks = useRef({ onChange, onCursorChange, onViewSet });
  callbacks.current = { onChange, onCursorChange, onViewSet };
  const lastDebug = useRef<number | null>(null);
  const settings = useRef({ theme, fontSize, tabSize });
  settings.current = { theme, fontSize, tabSize };

  useEffect(() => {
    for (const id of documents.current.keys()) {
      if (!documentIds.includes(id)) documents.current.delete(id);
    }
  }, [documentIds]);

  // Keep one view, but restore each tab's complete state, including undo history.
  useEffect(() => {
    if (!host.current) return;
    const documentStates = documents.current;
    const saved = documentStates.get(documentId);
    const state =
      saved?.state ??
      EditorState.create({
        doc: initialValue,
        extensions: [
          basicSetup,
          editorPython,
          pythonLanguage.data.of({ autocomplete: memberCompletion(tools) }),
          indentCompartment.current.of(indentSettings(settings.current.tabSize)),
          lintCompartment.current.of(liveCheck(tools, tools.current.checkCode !== null)),
          keymap.of([
            indentTab,
            // Thonny's Edit shortcuts that the basic setup does not bind.
            { key: "Mod-3", run: toggleComment },
            { key: "Alt-3", run: lineComment },
            { key: "Alt-4", run: lineUncomment },
            { key: "Mod-y", run: redo },
            {
              key: "Mod-Shift-Space",
              run: (target) => showParameterInfo(target),
            },
          ]),
          errorLineField,
          debugLineField,
          themeCompartment.current.of(catppuccinEditorTheme(settings.current.theme)),
          fontCompartment.current.of(fontTheme(settings.current.fontSize)),
          EditorView.contentAttributes.of({
            "aria-label": "Python code editor",
            "aria-describedby": "editor-keyboard-help",
          }),
          EditorView.updateListener.of((update) => {
            if (update.docChanged) callbacks.current.onChange(update.state.doc.toString());
            if (update.selectionSet || update.docChanged) {
              const head = update.state.selection.main.head;
              const line = update.state.doc.lineAt(head);
              callbacks.current.onCursorChange?.({
                line: line.number,
                column: head - line.from + 1,
              });
            }
          }),
        ],
      });
    if (view.current) {
      view.current.setState(state);
    } else {
      view.current = new EditorView({ state, parent: host.current });
      callbacks.current.onViewSet?.(view.current);
    }
    const head = state.selection.main.head;
    const line = state.doc.lineAt(head);
    callbacks.current.onCursorChange?.({ line: line.number, column: head - line.from + 1 });
    lastDebug.current = null;
    // Move focus into the editor so typing can start right away — but never steal it from the
    // tab strip, where Left/Right keep moving between tabs.
    if (document.activeElement?.getAttribute("role") !== "tab") view.current.focus();
    return () => {
      const editor = view.current;
      if (editor && openIds.current.includes(documentId)) {
        documentStates.set(documentId, { state: editor.state, scroll: editor.scrollSnapshot() });
      }
    };
    // initialValue is only read when documentId changes, by design.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [documentId]);

  useEffect(
    () => () => {
      view.current?.destroy();
      view.current = null;
    },
    [],
  );

  useEffect(() => {
    view.current?.dispatch({
      effects: themeCompartment.current.reconfigure(catppuccinEditorTheme(theme)),
    });
  }, [theme, documentId]);

  useEffect(() => {
    view.current?.dispatch({ effects: fontCompartment.current.reconfigure(fontTheme(fontSize)) });
  }, [fontSize, documentId]);

  useEffect(() => {
    view.current?.dispatch({
      effects: indentCompartment.current.reconfigure(indentSettings(tabSize)),
    });
  }, [tabSize, documentId]);

  const checking = checkCode !== null;
  useEffect(() => {
    view.current?.dispatch({
      effects: lintCompartment.current.reconfigure(liveCheck(tools, checking)),
    });
  }, [checking, documentId]);

  useEffect(() => {
    const editor = view.current;
    if (!editor) return;
    const effects: StateEffect<unknown>[] = [setErrorLine.of(errorLine)];
    if (errorLine !== null && errorLine >= 1 && errorLine <= editor.state.doc.lines) {
      effects.push(
        EditorView.scrollIntoView(editor.state.doc.line(errorLine).from, { y: "center" }),
      );
    }
    editor.dispatch({ effects });
  }, [errorLine, documentId]);

  useEffect(() => {
    const editor = view.current;
    if (!editor) return;
    const effects: StateEffect<unknown>[] = [setDebugLine.of(debugLine)];
    // Bring each new stop into view once, without chasing the caret meanwhile.
    if (debugLine !== null && debugLine !== lastDebug.current) {
      lastDebug.current = debugLine;
      if (debugLine >= 1 && debugLine <= editor.state.doc.lines) {
        effects.push(
          EditorView.scrollIntoView(editor.state.doc.line(debugLine).from, { y: "center" }),
        );
      }
    } else if (debugLine === null) {
      lastDebug.current = null;
    }
    editor.dispatch({ effects });
  }, [debugLine, documentId]);

  useEffect(() => {
    const saved = documents.current.get(documentId);
    // Tab activation restores the viewport after reapplying existing error/debug highlights.
    if (saved) view.current?.dispatch({ effects: saved.scroll });
  }, [documentId]);

  return (
    <div ref={host} className="h-full min-h-0 overflow-hidden">
      <p id="editor-keyboard-help" className="sr-only">
        Tab adds spaces to your code. Press Escape, then Tab to move out of the editor.
      </p>
    </div>
  );
}

type ToolsRef = {
  current: {
    checkCode: CodeEditorProps["checkCode"];
    moduleMembers: CodeEditorProps["moduleMembers"];
  };
};

/** Underlines what Python's own checker finds, a short pause after the learner stops typing. */
function liveCheck(tools: ToolsRef, on: boolean): Extension {
  if (!on) return [];
  return linter(
    async (view) => {
      const check = tools.current.checkCode;
      if (!check) return [];
      const problems = await check(view.state.doc.toString()).catch(() => []);
      return problems.map((problem) => toDiagnostic(view, problem));
    },
    { delay: 700 },
  );
}

/** `math.` → the names inside `math`, asked from the learner's own Python. */
function memberCompletion(tools: ToolsRef) {
  return async (context: CompletionContext): Promise<CompletionResult | null> => {
    const match = context.matchBefore(/[A-Za-z_]\w*\.\w*$/);
    if (!match || !tools.current.moduleMembers) return null;
    const dot = match.text.indexOf(".");
    const names = await tools.current.moduleMembers(match.text.slice(0, dot)).catch(() => []);
    if (!names.length) return null;
    return {
      from: match.from + dot + 1,
      options: names.map((label) => ({ label, type: "property" })),
      validFor: /^\w*$/,
    };
  };
}
