//! The themes, the fonts and the learner's settings, applied to every window.
//!
//! The colours are in `themes/pyde.json`, in GPUI Kit's own theme format. A
//! test checks them against `pyde_core::theme`, so the window, the code and
//! the contrast checks in the core always agree.

use std::borrow::Cow;

use gpui_kit::component::highlighter::LanguageRegistry;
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

/// Inter, the interface font PyDE 0.3.3 drew Windows and Linux in, with every
/// weight from Thin to Black in one file. Its capitals sit in the middle of
/// its line, so a label sits in the middle of its button. Segoe UI's sit
/// almost a pixel low. macOS keeps its own font, as 0.3.3 did.
#[cfg(not(target_os = "macos"))]
const UI_FONT: Option<&[u8]> = Some(include_bytes!("../assets/fonts/InterVariable.ttf"));
#[cfg(target_os = "macos")]
const UI_FONT: Option<&[u8]> = None;

/// What PyDE 0.3.3 coloured that the stock Python query leaves plain: the
/// quote marks of a string, drawn bold so a string's ends are easy to find,
/// and escapes such as `\n`.
///
/// The highlighter lets a later capture of a smaller range win over the
/// string around it, so the quote marks go after the stock query. Of two
/// captures of the same range the first wins, and the stock query names an
/// escape `@escape`, which no theme colours, so escapes go before it.
const PYTHON_QUOTES: &str = "
(string_start) @string.special.symbol
(string_end) @string.special.symbol
";
const PYTHON_ESCAPES: &str = "(escape_sequence) @string.escape\n";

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
    let fonts = FONTS
        .iter()
        .chain(UI_FONT.iter())
        .map(|font| Cow::Borrowed(*font))
        .collect();
    if let Err(error) = cx.text_system().add_fonts(fonts) {
        // The system's own fonts take over; the app still works.
        eprintln!("PyDE could not load its fonts: {error}");
    }
    extend_python_highlights();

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

/// Adds PyDE's own captures to the Python grammar. The registry is shared by
/// every window and every test in a process, so this runs once.
fn extend_python_highlights() {
    let registry = LanguageRegistry::singleton();
    let Some(mut python) = registry.language("python") else {
        return;
    };
    if python.highlights.contains("string_start") {
        return;
    }
    python.highlights = format!("{PYTHON_ESCAPES}{}\n{PYTHON_QUOTES}", python.highlights).into();
    registry.register("python", &python);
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
        // PyDE 0.3.3 raised a dialog 8 px as it faded in, and slid a panel 16 px.
        theme.motion.distance_short = crate::components::u(8.);
        theme.motion.distance_medium = crate::components::u(16.);
        // A learner should see at a glance that there is more to read, so a
        // scroll bar stays in view instead of showing only while scrolling.
        theme.scrollbar_mode = gpui_kit::component::scroll::ScrollbarMode::Always;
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
            // As in PyDE 0.3.3: words that do something are bold, names medium.
            for key in ["keyword", "function", "number", "boolean", "operator"] {
                assert_eq!(syntax[key]["font_weight"], 700, "{name}: {key}");
            }
            assert_eq!(syntax["variable"]["font_weight"], 500, "{name}");
            assert_eq!(
                theme["highlight"]["editor.background"].as_str(),
                Some(hex(palette.background).as_str())
            );
        }
    }

    /// A string's quote marks are bold and its escapes coloured, while the
    /// words inside stay in the plain string style.
    #[test]
    fn python_strings_show_bold_quotes_and_coloured_escapes() {
        use gpui_kit::component::Rope;
        use gpui_kit::component::highlighter::{HighlightTheme, SyntaxHighlighter};

        extend_python_highlights();
        let code = "name = \"a\\nb\"\n";
        let mut highlighter = SyntaxHighlighter::new("python");
        highlighter.update(None, &Rope::from_str(code), None);
        let light: HighlightTheme = serde_json::from_value(serde_json::json!({
            "name": "PyDE Light",
            "appearance": "light",
            "style": theme("PyDE Light")["highlight"],
        }))
        .expect("the highlight theme parses");
        let styles = highlighter.styles(&(0..code.len()), &light);
        let at = |offset: usize| {
            styles
                .iter()
                .rev()
                .find(|(range, _)| range.contains(&offset))
                .map(|(_, style)| *style)
                .unwrap_or_default()
        };
        let open = code.find('"').unwrap();
        let close = code.rfind('"').unwrap();
        let escape = code.find('\\').unwrap();
        let inside = open + 1;
        assert_eq!(at(open).font_weight, Some(FontWeight::BOLD), "{styles:?}");
        assert_eq!(at(close).font_weight, Some(FontWeight::BOLD), "{styles:?}");
        assert_ne!(at(inside).font_weight, Some(FontWeight::BOLD), "{styles:?}");
        assert_eq!(at(inside).color, at(open).color, "{styles:?}");
        assert_ne!(at(escape).color, at(inside).color, "{styles:?}");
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
