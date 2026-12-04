//! The app shell in a headless window: the commands that work in phase 3 do
//! what their menu items say, and the keyboard reaches them.

use gpui_kit::base::Root;
use gpui_kit::component::{ActiveTheme as _, WindowExt as _};
use gpui_kit::*;
use pyde_app::actions::*;
use pyde_app::workspace::Workspace;
use pyde_app::{appearance, platform};
use pyde_core::settings::Settings;
use pyde_core::theme::Mode;
// `gpui_kit::*` brings GPUI's own `test` macro; these are plain tests.
use core::prelude::v1::test;

/// A headless app with the PyDE shell set up, and its main window open.
fn open(settings: Settings) -> (Entity<Workspace>, VisualTestContext) {
    let mut cx = TestAppContext::single();
    cx.update(|cx| pyde_app::init(settings, false, cx));
    let workspace = std::cell::RefCell::new(None);
    let (_, window) = cx.add_window_view(|window, cx| {
        let view = cx.new(|cx| Workspace::new(window, cx));
        *workspace.borrow_mut() = Some(view.clone());
        Root::new(view, window, cx)
    });
    let window = window.clone();
    (
        workspace.into_inner().expect("the workspace was built"),
        window,
    )
}

#[test]
fn the_window_opens_with_the_editor_focused() {
    let (workspace, mut cx) = open(Settings::default());
    let focused = cx.update(|window, cx| {
        let editor = workspace.read(cx).editor().read(cx).focus_handle(cx);
        editor.is_focused(window)
    });
    assert!(focused, "a learner can type at once");
}

#[test]
fn the_app_moves_as_little_as_the_system_asks() {
    let (_, mut cx) = open(Settings::default());
    let reduced = cx.update(|_, cx| cx.reduce_motion());
    assert_eq!(reduced, platform::reduce_motion());
}

#[test]
fn the_theme_commands_switch_and_tick_the_theme() {
    let (_, mut cx) = open(Settings {
        theme: Mode::Light,
        ..Settings::default()
    });
    assert!(!cx.update(|_, cx| cx.theme().is_dark()));

    cx.dispatch_action(UseDark);
    cx.run_until_parked();
    cx.update(|_, cx| {
        assert_eq!(appearance::settings(cx).theme, Mode::Dark);
        assert!(cx.theme().is_dark());
    });

    cx.dispatch_action(UseLight);
    cx.run_until_parked();
    assert!(!cx.update(|_, cx| cx.theme().is_dark()));
}

#[test]
fn the_text_size_keys_change_the_code_font() {
    let (_, mut cx) = open(Settings::default());
    let start = cx.update(|_, cx| appearance::settings(cx).font_size);

    cx.simulate_keystrokes(pyde_app::primary!("="));
    cx.run_until_parked();
    cx.update(|_, cx| {
        assert_eq!(appearance::settings(cx).font_size, start + 1);
        assert_eq!(cx.theme().mono_font_size, px((start + 1) as f32));
    });

    cx.dispatch_action(DecreaseTextSize);
    cx.dispatch_action(DecreaseTextSize);
    cx.run_until_parked();
    assert_eq!(
        cx.update(|_, cx| appearance::settings(cx).font_size),
        start - 1
    );
}

#[test]
fn the_interface_size_scales_the_whole_window() {
    let (_, mut cx) = open(Settings {
        ui_scale: 150,
        ..Settings::default()
    });
    let size = cx.update(|_, cx| cx.theme().font_size);
    assert_eq!(size, px(appearance::BASE_SIZE * 1.5));
}

#[test]
fn the_assistant_can_be_hidden_and_shown() {
    let (workspace, mut cx) = open(Settings::default());
    assert!(cx.update(|_, cx| workspace.read(cx).assistant_open(cx)));
    cx.dispatch_action(ToggleAssistant);
    assert!(!cx.update(|_, cx| workspace.read(cx).assistant_open(cx)));
    cx.dispatch_action(ToggleAssistant);
    assert!(cx.update(|_, cx| workspace.read(cx).assistant_open(cx)));
}

#[test]
fn settings_open_the_way_the_system_expects() {
    let (_, mut cx) = open(Settings::default());
    cx.simulate_keystrokes(pyde_app::primary!(","));
    cx.run_until_parked();
    let dialog = cx.update(|window, cx| window.has_active_dialog(cx));
    match platform::settings_style() {
        // Windows and Linux: the Options dialog, over the window.
        platform::SettingsStyle::OkCancel => assert!(dialog, "Options opens as a dialog"),
        // macOS: a separate Settings window instead.
        platform::SettingsStyle::ApplyAtOnce => assert!(!dialog),
    }
}

#[test]
fn about_opens_a_dialog() {
    let (_, mut cx) = open(Settings::default());
    cx.dispatch_action(About);
    cx.run_until_parked();
    assert!(cx.update(|window, cx| window.has_active_dialog(cx)));
}
