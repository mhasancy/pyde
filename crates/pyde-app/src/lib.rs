//! PyDE's window, built on GPUI and GPUI Kit.
//!
//! The app never talks to Python itself: everything about Python goes through
//! `pyde-core`. Everything that differs between systems is in [`platform`].

pub mod about;
pub mod actions;
pub mod appearance;
pub mod assistant;
pub mod code_help;
pub mod components;
pub mod console;
pub mod dialogs;
pub mod document;
pub mod field;
pub mod focus;
pub mod menus;
pub mod motion;
pub mod output;
pub mod panels;
pub mod platform;
pub mod recents;
pub mod settings_form;
pub mod tools;
pub mod workspace;

use std::path::PathBuf;

use futures::StreamExt as _;
use gpui_kit::*;
use pyde_core::theme::Mode;

use crate::actions::*;
use crate::appearance::step_text_size;

/// `--theme light` or `--theme dark` starts in that theme for this run only,
/// so a script can take screenshots of both without changing the settings.
fn theme_from_args() -> Option<Mode> {
    let mut args = std::env::args().skip_while(|arg| arg != "--theme");
    match args.nth(1).as_deref() {
        Some("light") => Some(Mode::Light),
        Some("dark") => Some(Mode::Dark),
        _ => None,
    }
}

/// The Python files named on the command line, to open at start. Anything
/// after `--theme` is that flag's value, not a file.
fn files_from_args() -> Vec<PathBuf> {
    files_in(std::env::args().skip(1))
}

fn files_in(mut args: impl Iterator<Item = String>) -> Vec<PathBuf> {
    let mut files = Vec::new();
    while let Some(arg) = args.next() {
        if arg == "--theme" {
            args.next();
        } else if !arg.starts_with("--") {
            // A program runs in its own folder, so a path relative to where
            // PyDE was started would point at the wrong place there.
            let path = PathBuf::from(arg);
            files.push(std::path::absolute(&path).unwrap_or(path));
        }
    }
    files
}

/// Starts the app and opens its window.
pub fn run() {
    // Before anything looks for Python: an installed PyDE carries its own.
    pyde_core::bundled::locate();
    let mut settings = pyde_core::settings::load();
    if let Some(theme) = theme_from_args() {
        settings.theme = theme;
    }

    // Without the asset source, every icon (the window buttons too) is blank.
    let app = gpui_kit::application().with_assets(gpui_kit::assets::AllAssets);
    // A Mac names the files opened from Finder this way, not on the command
    // line. The callback has no app to work with, so it passes them on.
    let (opened, mut to_open) = futures::channel::mpsc::unbounded();
    app.on_open_urls(move |urls| {
        opened.unbounded_send(urls).ok();
    });
    if platform::IS_MAC {
        // A Mac app stays open with no window; clicking the Dock icon brings
        // the workspace back.
        app.on_reopen(|cx| {
            if cx.windows().is_empty() {
                open_main_window(Vec::new(), cx);
            }
        });
    }
    app.run(move |cx| {
        init(settings, true, cx);
        open_main_window(files_from_args(), cx);
        cx.activate(true);
        cx.spawn(async move |cx| {
            while let Some(urls) = to_open.next().await {
                let files = urls.iter().filter_map(|url| file_from_url(url)).collect();
                cx.update(|cx| open_files(files, cx));
            }
        })
        .detach();
    });
}

/// The path in a `file://` address.
fn file_from_url(url: &str) -> Option<PathBuf> {
    let path = url.strip_prefix("file://")?;
    let mut bytes = Vec::new();
    let mut rest = path.bytes();
    while let Some(byte) = rest.next() {
        if byte == b'%' {
            let digits = [rest.next()?, rest.next()?];
            let digits = std::str::from_utf8(&digits).ok()?;
            bytes.push(u8::from_str_radix(digits, 16).ok()?);
        } else {
            bytes.push(byte);
        }
    }
    String::from_utf8(bytes).ok().map(PathBuf::from)
}

/// Sets up everything but the window: GPUI Kit, the shortcuts, the themes,
/// the fonts, the menus and the commands that need no window. `persist`
/// says whether setting changes are saved; tests pass `false`.
pub fn init(settings: pyde_core::settings::Settings, persist: bool, cx: &mut App) {
    gpui_kit::init(cx);
    cx.set_reduce_motion(platform::reduce_motion());
    cx.bind_keys(menus::key_bindings());
    appearance::install(settings, persist, cx);
    recents::install(cx);
    panels::install(cx);
    menus::install(cx);
    register_app_actions(cx);
}

/// The commands that need no window.
fn register_app_actions(cx: &mut App) {
    cx.on_action(|_: &Quit, cx| cx.quit());
    cx.on_action(|_: &HideApp, cx| cx.hide());
    cx.on_action(|_: &HideOthers, cx| cx.hide_other_apps());
    cx.on_action(|_: &ShowAll, cx| cx.unhide_other_apps());
    cx.on_action(|_: &UseLight, cx| appearance::change(cx, |s| s.theme = Mode::Light));
    cx.on_action(|_: &UseDark, cx| appearance::change(cx, |s| s.theme = Mode::Dark));
    cx.on_action(|_: &UseSystem, cx| appearance::change(cx, |s| s.theme = Mode::System));
    cx.on_action(|_: &IncreaseTextSize, cx| {
        appearance::change(cx, |s| s.font_size = step_text_size(s.font_size, true))
    });
    cx.on_action(|_: &DecreaseTextSize, cx| {
        appearance::change(cx, |s| s.font_size = step_text_size(s.font_size, false))
    });

    for view in panels::ViewId::ALL {
        register_view_action(view, cx);
    }
    cx.on_action(|_: &ToggleOutput, cx| {
        panels::change(cx, |layout| layout.output_open = !layout.output_open)
    });
    cx.on_action(|_: &SwapPanels, cx| {
        panels::change(cx, |layout| layout.swapped = !layout.swapped)
    });

    if platform::IS_MAC {
        // With no window open, Settings still opens from the app menu.
        cx.on_action(|_: &OpenSettings, cx| settings_form::open_window(cx));
    } else {
        // Windows and Linux apps end when their last window closes.
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
    }
}

/// The View > Views item of one view. Each has an action of its own, so the
/// system's menu bar can name it.
fn register_view_action(view: panels::ViewId, cx: &mut App) {
    macro_rules! on {
        ($($action:ident => $id:ident),+) => {
            match view {
                $(panels::ViewId::$id => cx.on_action(|_: &$action, cx| {
                    panels::toggle(panels::ViewId::$id, cx)
                }),)+
            };
        };
    }
    on!(
        ToggleAssistant => Assistant,
        ShowBirdseye => Birdseye,
        ShowFiles => Files,
        ShowOutline => Outline,
        ShowProgramTree => ProgramTree,
        ShowTodo => Todo,
        ShowException => Exception,
        ShowStack => Stack,
        ShowVariables => Variables,
        ShowHeap => Heap,
        ShowInspector => Inspector,
        ShowArguments => Arguments,
        ShowPlotter => Plotter
    );
}

/// Opens the workspace window, with `files` (as named on the command line)
/// opened in it.
pub fn open_main_window(files: Vec<PathBuf>, cx: &mut App) {
    let options = platform::main_window_options(cx);
    if let Err(error) = gpui_kit::open_window(options, cx, |window, cx| {
        let handle = window.window_handle();
        let workspace = cx.new(|cx| {
            // The files open once the window is whole: a file that cannot be
            // read is reported in a notification, which needs the window's
            // root, and that is built around this view after it returns.
            cx.defer_in(
                window,
                move |workspace: &mut workspace::Workspace, window, cx| {
                    workspace.open_paths(files, window, cx)
                },
            );
            workspace::Workspace::new(window, cx)
        });
        cx.set_global(MainWindow(handle, workspace.downgrade()));
        workspace
    }) {
        eprintln!("PyDE could not open its window: {error}");
        cx.quit();
    }
}

/// The window the system's "open this file" requests go to.
struct MainWindow(AnyWindowHandle, WeakEntity<workspace::Workspace>);

impl Global for MainWindow {}

/// Opens files in the window there is, or in a new one.
fn open_files(files: Vec<PathBuf>, cx: &mut App) {
    let main = cx
        .try_global::<MainWindow>()
        .map(|main| (main.0, main.1.clone()));
    let shown = main.is_some_and(|(handle, workspace)| {
        let files = files.clone();
        handle
            .update(cx, |_, window, cx| {
                window.activate_window();
                workspace
                    .update(cx, |this, cx| this.open_paths(files, window, cx))
                    .is_ok()
            })
            .unwrap_or(false)
    });
    if !shown {
        open_main_window(files, cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    // `gpui_kit::*` brings GPUI's own `test` macro; these are plain tests.
    use core::prelude::v1::test;

    #[test]
    fn files_named_on_the_command_line_become_whole_paths() {
        let args = ["--theme", "dark", "examples/loops.py"].map(String::from);
        let files = files_in(args.into_iter());
        assert_eq!(files.len(), 1);
        assert!(files[0].is_absolute(), "{:?}", files[0]);
        assert!(files[0].ends_with("examples/loops.py"));
    }
}
