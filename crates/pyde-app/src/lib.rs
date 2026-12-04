//! PyDE's window, built on GPUI and GPUI Kit.
//!
//! The app never talks to Python itself: everything about Python goes through
//! `pyde-core`. Everything that differs between systems is in [`platform`].

pub mod actions;
pub mod appearance;
pub mod components;
pub mod dialogs;
pub mod menus;
pub mod platform;
pub mod settings_form;
pub mod workspace;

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

/// Starts the app and opens its window.
pub fn run() {
    let mut settings = pyde_core::settings::load();
    if let Some(theme) = theme_from_args() {
        settings.theme = theme;
    }

    // Without the asset source, every icon (the window buttons too) is blank.
    let app = gpui_kit::application().with_assets(gpui_kit::assets::AllAssets);
    if platform::IS_MAC {
        // A Mac app stays open with no window; clicking the Dock icon brings
        // the workspace back.
        app.on_reopen(|cx| {
            if cx.windows().is_empty() {
                open_main_window(cx);
            }
        });
    }
    app.run(move |cx| {
        init(settings, true, cx);
        open_main_window(cx);
        cx.activate(true);
    });
}

/// Sets up everything but the window: GPUI Kit, the shortcuts, the themes,
/// the fonts, the menus and the commands that need no window. `persist`
/// says whether setting changes are saved; tests pass `false`.
pub fn init(settings: pyde_core::settings::Settings, persist: bool, cx: &mut App) {
    gpui_kit::init(cx);
    cx.bind_keys(menus::key_bindings());
    let theme = settings.theme;
    appearance::install(settings, persist, cx);
    appearance::set_menus(theme, cx);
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

fn open_main_window(cx: &mut App) {
    let options = platform::main_window_options(cx);
    if let Err(error) = gpui_kit::open_window(options, cx, |window, cx| {
        cx.new(|cx| workspace::Workspace::new(window, cx))
    }) {
        eprintln!("PyDE could not open its window: {error}");
        cx.quit();
    }
}
