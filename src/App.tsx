import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { ResizableHandle, ResizablePanel, ResizablePanelGroup } from "@/components/ui/resizable";
import { AboutDialog } from "@/features/about/about-dialog";
import { AssistantPanel } from "@/features/assistant/assistant-panel";
import { explainError } from "@/features/assistant/explain";
import { CodeEditor, type CursorPosition } from "@/features/editor/code-editor";
import { useDocument } from "@/features/files/use-document";
import { OutputPanel } from "@/features/runner/output-panel";
import { useRunner } from "@/features/runner/use-runner";
import { useTheme } from "@/features/theme/theme-context";
import { StatusBar } from "@/features/workspace/status-bar";
import { Toolbar } from "@/features/workspace/toolbar";
import { backend } from "@/lib/backend";
import { FONT_SIZES, loadSettings, saveSettings, type Settings } from "@/lib/settings";

export default function App() {
  const { theme } = useTheme();
  const file = useDocument();
  const runner = useRunner();
  const [settings, setSettings] = useState<Settings>(loadSettings);
  const [cursor, setCursor] = useState<CursorPosition>({ line: 1, column: 1 });
  const [aboutOpen, setAboutOpen] = useState(false);
  const [python, setPython] = useState<string | null>(null);
  const [pythonProblem, setPythonProblem] = useState<string | null>(null);
  const [ranCode, setRanCode] = useState("");
  const inputRef = useRef<HTMLInputElement>(null);

  const updateSettings = useCallback((patch: Partial<Settings>) => {
    setSettings((current) => {
      const next = { ...current, ...patch };
      saveSettings(next);
      return next;
    });
  }, []);

  useEffect(() => {
    if (backend.kind !== "desktop") return;
    backend.detectPython(settings.pythonPath).then(
      (info) => {
        setPython(info.version);
        setPythonProblem(null);
      },
      (error: unknown) => setPythonProblem(error instanceof Error ? error.message : String(error)),
    );
  }, [settings.pythonPath]);

  const report = runner.outcome?.report ?? null;
  const explanation = useMemo(() => (report ? explainError(report) : null), [report]);
  // Highlight the line only if the error is in this file and the code hasn't changed since.
  const errorLine =
    report && report.file === (file.doc.path ?? file.doc.name) && file.doc.text === ranCode
      ? report.line
      : null;

  // Programs often start with input(), so be ready to type as soon as one runs.
  useEffect(() => {
    if (runner.state === "running") inputRef.current?.focus();
  }, [runner.state]);

  const run = useCallback(async () => {
    if (runner.busy) return;
    let request;
    if (file.doc.path) {
      // Like Thonny: save first so the program runs from its own folder.
      const path = file.dirty ? await file.save() : file.doc.path;
      if (!path) return;
      request = { path };
    } else {
      request = { code: file.doc.text, displayName: file.doc.name };
    }
    setRanCode(file.doc.text);
    await runner.start({ ...request, python: settings.pythonPath || null });
  }, [file, runner, settings.pythonPath]);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      const mod = event.ctrlKey || event.metaKey;
      const key = event.key.toLowerCase();
      if (event.key === "F5" && event.shiftKey) {
        event.preventDefault();
        void runner.stop();
      } else if (event.key === "F5") {
        event.preventDefault();
        void run();
      } else if (event.key === "F2" && mod) {
        event.preventDefault();
        void runner.stop();
      } else if (mod && key === "s") {
        event.preventDefault();
        void (event.shiftKey ? file.saveAs() : file.save());
      } else if (mod && key === "o") {
        event.preventDefault();
        void file.openFile();
      } else if (mod && key === "n") {
        event.preventDefault();
        void file.newFile();
      } else if (mod && (key === "=" || key === "+")) {
        event.preventDefault();
        updateSettings({ fontSize: Math.min(FONT_SIZES.max, settings.fontSize + 1) });
      } else if (mod && key === "-") {
        event.preventDefault();
        updateSettings({ fontSize: Math.max(FONT_SIZES.min, settings.fontSize - 1) });
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [file, run, runner, settings.fontSize, updateSettings]);

  return (
    <div className="flex h-screen flex-col overflow-hidden bg-background text-foreground">
      <Toolbar
        fileName={file.doc.path ?? file.doc.name}
        dirty={file.dirty}
        runState={runner.state}
        onNew={() => void file.newFile()}
        onOpen={() => void file.openFile()}
        onSave={() => void file.save()}
        onRun={() => void run()}
        onStop={() => void runner.stop()}
        onAbout={() => setAboutOpen(true)}
      />

      <ResizablePanelGroup orientation="horizontal" className="min-h-0 flex-1">
        <ResizablePanel defaultSize="70" minSize="35">
          <ResizablePanelGroup orientation="vertical">
            <ResizablePanel defaultSize="62" minSize="20">
              <CodeEditor
                documentId={file.doc.id}
                initialValue={file.doc.text}
                theme={theme}
                fontSize={settings.fontSize}
                errorLine={errorLine}
                onChange={file.setText}
                onCursorChange={setCursor}
              />
            </ResizablePanel>
            <ResizableHandle />
            <ResizablePanel defaultSize="38" minSize="15">
              <OutputPanel
                output={runner.output}
                state={runner.state}
                inputRef={inputRef}
                onSendLine={(line) => void runner.sendLine(line)}
                onCloseInput={() => void runner.closeInput()}
                onClear={runner.clear}
              />
            </ResizablePanel>
          </ResizablePanelGroup>
        </ResizablePanel>
        <ResizableHandle />
        <ResizablePanel defaultSize="30" minSize="20">
          <AssistantPanel
            state={runner.state}
            report={report}
            explanation={explanation}
            code={ranCode}
            pythonProblem={pythonProblem}
            localModel={settings.localModel}
            onLocalModelChange={(localModel) => updateSettings({ localModel })}
          />
        </ResizablePanel>
      </ResizablePanelGroup>

      <StatusBar
        runState={runner.state}
        python={python}
        cursor={cursor}
        path={file.doc.path}
        fontSize={settings.fontSize}
        onFontSize={(fontSize) => updateSettings({ fontSize })}
      />
      <AboutDialog open={aboutOpen} onOpenChange={setAboutOpen} />
    </div>
  );
}
