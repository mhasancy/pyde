//! Every command the menus and shortcuts can send.
//!
//! The list matches `docs/PARITY.md`. A command that is not built yet still
//! has its action, so its menu item and shortcut are in place, greyed out.

use gpui_kit::actions;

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
        // Edit
        IndentLines,
        DedentLines,
        ReplaceTabs,
        ToggleComment,
        CommentOut,
        Uncomment,
        GoToLine,
        AutoComplete,
        ParameterInfo,
        FindReplace,
        ClearShell,
        // View
        UseLight,
        UseDark,
        UseSystem,
        ToggleAssistant,
        ShowFiles,
        ShowOutline,
        ShowProgramTree,
        ShowTodo,
        ShowNotes,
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
        Continue,
        RecordValues,
        RunInTerminal,
        StopProgram,
        StopShell,
        VisualizeProgram,
        ConfigureInterpreter,
        // Tools
        ManagePackages,
        OpenSystemShell,
        OpenProgramFolder,
        // Help
        ShowHelp,
        VersionHistory,
        CheckForUpdates,
        SendFeedback,
    ]
);
