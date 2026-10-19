import {
  DropdownMenu,
  DropdownMenuCheckboxItem,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuSeparator,
  DropdownMenuSub,
  DropdownMenuSubContent,
  DropdownMenuSubTrigger,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import { Button } from "@/components/ui/button";
import {
  undo,
  redo,
  selectAll,
  indentLess,
  lineComment,
  lineUncomment,
  toggleComment,
} from "@codemirror/commands";
import { startCompletion } from "@codemirror/autocomplete";
import { openSearchPanel } from "@codemirror/search";
import type { EditorView } from "@codemirror/view";
import type { ReactNode, RefObject } from "react";
import { backend } from "@/lib/backend";
import { WindowControls } from "@/features/workspace/window-controls";
import { printSource } from "@/features/workspace/print";
import {
  cutSelection,
  copySelection,
  pasteClipboard,
  replaceTabsWithSpaces,
  showParameterInfo,
} from "@/features/editor/edit-commands";
import { indentAtCursor } from "@/features/editor/tab";
import type { useDocument } from "@/features/files/use-document";
import type { ViewId } from "@/features/views/hint";
import { VIEW_DEFS } from "@/features/views/view-defs";

type FileApi = ReturnType<typeof useDocument>;

const MOD =
  typeof navigator !== "undefined" && /Mac|iPhone|iPad/.test(navigator.platform) ? "⌘" : "Ctrl";

/** A menu item's shortcut, right-aligned in plain text like a macOS menu. */
function Shortcut({ keys }: { keys: string }) {
  // macOS writes chords as symbols with no separators: ⌘⇧S.
  const shown =
    MOD === "⌘" ? keys.replace("Shift", "⇧").replace("Alt", "⌥").replaceAll("+", "") : keys;
  return <span className="ml-auto pl-6 text-muted-foreground tabular-nums">{shown}</span>;
}

/** One Edit-menu command against the editor; does nothing when the editor is gone. */
function withView(
  viewRef: RefObject<EditorView | null>,
  run: (view: EditorView) => boolean | void | Promise<void>,
): () => void {
  return () => {
    const view = viewRef.current;
    if (view) void run(view);
  };
}

export function MenuBar({
  file,
  viewRef,
  panels,
  onPanelsChange,
  openViews,
  onToggleView,
  onOpenHelp,
  onFocusEditor,
  onFocusShell,
  onMinimize,
  onIncreaseFont,
  onDecreaseFont,
  onGotoLine,
  onClearShell,
  runnerBusy,
  outputBusy,
  paused,
  hasSavedFile,
  onRun,
  onDebug,
  onTrace,
  onRunInTerminal,
  onStep,
  onRunToLine,
  onSendEof,
  onInterrupt,
  onVisualize,
  onConfigureInterpreter,
  onManagePackages,
  onOpenSystemShell,
  onRevealAppFolder,
  onPreferences,
  onVersionHistory,
  onReportProblems,
  onAbout,
  toolbar,
}: {
  file: FileApi;
  viewRef: RefObject<EditorView | null>;
  panels: { output: boolean; assistant: boolean };
  onPanelsChange: (panels: { output: boolean; assistant: boolean }) => void;
  /** Views currently ticked in the dock's rail. */
  openViews: ViewId[];
  onToggleView: (id: ViewId) => void;
  onOpenHelp: () => void;
  onFocusEditor: () => void;
  onFocusShell: () => void;
  onMinimize: () => void;
  onIncreaseFont: () => void;
  onDecreaseFont: () => void;
  onGotoLine: () => void;
  onClearShell: () => void;
  /** A program is starting or running; new runs and debug runs wait. */
  runnerBusy: boolean;
  outputBusy: boolean;
  /** The debugger is waiting at a line of a debug run. */
  paused: boolean;
  /** The active file has a saved path (Run-in-terminal needs a real file). */
  hasSavedFile: boolean;
  onRun: () => void;
  onDebug: (mode: "nice" | "fast") => void;
  /** Record a values-on-every-line trace (Bird's eye). */
  onTrace: () => void;
  onRunInTerminal: () => void;
  /** One debugger step: "over", "into", "out" or "resume". */
  onStep: (action: string) => void;
  onRunToLine: () => void;
  /** Close the program's stdin so `input()` loops end (Thonny's Send EOF). */
  onSendEof: () => void;
  onInterrupt: () => void;
  onVisualize: () => void;
  onConfigureInterpreter: () => void;
  // --- Tools ---
  onManagePackages: () => void;
  onOpenSystemShell: () => void;
  onRevealAppFolder: () => void;
  onPreferences: () => void;
  // --- Help ---
  onVersionHistory: () => void;
  onReportProblems: () => void;
  onAbout: () => void;
  /** Run/Stop and the theme button, drawn at the title bar's right end. */
  toolbar: ReactNode;
}) {
  const api = file;
  return (
    <nav
      aria-label="Menus"
      // "deep": the row's empty part drags the window, the buttons inside it still work.
      data-tauri-drag-region="deep"
      className="flex h-11 shrink-0 items-center gap-0.5 border-b bg-card pr-2 pl-4"
    >
      <div className="mr-3">
        <WindowControls />
      </div>
      <DropdownMenu>
        <DropdownMenuTrigger asChild>
          <Button variant="ghost" className="h-7 px-2 text-sm font-normal text-foreground/80">
            File
          </Button>
        </DropdownMenuTrigger>
        <DropdownMenuContent align="start" className="min-w-64">
          <DropdownMenuItem onClick={() => api.newFile()}>
            New <Shortcut keys={`${MOD}+N`} />
          </DropdownMenuItem>
          <DropdownMenuItem onClick={() => void api.openFile()}>
            Open… <Shortcut keys={`${MOD}+O`} />
          </DropdownMenuItem>
          <DropdownMenuSub>
            <DropdownMenuSubTrigger disabled={!api.recents.length}>
              <span className="truncate">Recent files</span>
            </DropdownMenuSubTrigger>
            <DropdownMenuSubContent className="max-w-md">
              {api.recents.map((path) => (
                <DropdownMenuItem
                  key={path}
                  className="font-mono text-xs"
                  onClick={() => void api.openPath(path)}
                >
                  <span className="truncate">{path}</span>
                </DropdownMenuItem>
              ))}
            </DropdownMenuSubContent>
          </DropdownMenuSub>
          <DropdownMenuSeparator />
          <DropdownMenuItem onClick={() => void api.closeDocument(api.activeId)}>
            Close <Shortcut keys={`${MOD}+W`} />
          </DropdownMenuItem>
          <DropdownMenuItem onClick={() => void api.closeAllDocuments()}>
            Close all <Shortcut keys={`${MOD}+Shift+W`} />
          </DropdownMenuItem>
          <DropdownMenuSeparator />
          <DropdownMenuItem onClick={() => void api.save()}>
            Save <Shortcut keys={`${MOD}+S`} />
          </DropdownMenuItem>
          <DropdownMenuItem onClick={() => void api.saveAll()} disabled={!api.dirtyDocs.length}>
            Save All files <Shortcut keys={`${MOD}+Alt+S`} />
          </DropdownMenuItem>
          <DropdownMenuItem onClick={() => void api.saveAs()}>
            Save as… <Shortcut keys={`${MOD}+Shift+S`} />
          </DropdownMenuItem>
          <DropdownMenuSeparator />
          <DropdownMenuItem onClick={() => void api.saveCopy()}>Save copy…</DropdownMenuItem>
          <DropdownMenuItem onClick={() => void api.renameDocument()} disabled={!api.doc.path}>
            Move / rename…
          </DropdownMenuItem>
          <DropdownMenuSeparator />
          <DropdownMenuItem onClick={() => printSource(api.doc.name, api.doc.text)}>
            Print… <Shortcut keys={`${MOD}+P`} />
          </DropdownMenuItem>
          <DropdownMenuSeparator />
          <DropdownMenuItem onClick={() => void backend.closeWindow()}>
            Exit <Shortcut keys="Alt+F4" />
          </DropdownMenuItem>
        </DropdownMenuContent>
      </DropdownMenu>

      <DropdownMenu>
        <DropdownMenuTrigger asChild>
          <Button variant="ghost" className="h-7 px-2 text-sm font-normal text-foreground/80">
            Edit
          </Button>
        </DropdownMenuTrigger>
        <DropdownMenuContent align="start" className="min-w-72">
          <DropdownMenuItem onClick={withView(viewRef, (view) => undo(view))}>
            Undo <Shortcut keys={`${MOD}+Z`} />
          </DropdownMenuItem>
          <DropdownMenuItem onClick={withView(viewRef, (view) => redo(view))}>
            Redo <Shortcut keys={`${MOD}+Y`} />
          </DropdownMenuItem>
          <DropdownMenuSeparator />
          <DropdownMenuItem onClick={withView(viewRef, (view) => cutSelection(view))}>
            Cut <Shortcut keys={`${MOD}+X`} />
          </DropdownMenuItem>
          <DropdownMenuItem onClick={withView(viewRef, (view) => copySelection(view))}>
            Copy <Shortcut keys={`${MOD}+C`} />
          </DropdownMenuItem>
          <DropdownMenuItem onClick={withView(viewRef, (view) => pasteClipboard(view))}>
            Paste <Shortcut keys={`${MOD}+V`} />
          </DropdownMenuItem>
          <DropdownMenuItem onClick={withView(viewRef, (view) => selectAll(view))}>
            Select all <Shortcut keys={`${MOD}+A`} />
          </DropdownMenuItem>
          <DropdownMenuSeparator />
          <DropdownMenuItem onClick={withView(viewRef, (view) => indentAtCursor(view))}>
            Indent selected lines <Shortcut keys="Tab" />
          </DropdownMenuItem>
          <DropdownMenuItem onClick={withView(viewRef, (view) => indentLess(view))}>
            Dedent selected lines <Shortcut keys="Shift+Tab" />
          </DropdownMenuItem>
          <DropdownMenuItem onClick={withView(viewRef, (view) => replaceTabsWithSpaces(view))}>
            Replace tabs with spaces
          </DropdownMenuItem>
          <DropdownMenuSeparator />
          <DropdownMenuItem onClick={withView(viewRef, (view) => toggleComment(view))}>
            Toggle comment <Shortcut keys={`${MOD}+3`} />
          </DropdownMenuItem>
          <DropdownMenuItem onClick={withView(viewRef, (view) => lineComment(view))}>
            Comment out <Shortcut keys="Alt+3" />
          </DropdownMenuItem>
          <DropdownMenuItem onClick={withView(viewRef, (view) => lineUncomment(view))}>
            Uncomment <Shortcut keys="Alt+4" />
          </DropdownMenuItem>
          <DropdownMenuSeparator />
          <DropdownMenuItem onClick={onGotoLine}>
            Go to line… <Shortcut keys={`${MOD}+G`} />
          </DropdownMenuItem>
          <DropdownMenuSeparator />
          <DropdownMenuItem onClick={withView(viewRef, (view) => startCompletion(view))}>
            Auto-complete <Shortcut keys={`${MOD}+Space`} />
          </DropdownMenuItem>
          <DropdownMenuItem onClick={withView(viewRef, (view) => showParameterInfo(view))}>
            Show parameter info <Shortcut keys={`${MOD}+Shift+Space`} />
          </DropdownMenuItem>
          <DropdownMenuItem onClick={withView(viewRef, (view) => openSearchPanel(view))}>
            Find &amp; Replace <Shortcut keys={`${MOD}+F`} />
          </DropdownMenuItem>
          <DropdownMenuSeparator />
          <DropdownMenuItem onClick={onClearShell}>
            Clear shell <Shortcut keys={`${MOD}+L`} />
          </DropdownMenuItem>
        </DropdownMenuContent>
      </DropdownMenu>

      <DropdownMenu>
        <DropdownMenuTrigger asChild>
          <Button variant="ghost" className="h-7 px-2 text-sm font-normal text-foreground/80">
            View
          </Button>
        </DropdownMenuTrigger>
        <DropdownMenuContent align="start" className="min-w-64">
          {VIEW_DEFS.map((def) => (
            <DropdownMenuCheckboxItem
              key={def.id}
              checked={openViews.includes(def.id)}
              onCheckedChange={() => onToggleView(def.id)}
              onSelect={(event) => event.preventDefault()}
            >
              {def.label}
            </DropdownMenuCheckboxItem>
          ))}
          <DropdownMenuCheckboxItem
            checked={panels.output}
            onCheckedChange={(checked) => onPanelsChange({ ...panels, output: checked })}
            onSelect={(event) => event.preventDefault()}
          >
            Shell (Output)
          </DropdownMenuCheckboxItem>
          <DropdownMenuSeparator />
          <DropdownMenuItem onClick={onIncreaseFont}>
            Increase font size <Shortcut keys={`${MOD}++`} />
          </DropdownMenuItem>
          <DropdownMenuItem onClick={onDecreaseFont}>
            Decrease font size <Shortcut keys={`${MOD}+-`} />
          </DropdownMenuItem>
          <DropdownMenuSeparator />
          <DropdownMenuItem onClick={onFocusEditor}>
            Focus editor <Shortcut keys="Alt+E" />
          </DropdownMenuItem>
          <DropdownMenuItem onClick={onFocusShell}>
            Focus shell <Shortcut keys="Alt+S" />
          </DropdownMenuItem>
          <DropdownMenuSeparator />
          <DropdownMenuItem onClick={onMinimize}>Minimize</DropdownMenuItem>
        </DropdownMenuContent>
      </DropdownMenu>

      <DropdownMenu>
        <DropdownMenuTrigger asChild>
          <Button variant="ghost" className="h-7 px-2 text-sm font-normal text-foreground/80">
            Run
          </Button>
        </DropdownMenuTrigger>
        <DropdownMenuContent align="start" className="min-w-72">
          <DropdownMenuItem onClick={onRun} disabled={runnerBusy}>
            Run current script <Shortcut keys="F5" />
          </DropdownMenuItem>
          <DropdownMenuItem onClick={() => onDebug("nice")} disabled={runnerBusy}>
            Debug current script, nice and slow <Shortcut keys={`${MOD}+F5`} />
          </DropdownMenuItem>
          <DropdownMenuItem onClick={() => onDebug("fast")} disabled={runnerBusy}>
            Debug current script, faster <Shortcut keys="Shift+F5" />
          </DropdownMenuItem>
          <DropdownMenuItem onClick={onTrace} disabled={runnerBusy}>
            Record values on every line
          </DropdownMenuItem>
          <DropdownMenuItem
            onClick={onRunInTerminal}
            disabled={runnerBusy || !hasSavedFile}
            title={
              hasSavedFile
                ? undefined
                : "Only for files already saved; save the file first and try again."
            }
          >
            Run current script in a terminal window <Shortcut keys={`${MOD}+T`} />
          </DropdownMenuItem>
          <DropdownMenuSeparator />
          <DropdownMenuItem onClick={onRunToLine} disabled={!paused}>
            Run to line <Shortcut keys={`${MOD}+F8`} />
          </DropdownMenuItem>
          <DropdownMenuItem
            disabled
            title="Not possible here: Python Debugger has no rewind. Step through again instead."
          >
            Step back <Shortcut keys={`${MOD}+B`} />
          </DropdownMenuItem>
          <DropdownMenuSeparator />
          <DropdownMenuItem onClick={() => onStep("over")} disabled={!paused}>
            Step over <Shortcut keys="F6" />
          </DropdownMenuItem>
          <DropdownMenuItem onClick={() => onStep("into")} disabled={!paused}>
            Step into <Shortcut keys="F7" />
          </DropdownMenuItem>
          <DropdownMenuItem onClick={() => onStep("out")} disabled={!paused}>
            Step out <Shortcut keys="F8" />
          </DropdownMenuItem>
          <DropdownMenuItem onClick={() => onStep("resume")} disabled={!paused}>
            Continue <Shortcut keys={`${MOD}+F12`} />
          </DropdownMenuItem>
          <DropdownMenuItem onClick={onSendEof} disabled={!outputBusy}>
            Send end-of-file to the program
          </DropdownMenuItem>
          <DropdownMenuItem onClick={onInterrupt} disabled={!outputBusy}>
            Interrupt the program <Shortcut keys={`${MOD}+F2`} />
          </DropdownMenuItem>
          <DropdownMenuSeparator />
          <DropdownMenuItem onClick={onVisualize}>
            Visualize program… (Python Tutor)
          </DropdownMenuItem>
          <DropdownMenuItem onClick={onConfigureInterpreter}>
            Configure interpreter…
          </DropdownMenuItem>
        </DropdownMenuContent>
      </DropdownMenu>

      <DropdownMenu>
        <DropdownMenuTrigger asChild>
          <Button variant="ghost" className="h-7 px-2 text-sm font-normal text-foreground/80">
            Tools
          </Button>
        </DropdownMenuTrigger>
        <DropdownMenuContent align="start" className="min-w-64">
          <DropdownMenuItem onClick={onManagePackages}>Manage packages…</DropdownMenuItem>
          <DropdownMenuItem onClick={onOpenSystemShell}>Open system shell…</DropdownMenuItem>
          <DropdownMenuSeparator />
          <DropdownMenuItem onClick={onRevealAppFolder}>Open PyDE program folder…</DropdownMenuItem>
          <DropdownMenuItem onClick={onPreferences}>Settings…</DropdownMenuItem>
        </DropdownMenuContent>
      </DropdownMenu>

      <DropdownMenu>
        <DropdownMenuTrigger asChild>
          <Button variant="ghost" className="h-7 px-2 text-sm font-normal text-foreground/80">
            Help
          </Button>
        </DropdownMenuTrigger>
        <DropdownMenuContent align="start">
          <DropdownMenuItem onClick={onOpenHelp}>Help contents</DropdownMenuItem>
          <DropdownMenuSeparator />
          <DropdownMenuItem onClick={onVersionHistory}>Version history</DropdownMenuItem>
          <DropdownMenuItem onClick={onReportProblems}>Report problems</DropdownMenuItem>
          <DropdownMenuItem onClick={onAbout}>About PyDE</DropdownMenuItem>
        </DropdownMenuContent>
      </DropdownMenu>

      <div className="ml-auto flex items-center gap-1">{toolbar}</div>
    </nav>
  );
}
