//! The themes, the fonts and the learner's settings, applied to every window.
//!
//! The colours are in `themes/pyde.json`, in GPUI Kit's own theme format. A
//! test checks them against `pyde_core::theme`, so the window, the code and
//! the contrast checks in the core always agree.

use std::borrow::Cow;

use gpui_kit::component::theme::{Theme, ThemeMode, ThemeRegistry};
use gpui_kit::*;
use pyde_core::settings::Settings;
use pyde_core::theme::Mode;

use crate::{menus, platform};

/// PyDE Light and PyDE Dark.
pub const THEMES: &str = include_str!("../themes/pyde.json");

/// JetBrains Mono, in the weights the code colours use. It is bundled because
/// most learners' computers do not have it.
const FONTS: [&[u8]; 5] = [
    include_bytes!("../assets/fonts/JetBrainsMono-Regular.ttf"),
    include_bytes!("../assets/fonts/JetBrainsMono-Italic.ttf"),
    include_bytes!("../assets/fonts/JetBrainsMono-Medium.ttf"),
    include_bytes!("../assets/fonts/JetBrainsMono-Bold.ttf"),
    include_bytes!("../assets/fonts/JetBrainsMono-BoldItalic.ttf"),
];

/// The interface's base size at 100 %. GPUI Kit makes it the window's `rem`,
/// so every size given in `rem` grows with the "Interface size" setting.
pub const BASE_SIZE: f32 = 14.;

/// The learner's settings, shared by every window.
pub struct Prefs {
    pub settings: Settings,
    /// Whether changes are written to the settings file. Tests turn this
    /// off, so they never touch the learner's own settings.
    pub persist: bool,
}

impl Global for Prefs {}

/// The learner's settings.
pub fn settings(cx: &App) -> &Settings {
    &cx.global::<Prefs>().settings
}

/// Whether settings, the session and recent files are written to disk.
pub fn persist(cx: &App) -> bool {
    cx.try_global::<Prefs>().is_some_and(|prefs| prefs.persist)
}

/// Loads the fonts and the two themes, and remembers the settings.
pub fn install(settings: Settings, persist: bool, cx: &mut App) {
    let fonts = FONTS.iter().map(|font| Cow::Borrowed(*font)).collect();
    if let Err(error) = cx.text_system().add_fonts(fonts) {
        // The system's own monospace font takes over; the app still works.
        eprintln!("PyDE could not load its code font: {error}");
    }

    let registry = ThemeRegistry::global_mut(cx);
    registry
        .load_themes_from_str(THEMES)
        .expect("the bundled themes are valid");
    let light = registry.themes()["PyDE Light"].clone();
    let dark = registry.themes()["PyDE Dark"].clone();
    let theme = Theme::global_mut(cx);
    theme.light_theme = light;
    theme.dark_theme = dark;

    cx.set_global(Prefs { settings, persist });
    apply(cx);
}

/// Puts the current settings into effect: the theme, the fonts and the sizes.
pub fn apply(cx: &mut App) {
    let settings = settings(cx).clone();
    match settings.theme {
        Mode::Light => Theme::change(ThemeMode::Light, None, cx),
        Mode::Dark => Theme::change(ThemeMode::Dark, None, cx),
        Mode::System => Theme::sync_system_appearance(None, cx),
    }
    let scale = settings.ui_scale as f32 / 100.;
    // Changing the theme resets the fonts to the theme file's, so set them after.
    Theme::update(cx, |theme| {
        theme.font_family = platform::ui_font().into();
        theme.mono_font_family = platform::mono_font().into();
        theme.font_size = px(BASE_SIZE * scale);
        theme.mono_font_size = px(settings.font_size as f32 * scale);
    });
    cx.refresh_windows();
}

/// Changes the settings, saves them, and puts them into effect.
pub fn change(cx: &mut App, edit: impl FnOnce(&mut Settings)) {
    let mut settings = settings(cx).clone();
    edit(&mut settings);
    replace(settings, cx);
}

/// Replaces all the settings at once, as the Options dialog's OK does.
pub fn replace(settings: Settings, cx: &mut App) {
    let settings = settings.sanitized();
    let persist = cx.global::<Prefs>().persist;
    if persist && let Err(error) = pyde_core::settings::save(&settings) {
        eprintln!("PyDE could not save the settings: {error}");
    }
    cx.set_global(Prefs { settings, persist });
    apply(cx);
    menus::install(cx);
}

/// Follows the computer's light or dark setting, when the learner asked for that.
pub fn follow_system(cx: &mut App) {
    if settings(cx).theme == Mode::System {
        apply(cx);
    }
}

/// The text size one step bigger or smaller, within the allowed range.
pub fn step_text_size(size: u32, bigger: bool) -> u32 {
    let (min, max) = pyde_core::settings::FONT_SIZES;
    if bigger {
        (size + 1).min(max)
    } else {
        size.saturating_sub(1).max(min)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    // `gpui_kit::*` brings GPUI's own `test` macro; these are plain tests.
    use core::prelude::v1::test;
    use pyde_core::theme::{Color, DARK, LIGHT, Palette};
    use serde_json::Value;

    fn hex(colour: Color) -> String {
        format!("#{:02x}{:02x}{:02x}", colour.r, colour.g, colour.b)
    }

    fn theme(name: &str) -> Value {
        let set: Value = serde_json::from_str(THEMES).expect("the themes parse");
        set["themes"]
            .as_array()
            .unwrap()
            .iter()
            .find(|theme| theme["name"] == name)
            .cloned()
            .unwrap_or_else(|| panic!("no theme {name}"))
    }

    /// The colours of the window come from the same tokens as the core's.
    #[test]
    fn the_window_colours_match_the_core_palette() {
        for (name, palette) in [("PyDE Light", &LIGHT), ("PyDE Dark", &DARK)] {
            let theme = theme(name);
            let colors = &theme["colors"];
            let check = |key: &str, colour: Color| {
                assert_eq!(
                    colors[key].as_str(),
                    Some(hex(colour).as_str()),
                    "{name}: {key}"
                );
            };
            let Palette {
                background,
                surface,
                border,
                text,
                muted_text,
                accent,
                on_accent,
                error,
                warning,
                success,
                ..
            } = palette.clone();
            check("background", background);
            check("foreground", text);
            check("border", border);
            check("muted.foreground", muted_text);
            check("primary.background", accent);
            check("primary.foreground", on_accent);
            check("ring", accent);
            check("link", accent);
            check("danger.background", error);
            check("warning.background", warning);
            check("success.background", success);
            check("title_bar.background", surface);
            check("status_bar.background", surface);
            check("tab_bar.background", surface);
            check("sidebar.background", surface);
            assert_eq!(theme["mode"] == "dark", palette.dark, "{name}: mode");
        }
    }

    /// GPUI Kit edges a menu with a faint ring only. In the dark theme that
    /// ring is lost against chrome of the same colour, so a menu sits a step
    /// lighter than the title band and the views it opens over.
    #[test]
    fn dark_menus_stand_apart_from_the_chrome() {
        let theme = theme("PyDE Dark");
        let colors = &theme["colors"];
        let menu = colors["popover.background"].as_str().unwrap();
        assert_ne!(menu, hex(DARK.surface));
        assert_ne!(menu, hex(DARK.background));
        assert_ne!(menu, colors["secondary.background"].as_str().unwrap());
    }

    /// The code colours of the editor come from the core's syntax tokens.
    #[test]
    fn the_code_colours_match_the_core_palette() {
        for (name, palette) in [("PyDE Light", &LIGHT), ("PyDE Dark", &DARK)] {
            let theme = theme(name);
            let syntax = &theme["highlight"]["syntax"];
            let code = &palette.syntax;
            let check = |key: &str, colour: Color| {
                assert_eq!(
                    syntax[key]["color"].as_str(),
                    Some(hex(colour).as_str()),
                    "{name}: {key}"
                );
            };
            check("keyword", code.keyword);
            check("function", code.call);
            check("string", code.string);
            check("number", code.number);
            check("operator", code.operator);
            check("variable", code.name);
            check("comment", code.comment);
            check("type", code.class);
            assert_eq!(syntax["comment"]["font_style"], "italic");
            assert_eq!(
                theme["highlight"]["editor.background"].as_str(),
                Some(hex(palette.background).as_str())
            );
        }
    }

    #[test]
    fn the_text_size_stays_in_range() {
        let (min, max) = pyde_core::settings::FONT_SIZES;
        assert_eq!(step_text_size(15, true), 16);
        assert_eq!(step_text_size(15, false), 14);
        assert_eq!(step_text_size(max, true), max);
        assert_eq!(step_text_size(min, false), min);
    }
}
