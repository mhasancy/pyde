//! The menus and the shortcuts.
//!
//! Every item from `main` is here. One that is not built yet is greyed out,
//! so the learner sees the whole app from the start and nothing moves later.

use std::path::PathBuf;

use gpui_kit::component::GlobalState;
use gpui_kit::component::input::{
    Copy, Cut, Indent, Outdent, Paste, Redo, SelectAll, ShowCompletions, ShowHover, Undo,
};
use gpui_kit::*;
use pyde_core::layout::Layout;
use pyde_core::theme::Mode;

use crate::actions::*;
use crate::panels::{self, ViewId};
use crate::platform::{self, IS_MAC};
use crate::{appearance, primary, recents};

/// The key context of the code editor and of every text field. Shortcuts the
/// editor would otherwise take for itself are bound here too, after GPUI
/// Kit's own, so PyDE's win.
const INPUT: Option<&str> = Some("Input");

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

/// Sets the menus from the current theme and recent files. The drawn menu
/// bar on Windows and Linux reads the same list as the system menu bar on
/// macOS.
pub fn install(cx: &mut App) {
    let theme = appearance::settings(cx).theme;
    let recent = recents::list(cx).to_vec();
    let layout = panels::layout(cx).clone();
    cx.set_menus(menus(theme, &recent, &layout));
    let owned = cx.get_menus().unwrap_or_default();
    GlobalState::global_mut(cx).set_app_menus(owned);
}

/// The app's menus for this system, with the theme choice ticked.
pub fn menus(theme: Mode, recent: &[PathBuf], layout: &Layout) -> Vec<Menu> {
    let mut all = Vec::new();
    if IS_MAC {
        all.push(app_menu());
    }
    all.extend([
        file_menu(recent),
        edit_menu(),
        view_menu(theme, layout),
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

/// The Recent Files submenu: each file by name, with its folder.
fn recent_menu(recent: &[PathBuf]) -> Menu {
    if recent.is_empty() {
        return menu(
            "Recent Files",
            vec![later("No Recent Files", NoRecentFiles)],
        );
    }
    let mut items: Vec<MenuItem> = recent
        .iter()
        .map(|path| {
            let name = path
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_else(|| path.display().to_string());
            let folder = path
                .parent()
                .map(|folder| folder.display().to_string())
                .unwrap_or_default();
            let label = if folder.is_empty() {
                name
            } else {
                format!("{name}  ({folder})")
            };
            MenuItem::action(
                label,
                OpenRecent {
                    path: path.display().to_string().into(),
                },
            )
        })
        .collect();
    items.extend([
        MenuItem::separator(),
        ready("Clear Recent Files", ClearRecentFiles),
    ]);
    menu("Recent Files", items)
}

fn file_menu(recent: &[PathBuf]) -> Menu {
    let mut items = vec![ready("New File", NewFile)];
    if IS_MAC {
        items.push(ready("New Tab", NewTab));
    }
    items.extend([
        ready("Open…", Open),
        MenuItem::submenu(recent_menu(recent)),
        MenuItem::separator(),
        ready("Close File", CloseFile),
        ready("Close All Files", CloseAllFiles),
        ready("Close Window", CloseWindow),
        MenuItem::separator(),
        ready("Save", Save),
        ready("Save As…", SaveAs),
        ready("Save Copy…", SaveCopy),
        ready("Save All Files", SaveAll),
        ready("Move / Rename…", MoveRename),
        MenuItem::separator(),
        ready("Print…", Print),
        MenuItem::separator(),
        ready("Next File", NextFile),
        ready("Previous File", PreviousFile),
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
            ready("Indent Selected Lines", Indent),
            ready("Dedent Selected Lines", Outdent),
            ready("Replace Tabs with Spaces", ReplaceTabs),
            ready("Toggle Comment", ToggleComment),
            ready("Comment Out", CommentOut),
            ready("Uncomment", Uncomment),
            MenuItem::separator(),
            ready("Go to Line…", GoToLine),
            ready("Find & Replace…", FindReplace),
            ready("Auto-complete", ShowCompletions),
            ready("Show Parameter Info", ShowHover),
            MenuItem::separator(),
            ready("Clear Shell", ClearShell),
        ],
    )
}

fn view_menu(theme: Mode, layout: &Layout) -> Menu {
    let open = panels::open_views(layout);
    let mut views = Vec::new();
    for view in ViewId::ALL {
        // The views about the last run come after those about the files.
        if view == ViewId::Exception {
            views.push(MenuItem::separator());
        }
        views.push(
            MenuItem::Action {
                name: view.label().into(),
                action: view.toggle_action(),
                os_action: None,
                checked: false,
                disabled: false,
            }
            .checked(open.contains(&view)),
        );
    }
    let views = menu("Views", views);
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
            ready("Output and Shell", ToggleOutput).checked(layout.output_open),
            ready("Swap Output and Views", SwapPanels).checked(layout.swapped),
            MenuItem::separator(),
            MenuItem::submenu(themes),
            ready("Increase Text Size", IncreaseTextSize),
            ready("Decrease Text Size", DecreaseTextSize),
            MenuItem::separator(),
            ready("Focus Editor", FocusEditor),
            ready("Focus Shell", FocusShell),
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
            ready("Run Current Script", RunProgram),
            ready("Run in a Terminal Window", RunInTerminal),
            MenuItem::separator(),
            ready("Debug Slowly", DebugSlowly),
            ready("Debug Faster", DebugFaster),
            ready("Step Over", StepOver),
            ready("Step Into", StepInto),
            ready("Step Out", StepOut),
            ready("Run to Line", RunToLine),
            ready("Continue", Continue),
            MenuItem::separator(),
            ready("Record Values on Every Line", RecordValues),
            ready("Visualize Program…", VisualizeProgram),
            MenuItem::separator(),
            ready("Stop the Program", StopProgram),
            ready("Stop Shell", StopShell),
            MenuItem::separator(),
            ready("Configure Interpreter…", ConfigureInterpreter),
        ],
    )
}

fn tools_menu() -> Menu {
    let mut items = vec![
        ready("Manage Packages…", ManagePackages),
        ready("Open System Shell…", OpenSystemShell),
        ready("Open PyDE Program Folder…", OpenProgramFolder),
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
        ready("PyDE Help", ShowHelp),
        ready("Version History", VersionHistory),
        MenuItem::separator(),
        ready("Send Feedback…", SendFeedback),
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
        KeyBinding::new("ctrl-tab", NextFile, None),
        KeyBinding::new("ctrl-shift-tab", PreviousFile, None),
        KeyBinding::new(primary!("w"), CloseFile, None),
        KeyBinding::new(primary!("s"), Save, None),
        KeyBinding::new(primary!("shift-s"), SaveAs, None),
        KeyBinding::new(primary!("alt-s"), SaveAll, None),
        KeyBinding::new(primary!("p"), Print, None),
        // Edit. Indent and Dedent are the editor's own Ctrl+] and Ctrl+[.
        KeyBinding::new(primary!("/"), ToggleComment, None),
        KeyBinding::new("alt-3", CommentOut, None),
        KeyBinding::new("alt-4", Uncomment, None),
        KeyBinding::new(primary!("g"), GoToLine, None),
        KeyBinding::new(primary!("f"), FindReplace, None),
        KeyBinding::new(primary!("f"), FindReplace, INPUT),
        KeyBinding::new("ctrl-space", ShowCompletions, INPUT),
        KeyBinding::new(primary!("shift-space"), ShowHover, INPUT),
        KeyBinding::new("f3", FindNext, None),
        KeyBinding::new("shift-f3", FindPrevious, None),
        KeyBinding::new("escape", CloseFind, Some("FindBar > Input")),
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
        KeyBinding::new(primary!("f8"), RunToLine, None),
        KeyBinding::new(primary!("f12"), Continue, None),
        KeyBinding::new("ctrl-f2", StopProgram, None),
        // Ctrl+D ends input in a terminal too.
        KeyBinding::new("ctrl-d", EndInput, Some("ConsoleInput")),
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
            // The editor would open its own plain search on Ctrl+H.
            KeyBinding::new("ctrl-h", FindReplace, INPUT),
            KeyBinding::new("ctrl-shift-w", CloseWindow, None),
            KeyBinding::new("f11", ToggleFullScreen, None),
            // On a Mac, Cmd+T is New Tab.
            KeyBinding::new("ctrl-t", RunInTerminal, None),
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
        let names = names(&menus(Mode::System, &[], &Layout::default()));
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
            "Bird's Eye Trace",
            "Output and Shell",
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
        let menus = menus(Mode::System, &[], &Layout::default());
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
            let ticked: Vec<_> = flatten(&menus(mode, &[], &Layout::default()))
                .into_iter()
                .filter(|item| item.3 && item.0.ends_with("Theme"))
                .map(|item| item.1)
                .collect();
            assert_eq!(ticked, [mode.label()]);
        }
    }

    #[test]
    fn the_built_commands_work_and_later_ones_are_greyed_out() {
        let items = flatten(&menus(Mode::System, &[], &Layout::default()));
        let greyed = |name: &str| items.iter().find(|item| item.1 == name).unwrap().2;
        let built = [
            "Close Window",
            "Increase Text Size",
            "Light",
            "Copy",
            "Save",
            "Print…",
            "Find & Replace…",
            "Auto-complete",
            "Run Current Script",
            "Debug Slowly",
            "Step Over",
            "Stop the Program",
            "Focus Shell",
            "Record Values on Every Line",
            "Manage Packages…",
            "PyDE Help",
            "Files",
        ];
        for name in built {
            assert!(!greyed(name), "{name} should work");
        }
        // Updates come with the installers, in phase 8.
        for name in ["Check for Updates…", "No Recent Files"] {
            assert!(greyed(name), "{name} is not built yet");
        }
    }

    #[test]
    fn recent_files_are_listed_with_a_way_to_clear_them() {
        let recent = [PathBuf::from("lessons").join("loops.py")];
        let items = flatten(&menus(Mode::System, &recent, &Layout::default()));
        let in_recent: Vec<_> = items
            .iter()
            .filter(|item| item.0.ends_with("Recent Files"))
            .map(|item| item.1.as_str())
            .collect();
        assert_eq!(in_recent, ["loops.py  (lessons)", "Clear Recent Files"]);
    }

    #[test]
    fn no_two_shortcuts_share_a_key() {
        let keys = key_bindings();
        let mut seen = std::collections::HashSet::new();
        for binding in &keys {
            let text = format!("{:?} in {:?}", binding.keystrokes(), binding.predicate());
            assert!(seen.insert(text.clone()), "{text} is bound twice");
        }
    }
}
