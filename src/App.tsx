import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { ResizableHandle, ResizablePanel, ResizablePanelGroup } from "@/components/ui/resizable";
import { AboutDialog } from "@/features/about/about-dialog";
import { AssistantPanel } from "@/features/assistant/assistant-panel";
import { explainError } from "@/features/assistant/explain";
import type { ValueInfo } from "@/features/assistant/explain/types";
import { HelpDialog } from "@/features/workspace/help-dialog";
import { PackagesDialog } from "@/features/workspace/packages-dialog";
import { PreferencesDialog } from "@/features/workspace/preferences-dialog";
import { CodeEditor, type CodeProblem, type CursorPosition } from "@/features/editor/code-editor";
import { cachedModuleMembers, lintProblems } from "@/features/editor/lint-words";
import { DebugBar } from "@/features/runner/debug-bar";
import { BirdseyeView } from "@/features/views/birdseye-view";
import type { DebugMode } from "@/lib/backend";
import { GoToLineDialog } from "@/features/editor/go-to-line";
import { showLine } from "@/features/editor/edit-commands";
import { EditorTabs } from "@/features/editor/editor-tabs";
import { UnsavedDialog } from "@/features/files/unsaved-dialog";
import { useCloseGuard } from "@/features/files/use-close-guard";
import { useDocument } from "@/features/files/use-document";
import { OutputPanel } from "@/features/runner/output-panel";
import { useRunner } from "@/features/runner/use-runner";
import { useTheme } from "@/features/theme/theme-context";
import { ExceptionView } from "@/features/views/exception-view";
import { FilesView } from "@/features/views/files-view";
import { InspectorView } from "@/features/views/inspector-view";
import { ArgsView } from "@/features/views/args-view";
import { NoteView, type NoteDraft } from "@/features/views/note-view";
import { PlotView, type RunHistory } from "@/features/views/plot-view";
import { OutlineView, TodoView, TreeView } from "@/features/views/list-views";
import { StackView } from "@/features/views/stack-view";
import { ValuesView } from "@/features/views/values-view";
import type { ViewId } from "@/features/views/hint";
import { ViewsDock } from "@/features/views/views-dock";
import { StatusBar } from "@/features/workspace/status-bar";
import { InterpreterDialog } from "@/features/workspace/interpreter-dialog";
import { VisualizeDialog } from "@/features/workspace/visualize-dialog";
import { printSource } from "@/features/workspace/print";
import type { EditorView } from "@codemirror/view";
import { MenuBar } from "@/features/workspace/menu-bar";
import { Toolbar } from "@/features/workspace/toolbar";
import { BugReportDialog } from "@/features/workspace/bug-report";
import { backend } from "@/lib/backend";
import { loadArgs, saveArgs, splitArgs } from "@/lib/args";
import { FONT_SIZES, loadSettings, saveSettings, type Settings } from "@/lib/settings";
import { errorText } from "@/lib/utils";
import { APP } from "@/config/about";

export default function App() {
  const { theme } = useTheme();
  const file = useDocument();
  const closeGuard = useCloseGuard({ dirtyDocs: file.dirtyDocs, save: file.saveDocument });
  // Every run's final values feed the plotter; crashes feed it too (the runner
  // gathers them whatever way the program ended, unless it was stopped).
  const pauseShown = useRef(false);
  const runner = useRunner({
    onExit: (outcome) => {
      pauseShown.current = false;
      const values = outcome.variables;
      if (values?.length) {
        setHistory((previous) => [...previous.slice(-11), { run: previous.length + 1, values }]);
      }
      // A trace run ends with its recording: show it straight away.
      if (outcome.trace) activateView("birdseye");
    },
    // The first stop of a debug run puts the values next to the code.
    onPause: (pause) => {
      if (pause.kind !== "paused" || pauseShown.current) return;
      pauseShown.current = true;
      activateView("variables");
    },
  });
  // The Shell tab: its own Python with an interactive prompt, next to Output.
  const shell = useRunner();
  const shellInputRef = useRef<HTMLInputElement>(null);
  const [bottomTab, setBottomTab] = useState<"output" | "shell">("output");
  const activeRunner = bottomTab === "shell" ? shell : runner;
  const [notes, setNotes] = useState<Record<string, NoteDraft>>({});
  const [settings, setSettings] = useState<Settings>(loadSettings);
  const [cursor, setCursor] = useState<CursorPosition>({ line: 1, column: 1 });
  const [aboutOpen, setAboutOpen] = useState(false);
  const [bugOpen, setBugOpen] = useState(false);
  const [outputOpen, setOutputOpen] = useState(true);
  const [openViews, setOpenViews] = useState<ViewId[]>(["assistant"]);
  const [activeView, setActiveView] = useState<ViewId | null>("assistant");
  const [inspected, setInspected] = useState<ValueInfo | null>(null);
  const [history, setHistory] = useState<RunHistory[]>([]);
  const [argsLine, setArgsLine] = useState(loadArgs);
  const [gotoOpen, setGotoOpen] = useState(false);
  const [interpreterOpen, setInterpreterOpen] = useState(false);
  const [visualizeOpen, setVisualizeOpen] = useState(false);
  const [packagesOpen, setPackagesOpen] = useState(false);
  const [preferencesOpen, setPreferencesOpen] = useState(false);
  const [helpOpen, setHelpOpen] = useState(false);
  const viewRef = useRef<EditorView | null>(null);
  const [python, setPython] = useState<string | null>(null);
  const [pythonProblem, setPythonProblem] = useState<string | null>(null);
  const [ranCode, setRanCode] = useState("");
  const [ranDocumentId, setRanDocumentId] = useState<number | null>(null);
  const inputRef = useRef<HTMLInputElement>(null);

  const updateSettings = useCallback(
    (patch: Partial<Settings>) => {
      setSettings((current) => {
        const next = { ...current, ...patch };
        saveSettings(next);
        return next;
      });
    },
    [setSettings],
  );

  useEffect(() => {
    if (backend.kind !== "desktop") return;
    backend.detectPython(settings.pythonPath).then(
      (info) => {
        setPython(info.version);
        setPythonProblem(null);
      },
      (error: unknown) => setPythonProblem(errorText(error)),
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

  const startShellRun = shell.start;
  const startShell = useCallback(() => {
    void startShellRun({
      code: "",
      displayName: "<shell>",
      python: settings.pythonPath || null,
      repl: true,
    });
  }, [settings.pythonPath, startShellRun]);

  // The first visit to the Shell tab starts a prompt; after that, "Restart shell" does.
  const shellStarted = useRef(false);
  useEffect(() => {
    if (bottomTab !== "shell" || shellStarted.current) return;
    shellStarted.current = true;
    startShell();
  }, [bottomTab, startShell]);
  useEffect(() => {
    if (bottomTab === "shell" && shell.state === "running") shellInputRef.current?.focus();
  }, [bottomTab, shell.state]);

  // Live check and `math.` completions come from the learner's own Python, on this computer.
  const pythonPath = settings.pythonPath || null;
  const checkCode = useMemo(
    () =>
      settings.liveCheck && backend.kind === "desktop" && python
        ? (code: string): Promise<CodeProblem[]> =>
            backend.lint(code, pythonPath).then(lintProblems)
        : null,
    [python, pythonPath, settings.liveCheck],
  );
  const moduleMembers = useCallback(
    (module: string) => cachedModuleMembers(module, pythonPath),
    [pythonPath],
  );

  // The path lives only in the status bar, so the window title shows the file name alone.
  useEffect(() => {
    void backend.setWindowTitle(`${APP.name} - ${file.doc.name}`);
  }, [file.doc.name]);

  /** One run of the program, in any of the Run menu's modes. */
  const run = useCallback(
    async (mode: "plain" | DebugMode = "plain") => {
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
      setRanDocumentId(file.doc.id);
      // Also reopen Output, so a program that asks for input is never invisible.
      setOutputOpen(true);
      setBottomTab("output");
      await runner.start({
        ...request,
        python: settings.pythonPath || null,
        args: splitArgs(argsLine),
        debug: mode === "plain" ? null : mode,
      });
    },
    [argsLine, file, runner, settings.pythonPath, setOutputOpen, setBottomTab],
  );

  /** Like Thonny's Ctrl+T: the script runs in its own console window and PyDE stays free. */
  const runInTerminal = useCallback(async () => {
    if (runner.busy || !file.doc.path) return;
    const path = file.dirty ? await file.save() : file.doc.path;
    if (!path) return;
    await backend.runInTerminal(path, settings.pythonPath || null).catch(() => undefined);
  }, [file, runner.busy, settings.pythonPath]);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      const mod = event.ctrlKey || event.metaKey;
      const key = event.key.toLowerCase();
      if (event.key === "F5") {
        event.preventDefault();
        // Run menu: F5 run, Ctrl+F5 nice debugger, Shift+F5 fast debugger.
        void run(event.ctrlKey ? "nice" : event.shiftKey ? "fast" : "plain");
      } else if (event.key === "F2" && mod) {
        event.preventDefault();
        void activeRunner.stop();
      } else if (event.key === "F6" && !mod) {
        event.preventDefault();
        void runner.debugCommand("over");
      } else if (event.key === "F7" && !mod) {
        event.preventDefault();
        void runner.debugCommand("into");
      } else if (event.key === "F8" && !mod) {
        event.preventDefault();
        void runner.debugCommand("out");
      } else if (event.key === "F8" && mod) {
        event.preventDefault();
        // Like Thonny: run only until the line the caret is on.
        void runner.debugCommand("run_to", cursor.line);
      } else if (event.key === "F12" && mod) {
        event.preventDefault();
        void runner.debugCommand("resume");
      } else if (event.key === "t" && mod) {
        event.preventDefault();
        void runInTerminal();
      } else if (event.altKey && (key === "e" || key === "s")) {
        // Focus editor / focus shell, like Thonny's View items. The shell
        // reappears first if the learner had hidden it, then the caret moves in.
        event.preventDefault();
        if (key === "e") {
          viewRef.current?.focus();
        } else {
          setOutputOpen(true);
          requestAnimationFrame(() =>
            (bottomTab === "shell" ? shellInputRef : inputRef).current?.focus(),
          );
        }
      } else if (mod && key === "s") {
        event.preventDefault();
        if (event.altKey) {
          void file.saveAll();
        } else {
          void (event.shiftKey ? file.saveAs() : file.save());
        }
      } else if (mod && key === "w") {
        event.preventDefault();
        void (event.shiftKey ? file.closeAllDocuments() : file.closeDocument(file.activeId));
      } else if (mod && key === "g") {
        event.preventDefault();
        setGotoOpen(true);
      } else if (mod && key === "l") {
        event.preventDefault();
        activeRunner.clear();
      } else if (mod && key === "p") {
        event.preventDefault();
        printSource(file.doc.name, file.doc.text);
      } else if (mod && key === "o") {
        event.preventDefault();
        void file.openFile();
      } else if (mod && key === "n") {
        event.preventDefault();
        file.newFile();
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
  }, [
    activeRunner,
    bottomTab,
    cursor.line,
    file,
    run,
    runInTerminal,
    runner,
    settings.fontSize,
    updateSettings,
  ]);

  const jump = (line: number) => {
    if (viewRef.current) showLine(viewRef.current, line);
  };
  const showingRun = file.doc.id === ranDocumentId && file.doc.text === ranCode;
  const runJump = showingRun ? jump : null;
  const reportJump = report?.file === (file.doc.path ?? file.doc.name) ? runJump : null;

  /** Tick or untick a view; unticking the top one puts another on top. */
  const toggleView = (id: ViewId) => {
    const wasOpen = openViews.includes(id);
    const next = wasOpen ? openViews.filter((view) => view !== id) : [...openViews, id];
    setOpenViews(next);
    if (wasOpen) {
      if (activeView === id) setActiveView(next[0] ?? null);
    } else {
      setActiveView(id);
    }
  };

  const activateView = (id: ViewId) => {
    setOpenViews((current) => {
      if (current.includes(id)) {
        return current;
      }
      return [...current, id];
    });
    setActiveView(id);
  };

  return (
    <div className="flex h-screen flex-col overflow-hidden bg-background text-foreground">
      <MenuBar
        file={file}
        viewRef={viewRef}
        panels={{ output: outputOpen, assistant: openViews.includes("assistant") }}
        onPanelsChange={({ output }) => setOutputOpen(output)}
        openViews={openViews}
        onToggleView={toggleView}
        onOpenHelp={() => setHelpOpen(true)}
        onFocusEditor={() => viewRef.current?.focus()}
        onFocusShell={() => (bottomTab === "shell" ? shellInputRef : inputRef).current?.focus()}
        onMinimize={() => void backend.minimizeWindow()}
        onIncreaseFont={() =>
          updateSettings({ fontSize: Math.min(FONT_SIZES.max, settings.fontSize + 1) })
        }
        onDecreaseFont={() =>
          updateSettings({ fontSize: Math.max(FONT_SIZES.min, settings.fontSize - 1) })
        }
        onGotoLine={() => setGotoOpen(true)}
        onClearShell={() => activeRunner.clear()}
        runnerBusy={runner.busy}
        outputBusy={activeRunner.busy}
        paused={runner.pause !== null}
        hasSavedFile={file.doc.path !== null}
        onRun={() => void run("plain")}
        onDebug={(mode) => void run(mode)}
        onTrace={() => void run("trace")}
        onRunInTerminal={() => void runInTerminal()}
        onStep={(action) => void runner.debugCommand(action)}
        onRunToLine={() => void runner.debugCommand("run_to", cursor.line)}
        onSendEof={() => void activeRunner.closeInput()}
        onInterrupt={() => void activeRunner.stop()}
        onVisualize={() => setVisualizeOpen(true)}
        onConfigureInterpreter={() => setInterpreterOpen(true)}
        onManagePackages={() => setPackagesOpen(true)}
        onOpenSystemShell={() => void backend.openSystemTerminal().catch(() => undefined)}
        onRevealAppFolder={() => void backend.revealAppFolder().catch(() => undefined)}
        onPreferences={() => setPreferencesOpen(true)}
        onVersionHistory={() =>
          void backend.openExternal(`${APP.repository}/releases`).catch(() => undefined)
        }
        onReportProblems={() => setBugOpen(true)}
        onAbout={() => setAboutOpen(true)}
        toolbar={
          <Toolbar
            runState={activeRunner.state}
            onRun={() => void run("plain")}
            onStop={() => void activeRunner.stop()}
          />
        }
      />

      <ResizablePanelGroup orientation="horizontal" className="min-h-0 flex-1">
        <ResizablePanel defaultSize="76" minSize="35">
          <ResizablePanelGroup orientation="vertical">
            <ResizablePanel defaultSize="72" minSize="20">
              <div className="flex h-full min-h-0 flex-col">
                <EditorTabs
                  tabs={file.docs.map((doc) => ({
                    id: doc.id,
                    name: doc.name,
                    dirty: doc.text !== doc.savedText,
                  }))}
                  activeId={file.activeId}
                  onSelect={file.selectDocument}
                  onClose={(id) => void file.closeDocument(id)}
                />
                {runner.pause && runner.busy && (
                  <DebugBar
                    pause={runner.pause}
                    onStep={(action) => void runner.debugCommand(action)}
                  />
                )}
                <div className="min-h-0 flex-1">
                  <CodeEditor
                    documentId={file.doc.id}
                    initialValue={file.doc.text}
                    theme={theme}
                    fontSize={settings.fontSize}
                    tabSize={settings.tabSize}
                    checkCode={checkCode}
                    moduleMembers={moduleMembers}
                    errorLine={errorLine}
                    debugLine={
                      showingRun && runner.pause && runner.pause.kind === "paused"
                        ? runner.pause.line
                        : null
                    }
                    onChange={file.setText}
                    onCursorChange={setCursor}
                    onViewSet={(view) => {
                      viewRef.current = view;
                    }}
                  />
                </div>
              </div>
            </ResizablePanel>
            {outputOpen && (
              <>
                <ResizableHandle />
                <ResizablePanel defaultSize="28" minSize="15">
                  {bottomTab === "output" ? (
                    <OutputPanel
                      key="output"
                      title={<BottomTabs value={bottomTab} onChange={setBottomTab} />}
                      output={runner.output}
                      state={runner.state}
                      inputRef={inputRef}
                      onSendLine={(line) => void runner.sendLine(line)}
                      onCloseInput={() => void runner.closeInput()}
                      onClear={runner.clear}
                    />
                  ) : (
                    <OutputPanel
                      key="shell"
                      title={
                        <>
                          <BottomTabs value={bottomTab} onChange={setBottomTab} />
                          {!shell.busy && (
                            <button
                              type="button"
                              className="ml-2 text-xs text-primary hover:underline"
                              onClick={startShell}
                            >
                              Restart shell
                            </button>
                          )}
                        </>
                      }
                      emptyHint={<p className="text-sm text-muted-foreground">Starting Python…</p>}
                      output={shell.output}
                      state={shell.state}
                      inputRef={shellInputRef}
                      onSendLine={(line) => void shell.sendLine(line)}
                      onCloseInput={() => void shell.closeInput()}
                      onClear={shell.clear}
                    />
                  )}
                </ResizablePanel>
              </>
            )}
          </ResizablePanelGroup>
        </ResizablePanel>
        {activeView !== null && (
          <>
            <ResizableHandle />
            <ResizablePanel defaultSize="24" minSize="18">
              <ViewsDock open={openViews} active={activeView} onActivate={activateView}>
                {activeView === "assistant" && (
                  <AssistantPanel
                    state={runner.state}
                    report={report}
                    explanation={explanation}
                    code={ranCode}
                    pythonProblem={pythonProblem}
                    localModel={settings.localModel}
                    onLocalModelChange={(localModel) => updateSettings({ localModel })}
                  />
                )}
                {activeView === "files" && (
                  <FilesView
                    key={file.doc.path ?? "untitled"}
                    startDir={parentOf(file.doc.path)}
                    onOpen={(path) => void file.openPath(path)}
                  />
                )}
                {activeView === "outline" && <OutlineView text={file.doc.text} onJump={jump} />}
                {activeView === "tree" && <TreeView text={file.doc.text} onJump={jump} />}
                {activeView === "todo" && <TodoView text={file.doc.text} onJump={jump} />}
                {activeView === "notes" && (
                  <NoteView programPath={file.doc.path} drafts={notes} setDrafts={setNotes} />
                )}
                {activeView === "exception" && (
                  <ExceptionView report={report} onJump={reportJump} />
                )}
                {activeView === "stack" && (
                  <StackView
                    frames={
                      runner.pause && runner.pause.kind === "paused"
                        ? runner.pause.frames
                        : (report?.frames ?? null)
                    }
                    onJump={runner.pause ? runJump : reportJump}
                  />
                )}
                {activeView === "variables" && (
                  <ValuesView
                    title="Variables"
                    values={
                      runner.pause && runner.pause.kind === "paused"
                        ? runner.pause.locals
                        : (runner.outcome?.variables ?? null)
                    }
                    onSelect={(value) => {
                      setInspected(value);
                      activateView("inspector");
                    }}
                  />
                )}
                {activeView === "heap" && (
                  <ValuesView
                    title="Heap"
                    values={
                      runner.pause && runner.pause.kind === "paused"
                        ? runner.pause.locals
                        : (runner.outcome?.variables ?? null)
                    }
                    detail
                    onSelect={(value) => {
                      setInspected(value);
                      activateView("inspector");
                    }}
                  />
                )}
                {activeView === "birdseye" && (
                  <BirdseyeView
                    lines={runner.outcome?.trace ?? null}
                    source={ranCode}
                    skipped={runner.outcome?.traceSkipped ?? false}
                    onJump={runJump}
                  />
                )}
                {activeView === "inspector" && (
                  <InspectorView value={inspected} onClear={() => setInspected(null)} />
                )}
                {activeView === "args" && (
                  <ArgsView
                    value={argsLine}
                    onChange={(line) => {
                      setArgsLine(line);
                      saveArgs(line);
                    }}
                    onRun={() => void run("plain")}
                  />
                )}
                {activeView === "plotter" && <PlotView history={history} />}
              </ViewsDock>
            </ResizablePanel>
          </>
        )}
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
      <BugReportDialog open={bugOpen} onOpenChange={setBugOpen} />
      <GoToLineDialog open={gotoOpen} onOpenChange={setGotoOpen} viewRef={viewRef} />
      <InterpreterDialog
        key={`interpreter-${interpreterOpen}`}
        open={interpreterOpen}
        onOpenChange={setInterpreterOpen}
        pythonPath={settings.pythonPath}
        detected={python}
        problem={pythonProblem}
        onSave={(pythonPath) => {
          updateSettings({ pythonPath });
          setInterpreterOpen(false);
        }}
      />
      <VisualizeDialog
        open={visualizeOpen}
        onOpenChange={setVisualizeOpen}
        onShowBirdseye={() => void run("trace")}
      />
      <PackagesDialog
        key={`packages-${packagesOpen}`}
        open={packagesOpen}
        onOpenChange={setPackagesOpen}
        pythonPath={settings.pythonPath}
      />
      <PreferencesDialog
        open={preferencesOpen}
        onOpenChange={setPreferencesOpen}
        settings={settings}
        onChange={(patch) =>
          updateSettings(
            patch.fontSize === undefined
              ? patch
              : {
                  ...patch,
                  fontSize: Math.min(FONT_SIZES.max, Math.max(FONT_SIZES.min, patch.fontSize)),
                },
          )
        }
        detectedPython={python}
      />
      <HelpDialog open={helpOpen} onOpenChange={setHelpOpen} />
      <UnsavedDialog
        names={closeGuard.asking?.map((doc) => doc.name) ?? null}
        onAnswer={closeGuard.answer}
      />
    </div>
  );
}

/** Output (the program's run) and Shell (type Python one line at a time), Thonny-style. */
function BottomTabs({
  value,
  onChange,
}: {
  value: "output" | "shell";
  onChange: (tab: "output" | "shell") => void;
}) {
  return (
    <div
      role="tablist"
      aria-label="Bottom panel"
      className="flex rounded-md bg-foreground/[0.06] p-0.5"
    >
      {(["output", "shell"] as const).map((tab) => (
        <button
          key={tab}
          type="button"
          role="tab"
          aria-selected={value === tab}
          onClick={() => onChange(tab)}
          className={
            value === tab
              ? "rounded-[5px] bg-background px-2.5 py-px text-xs font-medium text-foreground shadow-xs ring-1 ring-foreground/10"
              : "rounded-[5px] px-2.5 py-px text-xs text-muted-foreground hover:text-foreground"
          }
        >
          {tab === "output" ? "Output" : "Shell"}
        </button>
      ))}
    </div>
  );
}

/** The folder of a saved file, or null for an unsaved one. */
function parentOf(path: string | null): string | null {
  if (!path) return null;
  const edge = path.includes("\\") ? "\\" : "/";
  return path.split(/[/\\]/).slice(0, -1).join(edge) || null;
}
