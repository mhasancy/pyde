//! The menus and the shortcuts.
//!
//! Every item from `main` is here. One that is not built yet is greyed out,
//! so the learner sees the whole app from the start and nothing moves later.

use gpui_kit::component::input::{Copy, Cut, Paste, Redo, SelectAll, Undo};
use gpui_kit::*;
use pyde_core::theme::Mode;

use crate::actions::*;
use crate::platform::{self, IS_MAC};
use crate::primary;

/// A menu item for a command that works now.
fn ready(name: &'static str, action: impl Action) -> MenuItem {
    MenuItem::action(name, action)
}

/// A menu item for a command a later phase builds. It shows greyed out.
fn later(name: &'static str, action: impl Action) -> MenuItem {
    MenuItem::action(name, action).disabled(true)
}

fn menu(name: &'static str, items: Vec<MenuItem>) -> Menu {
    Menu {
        name: name.into(),
        items,
        disabled: false,
    }
}

/// The app's menus for this system, with the theme choice ticked.
pub fn menus(theme: Mode) -> Vec<Menu> {
    let mut all = Vec::new();
    if IS_MAC {
        all.push(app_menu());
    }
    all.extend([
        file_menu(),
        edit_menu(),
        view_menu(theme),
        run_menu(),
        tools_menu(),
        help_menu(),
    ]);
    all
}

/// macOS only: About, Settings, the system's Services, Hide and Quit.
fn app_menu() -> Menu {
    menu(
        "PyDE",
        vec![
            ready("About PyDE", About),
            MenuItem::separator(),
            ready(platform::settings_label(), OpenSettings),
            MenuItem::separator(),
            MenuItem::os_submenu("Services", SystemMenuType::Services),
            MenuItem::separator(),
            ready("Hide PyDE", HideApp),
            ready("Hide Others", HideOthers),
            ready("Show All", ShowAll),
            MenuItem::separator(),
            ready("Quit PyDE", Quit),
        ],
    )
}

fn file_menu() -> Menu {
    let mut items = vec![later("New File", NewFile)];
    if IS_MAC {
        items.push(later("New Tab", NewTab));
    }
    items.extend([
        later("Open…", Open),
        MenuItem::submenu(menu(
            "Recent Files",
            vec![later("No Recent Files", NoRecentFiles)],
        )),
        MenuItem::separator(),
        later("Close File", CloseFile),
        later("Close All Files", CloseAllFiles),
        ready("Close Window", CloseWindow),
        MenuItem::separator(),
        later("Save", Save),
        later("Save As…", SaveAs),
        later("Save Copy…", SaveCopy),
        later("Save All Files", SaveAll),
        later("Move / Rename…", MoveRename),
        MenuItem::separator(),
        later("Print…", Print),
    ]);
    // Windows and Linux close the app from the File menu; macOS uses the app menu.
    if !IS_MAC {
        items.extend([MenuItem::separator(), ready("Exit", Quit)]);
    }
    menu("File", items)
}

fn edit_menu() -> Menu {
    menu(
        "Edit",
        vec![
            // The editor handles these itself, so they work from the start.
            MenuItem::os_action("Undo", Undo, OsAction::Undo),
            MenuItem::os_action("Redo", Redo, OsAction::Redo),
            MenuItem::separator(),
            MenuItem::os_action("Cut", Cut, OsAction::Cut),
            MenuItem::os_action("Copy", Copy, OsAction::Copy),
            MenuItem::os_action("Paste", Paste, OsAction::Paste),
            MenuItem::os_action("Select All", SelectAll, OsAction::SelectAll),
            MenuItem::separator(),
            later("Indent Selected Lines", IndentLines),
            later("Dedent Selected Lines", DedentLines),
            later("Replace Tabs with Spaces", ReplaceTabs),
            later("Toggle Comment", ToggleComment),
            later("Comment Out", CommentOut),
            later("Uncomment", Uncomment),
            MenuItem::separator(),
            later("Go to Line…", GoToLine),
            later("Find & Replace…", FindReplace),
            later("Auto-complete", AutoComplete),
            later("Show Parameter Info", ParameterInfo),
            MenuItem::separator(),
            later("Clear Shell", ClearShell),
        ],
    )
}

fn view_menu(theme: Mode) -> Menu {
    let views = menu(
        "Views",
        vec![
            ready("Assistant", ToggleAssistant),
            later("Files", ShowFiles),
            later("Outline", ShowOutline),
            later("Program Tree", ShowProgramTree),
            later("TODO", ShowTodo),
            later("Notes", ShowNotes),
            MenuItem::separator(),
            later("Exception", ShowException),
            later("Stack", ShowStack),
            later("Variables", ShowVariables),
            later("Heap", ShowHeap),
            later("Object Inspector", ShowInspector),
            later("Program Arguments", ShowArguments),
            later("Plotter", ShowPlotter),
        ],
    );
    let themes = menu(
        "Theme",
        vec![
            ready(Mode::Light.label(), UseLight).checked(theme == Mode::Light),
            ready(Mode::Dark.label(), UseDark).checked(theme == Mode::Dark),
            ready(Mode::System.label(), UseSystem).checked(theme == Mode::System),
        ],
    );
    menu(
        "View",
        vec![
            MenuItem::submenu(views),
            later("Swap Output and Views", SwapPanels),
            MenuItem::separator(),
            MenuItem::submenu(themes),
            ready("Increase Text Size", IncreaseTextSize),
            ready("Decrease Text Size", DecreaseTextSize),
            MenuItem::separator(),
            ready("Focus Editor", FocusEditor),
            later("Focus Shell", FocusShell),
            MenuItem::separator(),
            ready("Enter Full Screen", ToggleFullScreen),
            ready("Minimize", Minimize),
        ],
    )
}

fn run_menu() -> Menu {
    menu(
        "Run",
        vec![
            later("Run Current Script", RunProgram),
            later("Run in a Terminal Window", RunInTerminal),
            MenuItem::separator(),
            later("Debug Slowly", DebugSlowly),
            later("Debug Faster", DebugFaster),
            later("Step Over", StepOver),
            later("Step Into", StepInto),
            later("Step Out", StepOut),
            later("Run to Line", RunToLine),
            later("Continue", Continue),
            MenuItem::separator(),
            later("Record Values on Every Line", RecordValues),
            later("Visualize Program…", VisualizeProgram),
            MenuItem::separator(),
            later("Stop the Program", StopProgram),
            later("Stop Shell", StopShell),
            MenuItem::separator(),
            later("Configure Interpreter…", ConfigureInterpreter),
        ],
    )
}

fn tools_menu() -> Menu {
    let mut items = vec![
        later("Manage Packages…", ManagePackages),
        later("Open System Shell…", OpenSystemShell),
        later("Open PyDE Program Folder…", OpenProgramFolder),
    ];
    // macOS keeps Settings in the app menu.
    if !IS_MAC {
        items.extend([
            MenuItem::separator(),
            ready(platform::settings_label(), OpenSettings),
        ]);
    }
    menu("Tools", items)
}

fn help_menu() -> Menu {
    let mut items = vec![
        later("PyDE Help", ShowHelp),
        later("Version History", VersionHistory),
        MenuItem::separator(),
        later("Send Feedback…", SendFeedback),
        later("Check for Updates…", CheckForUpdates),
    ];
    // macOS keeps About in the app menu.
    if !IS_MAC {
        items.extend([MenuItem::separator(), ready("About PyDE", About)]);
    }
    menu("Help", items)
}

/// The app's shortcuts. They use each system's own keys, and the menus show
/// them next to their items. A shortcut for a command that is not built yet
/// is bound already, so the menus show it, but it does nothing.
pub fn key_bindings() -> Vec<KeyBinding> {
    let mut keys = vec![
        // File
        KeyBinding::new(primary!("n"), NewFile, None),
        KeyBinding::new(primary!("o"), Open, None),
        KeyBinding::new(primary!("w"), CloseFile, None),
        KeyBinding::new(primary!("s"), Save, None),
        KeyBinding::new(primary!("shift-s"), SaveAs, None),
        KeyBinding::new(primary!("alt-s"), SaveAll, None),
        KeyBinding::new(primary!("p"), Print, None),
        // Edit
        KeyBinding::new(primary!("]"), IndentLines, None),
        KeyBinding::new(primary!("["), DedentLines, None),
        KeyBinding::new(primary!("/"), ToggleComment, None),
        KeyBinding::new(primary!("g"), GoToLine, None),
        KeyBinding::new(primary!("f"), FindReplace, None),
        KeyBinding::new("ctrl-space", AutoComplete, None),
        KeyBinding::new(primary!("shift-space"), ParameterInfo, None),
        // View
        KeyBinding::new(primary!("="), IncreaseTextSize, None),
        KeyBinding::new(primary!("-"), DecreaseTextSize, None),
        // Run
        KeyBinding::new("f5", RunProgram, None),
        KeyBinding::new("ctrl-f5", DebugSlowly, None),
        KeyBinding::new("shift-f5", DebugFaster, None),
        KeyBinding::new("f6", StepOver, None),
        KeyBinding::new("f7", StepInto, None),
        KeyBinding::new("f8", StepOut, None),
        KeyBinding::new("ctrl-f2", StopProgram, None),
        // The app
        KeyBinding::new(primary!(","), OpenSettings, None),
    ];
    if IS_MAC {
        keys.extend([
            KeyBinding::new("cmd-t", NewTab, None),
            KeyBinding::new("cmd-q", Quit, None),
            KeyBinding::new("cmd-h", HideApp, None),
            KeyBinding::new("cmd-alt-h", HideOthers, None),
            KeyBinding::new("cmd-shift-w", CloseWindow, None),
            KeyBinding::new("cmd-m", Minimize, None),
            KeyBinding::new("ctrl-cmd-f", ToggleFullScreen, None),
        ]);
    } else {
        keys.extend([
            KeyBinding::new("alt-f4", Quit, None),
            KeyBinding::new("ctrl-shift-w", CloseWindow, None),
            KeyBinding::new("f11", ToggleFullScreen, None),
        ]);
    }
    keys
}

#[cfg(test)]
mod tests {
    use super::*;
    // `gpui_kit::*` brings GPUI's own `test` macro; these are plain tests.
    use core::prelude::v1::test;

    /// Every item of every menu, as (menu path, name, greyed out, ticked).
    fn flatten(menus: &[Menu]) -> Vec<(String, String, bool, bool)> {
        fn walk(path: &str, items: &[MenuItem], out: &mut Vec<(String, String, bool, bool)>) {
            for item in items {
                match item {
                    MenuItem::Action {
                        name,
                        disabled,
                        checked,
                        ..
                    } => out.push((path.to_string(), name.to_string(), *disabled, *checked)),
                    MenuItem::Submenu(menu) => {
                        walk(&format!("{path} > {}", menu.name), &menu.items, out)
                    }
                    _ => {}
                }
            }
        }
        let mut out = Vec::new();
        for menu in menus {
            walk(&menu.name, &menu.items, &mut out);
        }
        out
    }

    fn names(menus: &[Menu]) -> Vec<String> {
        flatten(menus).into_iter().map(|item| item.1).collect()
    }

    #[test]
    fn every_feature_of_main_has_a_menu_item() {
        let names = names(&menus(Mode::System));
        let expected = [
            "New File",
            "Open…",
            "No Recent Files",
            "Close File",
            "Close All Files",
            "Close Window",
            "Save",
            "Save As…",
            "Save Copy…",
            "Save All Files",
            "Move / Rename…",
            "Print…",
            "Undo",
            "Redo",
            "Cut",
            "Copy",
            "Paste",
            "Select All",
            "Indent Selected Lines",
            "Dedent Selected Lines",
            "Replace Tabs with Spaces",
            "Toggle Comment",
            "Comment Out",
            "Uncomment",
            "Go to Line…",
            "Find & Replace…",
            "Auto-complete",
            "Show Parameter Info",
            "Clear Shell",
            "Assistant",
            "Files",
            "Outline",
            "Program Tree",
            "TODO",
            "Notes",
            "Exception",
            "Stack",
            "Variables",
            "Heap",
            "Object Inspector",
            "Program Arguments",
            "Plotter",
            "Swap Output and Views",
            "Light",
            "Dark",
            "Same as my computer",
            "Increase Text Size",
            "Decrease Text Size",
            "Focus Editor",
            "Focus Shell",
            "Enter Full Screen",
            "Minimize",
            "Run Current Script",
            "Run in a Terminal Window",
            "Debug Slowly",
            "Debug Faster",
            "Step Over",
            "Step Into",
            "Step Out",
            "Run to Line",
            "Continue",
            "Record Values on Every Line",
            "Visualize Program…",
            "Stop the Program",
            "Stop Shell",
            "Configure Interpreter…",
            "Manage Packages…",
            "Open System Shell…",
            "Open PyDE Program Folder…",
            "PyDE Help",
            "Version History",
            "Send Feedback…",
            "Check for Updates…",
            "About PyDE",
            platform::settings_label(),
        ];
        for name in expected {
            assert!(names.iter().any(|n| n == name), "no menu item {name:?}");
        }
    }

    #[test]
    fn each_system_puts_quit_and_settings_in_its_own_place() {
        let menus = menus(Mode::System);
        let items = flatten(&menus);
        let place = |name: &str| {
            items
                .iter()
                .find(|item| item.1 == name)
                .map(|item| item.0.clone())
        };
        if IS_MAC {
            assert_eq!(menus[0].name, "PyDE");
            assert_eq!(place("Quit PyDE").as_deref(), Some("PyDE"));
            assert_eq!(place("Settings…").as_deref(), Some("PyDE"));
            assert_eq!(place("About PyDE").as_deref(), Some("PyDE"));
        } else {
            assert_eq!(menus[0].name, "File");
            assert_eq!(place("Exit").as_deref(), Some("File"));
            assert_eq!(place("Options…").as_deref(), Some("Tools"));
            assert_eq!(place("About PyDE").as_deref(), Some("Help"));
        }
        let titles: Vec<_> = menus.iter().map(|m| m.name.to_string()).collect();
        let tail = &titles[titles.len() - 6..];
        assert_eq!(tail, ["File", "Edit", "View", "Run", "Tools", "Help"]);
    }

    #[test]
    fn only_the_chosen_theme_is_ticked() {
        for mode in [Mode::Light, Mode::Dark, Mode::System] {
            let ticked: Vec<_> = flatten(&menus(mode))
                .into_iter()
                .filter(|item| item.3)
                .map(|item| item.1)
                .collect();
            assert_eq!(ticked, [mode.label()]);
        }
    }

    #[test]
    fn the_shell_commands_work_and_later_ones_are_greyed_out() {
        let items = flatten(&menus(Mode::System));
        let greyed = |name: &str| items.iter().find(|item| item.1 == name).unwrap().2;
        for name in ["Close Window", "Increase Text Size", "Light", "Copy"] {
            assert!(!greyed(name), "{name} should work");
        }
        for name in ["Save", "Run Current Script", "Manage Packages…", "Print…"] {
            assert!(greyed(name), "{name} is not built yet");
        }
    }

    #[test]
    fn no_two_shortcuts_share_a_key() {
        let keys = key_bindings();
        let mut seen = std::collections::HashSet::new();
        for binding in &keys {
            let text = format!("{:?}", binding.keystrokes());
            assert!(seen.insert(text.clone()), "{text} is bound twice");
        }
    }
}
