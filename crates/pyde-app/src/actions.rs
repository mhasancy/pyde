//! Every command the menus and shortcuts can send.
//!
//! The list matches `docs/PARITY.md`. A command that is not built yet still
//! has its action, so its menu item and shortcut are in place, greyed out.
//! Indenting, completion and the parameter hint use the editor's own actions
//! (`Indent`, `Outdent`, `ShowCompletions`, `ShowHover`).

use gpui_kit::{Action, SharedString, actions};

/// Opens an example program in a new, unsaved tab.
#[derive(Clone, Debug, PartialEq, Action)]
#[action(namespace = pyde, no_json)]
pub struct NewFromExample {
    /// The example's file name, as `pyde_core::examples` lists it.
    pub file_name: SharedString,
}

/// Opens one of the recently opened files.
#[derive(Clone, Debug, PartialEq, Action)]
#[action(namespace = pyde, no_json)]
pub struct OpenRecent {
    pub path: SharedString,
}

actions!(
    pyde,
    [
        // The app
        About,
        OpenSettings,
        Quit,
        HideApp,
        HideOthers,
        ShowAll,
        // File
        NewFile,
        NewTab,
        NextFile,
        PreviousFile,
        Open,
        NoRecentFiles,
        CloseFile,
        CloseAllFiles,
        CloseWindow,
        Save,
        SaveAll,
        SaveAs,
        SaveCopy,
        MoveRename,
        Print,
        ClearRecentFiles,
        // Edit
        ReplaceTabs,
        ToggleComment,
        CommentOut,
        Uncomment,
        GoToLine,
        FindReplace,
        FindNext,
        FindPrevious,
        CloseFind,
        ClearShell,
        // View
        UseLight,
        UseDark,
        UseSystem,
        ToggleAssistant,
        ShowBirdseye,
        ToggleOutput,
        ShowFiles,
        ShowOutline,
        ShowProgramTree,
        ShowTodo,
        ShowException,
        ShowStack,
        ShowVariables,
        ShowHeap,
        ShowInspector,
        ShowArguments,
        ShowPlotter,
        SwapPanels,
        IncreaseTextSize,
        DecreaseTextSize,
        FocusEditor,
        FocusShell,
        ToggleFullScreen,
        Minimize,
        // Run
        RunProgram,
        DebugSlowly,
        DebugFaster,
        StepOver,
        StepInto,
        StepOut,
        RunToLine,
        ToggleBreakpoint,
        Continue,
        RecordValues,
        RunInTerminal,
        StopProgram,
        StopShell,
        EndInput,
        ConfigureInterpreter,
        // Tools
        ManagePackages,
        OpenSystemShell,
        OpenProgramFolder,
        // Help
        ShowHelp,
        ShowFeatures,
        CheckForUpdates,
        SendFeedback,
    ]
);
