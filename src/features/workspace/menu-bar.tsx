import {
  useEffect,
  useLayoutEffect,
  useRef,
  useState,
  type ReactNode,
  type RefObject,
} from "react";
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
import { toast } from "sonner";
import {
  Menubar,
  MenubarMenu,
  MenubarTrigger,
  MenubarContent,
  MenubarItem,
  MenubarCheckboxItem,
  MenubarSeparator,
  MenubarSub,
  MenubarSubTrigger,
  MenubarSubContent,
} from "@/components/ui/menubar";
import { backend, type AppMenu, type AppMenuItem } from "@/lib/backend";
import { fileName } from "@/features/files/paths";
import { IS_MAC, shortcutLabel } from "@/lib/platform";
import { WindowControls } from "./window-controls";
import { printSource } from "./print";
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

function withView(
  viewRef: RefObject<EditorView | null>,
  run: (view: EditorView) => boolean | void | Promise<void>,
) {
  return () => {
    if (viewRef.current) void run(viewRef.current);
  };
}

export function MenuBar({
  file,
  viewRef,
  panels,
  onPanelsChange,
  swapped,
  onSwapPanels,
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
  shellSelected,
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
  onCheckUpdates,
  onAbout,
  toolbar,
}: {
  file: FileApi;
  viewRef: RefObject<EditorView | null>;
  panels: { output: boolean; assistant: boolean };
  onPanelsChange: (panels: { output: boolean; assistant: boolean }) => void;
  swapped: boolean;
  onSwapPanels: () => void;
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
  shellSelected: boolean;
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
  onCheckUpdates: () => void;
  onAbout: () => void;
  /** Run/Stop and the theme button, drawn at the title bar's right end. */
  toolbar: ReactNode;
}) {
  const actions = new Map<string, () => void>();
  const command = (
    id: string,
    text: string,
    action: () => void,
    shortcut?: string,
    enabled = true,
  ): AppMenuItem => {
    actions.set(id, action);
    return { id, text, shortcut, enabled };
  };
  const edit = (
    id: string,
    text: string,
    run: (view: EditorView) => boolean | void | Promise<void>,
    shortcut?: string,
  ) => command(id, text, withView(viewRef, run), shortcut);
  const menus: AppMenu[] = [
    {
      text: "File",
      items: [
        command("new", "New File", file.newFile, "CmdOrCtrl+N"),
        ...(IS_MAC ? [command("new-tab", "New Tab", file.newFile, "CmdOrCtrl+T")] : []),
        command("open", "Open…", () => void file.openFile(), "CmdOrCtrl+O"),
        {
          id: "recent",
          text: "Recent Files",
          enabled: file.recents.length > 0,
          items: file.recents.map((path, i) =>
            command(`recent-${i}`, fileName(path), () => void file.openPath(path)),
          ),
        },
        null,
        command(
          "close-tab",
          "Close File",
          () => void file.closeDocument(file.activeId),
          "CmdOrCtrl+W",
        ),
        command(
          "close-all",
          "Close All Files",
          () => void file.closeAllDocuments(),
          IS_MAC ? "CmdOrCtrl+Alt+W" : "CmdOrCtrl+Shift+W",
        ),
        ...(IS_MAC
          ? [
              command(
                "close-window",
                "Close Window",
                () => void backend.closeWindow(),
                "CmdOrCtrl+Shift+W",
              ),
            ]
          : []),
        null,
        command("save", "Save", () => void file.save(), "CmdOrCtrl+S"),
        command(
          "save-all",
          "Save All Files",
          () => void file.saveAll(),
          "CmdOrCtrl+Alt+S",
          file.dirtyDocs.length > 0,
        ),
        command("save-as", "Save As…", () => void file.saveAs(), "CmdOrCtrl+Shift+S"),
        command("save-copy", "Save Copy…", () => void file.saveCopy()),
        command(
          "rename",
          "Move / Rename…",
          () => void file.renameDocument(),
          undefined,
          Boolean(file.doc.path),
        ),
        null,
        command("print", "Print…", () => printSource(file.doc.name, file.doc.text), "CmdOrCtrl+P"),
        null,
        command(
          "quit",
          IS_MAC ? "Quit PyDE" : "Exit",
          () => void (IS_MAC ? backend.quitApp() : backend.closeWindow()),
          IS_MAC ? "CmdOrCtrl+Q" : "Alt+F4",
        ),
      ],
    },
    {
      text: "Edit",
      items: [
        edit("undo", "Undo", undo, "CmdOrCtrl+Z"),
        edit("redo", "Redo", redo, "CmdOrCtrl+Shift+Z"),
        null,
        edit("cut", "Cut", cutSelection, "CmdOrCtrl+X"),
        edit("copy", "Copy", copySelection, "CmdOrCtrl+C"),
        edit("paste", "Paste", pasteClipboard, "CmdOrCtrl+V"),
        edit("select-all", "Select All", selectAll, "CmdOrCtrl+A"),
        null,
        edit("indent", "Indent Selected Lines", indentAtCursor, "Tab"),
        edit("dedent", "Dedent Selected Lines", indentLess, "Shift+Tab"),
        edit("replace-tabs", "Replace Tabs with Spaces", replaceTabsWithSpaces),
        null,
        edit("toggle-comment", "Toggle Comment", toggleComment, "CmdOrCtrl+3"),
        edit("comment", "Comment Out", lineComment, "Alt+3"),
        edit("uncomment", "Uncomment", lineUncomment, "Alt+4"),
        null,
        command("go-to-line", "Go to Line…", onGotoLine, "CmdOrCtrl+G"),
        edit("complete", "Auto-complete", startCompletion, "Ctrl+Space"),
        edit("parameters", "Show Parameter Info", showParameterInfo, "CmdOrCtrl+Shift+Space"),
        edit("find", "Find & Replace…", openSearchPanel, "CmdOrCtrl+F"),
        null,
        command("clear-shell", "Clear Shell", onClearShell, "CmdOrCtrl+L"),
      ],
    },
    {
      text: "View",
      items: [
        ...VIEW_DEFS.map((def) => ({
          ...command(`view-${def.id}`, def.label, () => onToggleView(def.id)),
          checked: openViews.includes(def.id),
        })),
        {
          ...command("output", "Output and Shell", () =>
            onPanelsChange({ ...panels, output: !panels.output }),
          ),
          checked: panels.output,
        },
        {
          ...command("swap-panels", "Output on the Right, Views at the Bottom", onSwapPanels),
          checked: swapped,
        },
        null,
        command("font-increase", "Increase Text Size", onIncreaseFont, "CmdOrCtrl+="),
        command("font-decrease", "Decrease Text Size", onDecreaseFont, "CmdOrCtrl+-"),
        null,
        command(
          "focus-editor",
          "Focus Editor",
          onFocusEditor,
          IS_MAC ? "CmdOrCtrl+Alt+1" : "Alt+E",
        ),
        command("focus-shell", "Focus Shell", onFocusShell, IS_MAC ? "CmdOrCtrl+Alt+2" : "Alt+S"),
        null,
        command(
          "fullscreen",
          "Enter / Exit Full Screen",
          () => void backend.toggleFullscreenWindow(),
          IS_MAC ? "Ctrl+Cmd+F" : "F11",
        ),
        command("minimize", "Minimize", onMinimize),
      ],
    },
    {
      text: "Run",
      items: [
        command("run", "Run Current Script", onRun, "F5", !runnerBusy),
        command("debug-nice", "Debug Slowly", () => onDebug("nice"), "CmdOrCtrl+F5", !runnerBusy),
        command("debug-fast", "Debug Faster", () => onDebug("fast"), "Shift+F5", !runnerBusy),
        command("trace", "Record Values on Every Line", onTrace, undefined, !runnerBusy),
        command(
          "terminal",
          "Run in a Terminal Window",
          onRunInTerminal,
          IS_MAC ? "CmdOrCtrl+Alt+T" : "CmdOrCtrl+T",
          !runnerBusy && hasSavedFile,
        ),
        null,
        command("run-to-line", "Run to Line", onRunToLine, "CmdOrCtrl+F8", paused),
        command("step-over", "Step Over", () => onStep("over"), "F6", paused),
        command("step-into", "Step Into", () => onStep("into"), "F7", paused),
        command("step-out", "Step Out", () => onStep("out"), "F8", paused),
        command("continue", "Continue", () => onStep("resume"), "CmdOrCtrl+F12", paused),
        command(
          "eof",
          shellSelected ? "Send End-of-file to Shell" : "Send End-of-file to the Program",
          onSendEof,
          undefined,
          outputBusy,
        ),
        command(
          "stop",
          shellSelected ? "Stop Shell" : "Stop the Program",
          onInterrupt,
          "CmdOrCtrl+F2",
          outputBusy,
        ),
        null,
        command("visualize", "Visualize Program…", onVisualize),
        command("interpreter", "Configure Interpreter…", onConfigureInterpreter),
      ],
    },
    {
      text: "Tools",
      items: [
        command("packages", "Manage Packages…", onManagePackages),
        command("system-shell", "Open System Shell…", onOpenSystemShell),
        null,
        command("program-folder", "Open PyDE Program Folder…", onRevealAppFolder),
        command("settings", "Settings…", onPreferences, "CmdOrCtrl+,"),
      ],
    },
    {
      text: "Help",
      items: [
        command("help", "PyDE Help", onOpenHelp),
        null,
        command("versions", "Version History", onVersionHistory),
        command("updates", "Check for Updates…", onCheckUpdates),
        command("report", "Send Feedback…", onReportProblems),
        command("about", "About PyDE", onAbout),
      ],
    },
  ];
  const actionsRef = useRef(actions);
  useLayoutEffect(() => {
    actionsRef.current = actions;
  });
  const nativeMenus = IS_MAC && backend.kind === "desktop";
  const [nativeReady, setNativeReady] = useState(nativeMenus);
  const menuState = JSON.stringify(menus);
  useEffect(() => {
    if (!nativeMenus) return;
    let active = true;
    void backend
      .setAppMenu(JSON.parse(menuState) as AppMenu[], (id) => {
        if (document.querySelector('[data-slot="dialog-content"][data-state="open"]')) return;
        actionsRef.current.get(id)?.();
      })
      .then(
        () => {
          if (active) setNativeReady(true);
        },
        () => {
          if (active) {
            setNativeReady(false);
            toast.error("The system menu could not open. Use the menus in this window.");
          }
        },
      );
    return () => {
      active = false;
    };
  }, [menuState, nativeMenus]);

  return (
    <header
      data-titlebar
      data-tauri-drag-region="deep"
      className="app-chrome relative flex min-h-9 shrink-0 items-center gap-3 border-b px-3"
    >
      <WindowControls />
      {!nativeReady && (
        <Menubar className="h-auto min-w-0 gap-0.5 overflow-x-auto rounded-none border-0 bg-transparent p-0">
          {menus.map((menu) => (
            <MenubarMenu key={menu.text}>
              <MenubarTrigger className="h-7 px-2 font-normal">{menu.text}</MenubarTrigger>
              <MenubarContent className="min-w-64">
                <MenuItems items={menu.items} actions={actions} />
              </MenubarContent>
            </MenubarMenu>
          ))}
        </Menubar>
      )}
      {nativeReady && (
        <span
          data-tauri-drag-region="deep"
          className="min-w-0 flex-1 truncate text-center text-sm font-medium text-muted-foreground"
        >
          {file.doc.name}
        </span>
      )}
      <div className="ml-auto flex shrink-0 items-center gap-1">{toolbar}</div>
    </header>
  );
}

function MenuItems({
  items,
  actions,
}: {
  items: (AppMenuItem | null)[];
  actions: Map<string, () => void>;
}) {
  return items.map((item, index) => {
    if (!item) return <MenubarSeparator key={`separator-${index}`} />;
    if (item.items)
      return (
        <MenubarSub key={item.id}>
          <MenubarSubTrigger disabled={item.enabled === false}>{item.text}</MenubarSubTrigger>
          <MenubarSubContent className="max-w-xs">
            <MenuItems items={item.items} actions={actions} />
          </MenubarSubContent>
        </MenubarSub>
      );
    const label = (
      <>
        <span className="truncate">{item.text}</span>
        {item.shortcut && (
          <span className="ml-auto pl-6 text-xs">{shortcutLabel(item.shortcut)}</span>
        )}
      </>
    );
    if (item.checked !== undefined)
      return (
        <MenubarCheckboxItem
          key={item.id}
          checked={item.checked}
          onCheckedChange={() => actions.get(item.id)?.()}
          onSelect={(event) => event.preventDefault()}
        >
          {label}
        </MenubarCheckboxItem>
      );
    return (
      <MenubarItem
        key={item.id}
        disabled={item.enabled === false}
        onSelect={() => actions.get(item.id)?.()}
      >
        {label}
      </MenubarItem>
    );
  });
}
