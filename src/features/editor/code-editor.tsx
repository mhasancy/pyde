import { python } from "@codemirror/lang-python";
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
import type { ThemeChoice } from "@/features/theme/themes";
import { catppuccinEditorTheme } from "./catppuccin-editor-theme";
import { showParameterInfo } from "./edit-commands";
import { indentTab } from "./tab";

export interface CursorPosition {
  line: number;
  column: number;
}

interface CodeEditorProps {
  /** Changing this replaces the whole document (new file / file opened). */
  documentId: number;
  initialValue: string;
  theme: ThemeChoice;
  fontSize: number;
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

function fontTheme(size: number): Extension {
  return EditorView.theme({
    "&": { fontSize: `${size}px` },
    ".cm-scroller": { fontFamily: "var(--font-mono)", lineHeight: "1.6" },
  });
}

/** CodeMirror 6 Python editor. Uncontrolled: the parent only hears about changes. */
export function CodeEditor({
  documentId,
  initialValue,
  theme,
  fontSize,
  errorLine,
  debugLine,
  onChange,
  onCursorChange,
  onViewSet,
}: CodeEditorProps) {
  const host = useRef<HTMLDivElement>(null);
  const view = useRef<EditorView | null>(null);
  const themeCompartment = useRef(new Compartment());
  const fontCompartment = useRef(new Compartment());
  const callbacks = useRef({ onChange, onCursorChange, onViewSet });
  callbacks.current = { onChange, onCursorChange, onViewSet };
  const lastDebug = useRef<number | null>(null);
  const settings = useRef({ theme, fontSize });
  settings.current = { theme, fontSize };

  // (Re)create the document whenever a different file is loaded.
  useEffect(() => {
    if (!host.current) return;
    const state = EditorState.create({
      doc: initialValue,
      extensions: [
        basicSetup,
        python(),
        indentUnit.of("    "),
        EditorState.tabSize.of(4),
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
        EditorView.contentAttributes.of({ "aria-label": "Python code editor" }),
        EditorView.updateListener.of((update) => {
          if (update.docChanged) callbacks.current.onChange(update.state.doc.toString());
          if (update.selectionSet || update.docChanged) {
            const head = update.state.selection.main.head;
            const line = update.state.doc.lineAt(head);
            callbacks.current.onCursorChange?.({ line: line.number, column: head - line.from + 1 });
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
    // Move focus into the editor so typing can start right away — but never steal it from the
    // tab strip, where Left/Right keep moving between tabs.
    if (document.activeElement?.getAttribute("role") !== "tab") view.current.focus();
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
  }, [theme]);

  useEffect(() => {
    view.current?.dispatch({ effects: fontCompartment.current.reconfigure(fontTheme(fontSize)) });
  }, [fontSize]);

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
  }, [errorLine]);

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
  }, [debugLine]);

  return <div ref={host} className="h-full min-h-0 overflow-hidden" />;
}
