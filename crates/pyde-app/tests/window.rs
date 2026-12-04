//! Checks the app draws without a screen and without panicking.
//!
//! The whole window is drawn into an off-screen context, so a mistake in the
//! layout, the theme or the editor is caught by the test suite.

use egui::{Context, Pos2, RawInput, Rect, Vec2};

use pyde_app::app::PyDeApp;

fn draw_once(app: &mut PyDeApp, size: Vec2) -> usize {
    let context = Context::default();
    let input = RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
        ..Default::default()
    };
    let mut output = context.run_ui(input, |ui| {
        app.draw(ui);
    });
    // The textures belong to the window manager, which is not here.
    output.textures_delta.clear();
    output.shapes.len()
}

#[test]
fn the_window_draws() {
    let mut app = PyDeApp::new();
    let shapes = draw_once(&mut app, Vec2::new(1280.0, 800.0));
    assert!(shapes > 50, "the window drew {shapes} shapes");
}

#[test]
fn the_window_draws_in_every_theme() {
    for mode in [pyde_core::theme::Mode::Light, pyde_core::theme::Mode::Dark] {
        let mut app = PyDeApp::new();
        app.theme.mode = mode;
        app.settings.theme = app.theme.clone();
        let dark = mode == pyde_core::theme::Mode::Dark;
        app.system_dark = dark;
        app.palette = pyde_app::app::build_palette(&app.theme, dark);
        let shapes = draw_once(&mut app, Vec2::new(1280.0, 800.0));
        assert!(shapes > 50, "the window drew {shapes} shapes");
    }
}

#[test]
fn the_window_draws_with_the_views_swapped() {
    let mut app = PyDeApp::new();
    app.swapped = true;
    let shapes = draw_once(&mut app, Vec2::new(1280.0, 800.0));
    assert!(shapes > 50, "the window drew {shapes} shapes");
}

#[test]
fn the_window_draws_a_small_size() {
    let mut app = PyDeApp::new();
    let shapes = draw_once(&mut app, Vec2::new(720.0, 460.0));
    assert!(shapes > 50, "the window drew {shapes} shapes");
}

#[test]
fn the_words_the_program_gets_are_split() {
    assert_eq!(pyde_app::app::split_args(""), Vec::<String>::new());
    assert_eq!(pyde_app::app::split_args("a b c"), ["a", "b", "c"]);
    assert_eq!(
        pyde_app::app::split_args("5 --fast \"my file.txt\""),
        ["5", "--fast", "my file.txt"]
    );
    assert_eq!(pyde_app::app::split_args("  a   b  "), ["a", "b"]);
    assert_eq!(pyde_app::app::split_args("'one two'"), ["one two"]);
}
