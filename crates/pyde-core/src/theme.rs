//! The colours of the app: one Light theme and one Dark theme.
//!
//! The values are the ones in `docs/DESIGN.md`. The window and the code take
//! their colours from the same set, so they always match.

use serde::{Deserialize, Deserializer, Serialize};

/// A colour, with eight bits per channel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color {
    /// A colour from its channels.
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    /// The same colour with another alpha.
    pub fn with_alpha(self, alpha: u8) -> Self {
        Self { a: alpha, ..self }
    }

    /// The relative luminance, as used by the contrast formula.
    pub fn luminance(self) -> f32 {
        let channel = |value: u8| -> f32 {
            let value = value as f32 / 255.0;
            if value <= 0.03928 {
                value / 12.92
            } else {
                ((value + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * channel(self.r) + 0.7152 * channel(self.g) + 0.0722 * channel(self.b)
    }

    /// The contrast ratio between two colours, from 1 to 21.
    pub fn contrast(self, other: Self) -> f32 {
        let a = self.luminance();
        let b = other.luminance();
        let (lighter, darker) = if a > b { (a, b) } else { (b, a) };
        (lighter + 0.05) / (darker + 0.05)
    }
}

/// Which theme the learner asked for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Light,
    Dark,
    /// Follow the computer's own setting.
    #[default]
    System,
}

impl Mode {
    /// The name shown in menus and settings.
    pub fn label(self) -> &'static str {
        match self {
            Mode::Light => "Light",
            Mode::Dark => "Dark",
            Mode::System => "Same as my computer",
        }
    }

    /// Whether the dark theme applies, given the computer's setting.
    pub fn is_dark(self, system_dark: bool) -> bool {
        match self {
            Mode::Light => false,
            Mode::Dark => true,
            Mode::System => system_dark,
        }
    }
}

impl<'de> Deserialize<'de> for Mode {
    // Why by hand: older settings files hold an object such as
    // `{"mode": "dark", "dark": "mocha", ...}`, and an unknown value must not
    // throw away the learner's other settings.
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        let name = value
            .as_str()
            .or_else(|| value.get("mode").and_then(serde_json::Value::as_str));
        Ok(match name {
            Some("light") => Mode::Light,
            Some("dark") => Mode::Dark,
            _ => Mode::System,
        })
    }
}

/// The colours of the code.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Syntax {
    pub keyword: Color,
    pub call: Color,
    pub string: Color,
    pub number: Color,
    pub operator: Color,
    pub name: Color,
    pub comment: Color,
    pub class: Color,
}

/// Every colour of one theme.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Palette {
    pub dark: bool,
    /// Behind the editor and the output.
    pub background: Color,
    /// Behind the title band, tab strip, panel headers and status bar.
    pub surface: Color,
    /// Lines that divide the panels.
    pub border: Color,
    /// The fill of a button or an input.
    pub control: Color,
    pub text: Color,
    pub muted_text: Color,
    /// The primary action, the selected item, focus rings and links.
    pub accent: Color,
    /// Text that sits on the accent.
    pub on_accent: Color,
    pub error: Color,
    pub warning: Color,
    pub success: Color,
    pub syntax: Syntax,
}

const fn hex(value: u32) -> Color {
    Color::rgb(
        ((value >> 16) & 0xff) as u8,
        ((value >> 8) & 0xff) as u8,
        (value & 0xff) as u8,
    )
}

/// The Light theme.
pub const LIGHT: Palette = Palette {
    dark: false,
    background: hex(0xffffff),
    surface: hex(0xf2f5f9),
    border: hex(0xdce2eb),
    control: hex(0xdce2eb),
    text: hex(0x202c3a),
    muted_text: hex(0x526173),
    accent: hex(0x285abb),
    on_accent: hex(0xffffff),
    error: hex(0xc91038),
    warning: hex(0x885b1e),
    success: hex(0x347227),
    // PyDE 0.3.3's code colours: Catppuccin Latte hues, made vivid and then
    // darkened just enough to read on white.
    syntax: Syntax {
        keyword: hex(0x6f00ff),
        call: hex(0x0063d0),
        string: hex(0x167900),
        number: hex(0xb24100),
        operator: hex(0x00709c),
        name: hex(0x1d1d1f),
        comment: hex(0xa1a1a3),
        class: hex(0x965700),
    },
};

/// The Dark theme.
pub const DARK: Palette = Palette {
    dark: true,
    background: hex(0x171d26),
    surface: hex(0x202833),
    border: hex(0x343f50),
    control: hex(0x435064),
    text: hex(0xf2f5f9),
    muted_text: hex(0xbdcada),
    accent: hex(0x90b6ff),
    on_accent: hex(0x131d2b),
    error: hex(0xf390ac),
    warning: hex(0xf9e2af),
    success: hex(0xa6e3a1),
    // PyDE 0.3.3's code colours: Catppuccin Mocha hues on the macOS dark grey.
    syntax: Syntax {
        keyword: hex(0xcba6f7),
        call: hex(0x5eabff),
        string: hex(0xa6e3a1),
        number: hex(0xfab387),
        operator: hex(0x89dceb),
        name: hex(0xf5f5f7),
        comment: hex(0x6d6d70),
        class: hex(0xf9e2af),
    },
};

/// The Light or the Dark theme.
pub fn palette(dark: bool) -> &'static Palette {
    if dark { &DARK } else { &LIGHT }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_contrast_formula_is_right() {
        let black = Color::rgb(0, 0, 0);
        let white = Color::rgb(0xff, 0xff, 0xff);
        let grey = Color::rgb(0x77, 0x77, 0x77);
        assert!((black.contrast(white) - 21.0).abs() < 0.001);
        assert!((grey.contrast(white) - 4.478).abs() < 0.01);
    }

    #[test]
    fn text_is_readable_in_both_themes() {
        for theme in [&LIGHT, &DARK] {
            let words = [
                ("text", theme.text),
                ("muted text", theme.muted_text),
                ("accent", theme.accent),
                ("error", theme.error),
                ("warning", theme.warning),
                ("success", theme.success),
            ];
            for (what, colour) in words {
                for surface in [theme.background, theme.surface] {
                    let ratio = colour.contrast(surface);
                    assert!(ratio >= 4.5, "{what}, dark {}: {ratio}", theme.dark);
                }
            }
            assert!(theme.text.contrast(theme.control) >= 4.5);
            assert!(theme.on_accent.contrast(theme.accent) >= 4.5);
        }
    }

    #[test]
    fn code_is_readable_in_both_themes() {
        for theme in [&LIGHT, &DARK] {
            let code = &theme.syntax;
            let words = [
                ("keyword", code.keyword),
                ("call", code.call),
                ("string", code.string),
                ("number", code.number),
                ("operator", code.operator),
                ("name", code.name),
                ("class", code.class),
            ];
            for (what, colour) in words {
                let ratio = colour.contrast(theme.background);
                assert!(ratio >= 4.5, "{what}, dark {}: {ratio}", theme.dark);
            }
        }
    }

    /// Comments are faded toward the page on purpose, as in PyDE 0.3.3, so
    /// the code reads first. They must still be plain to see.
    #[test]
    fn comments_are_faded_but_visible() {
        for theme in [&LIGHT, &DARK] {
            let comment = theme.syntax.comment.contrast(theme.background);
            let name = theme.syntax.name.contrast(theme.background);
            assert!(comment >= 2.5, "dark {}: {comment}", theme.dark);
            assert!(comment < name, "dark {}", theme.dark);
        }
    }

    #[test]
    fn secondary_text_is_readable_on_selected_controls() {
        for palette in [&LIGHT, &DARK] {
            assert!(palette.muted_text.contrast(palette.control) >= 4.5);
        }
    }

    #[test]
    fn the_focus_ring_can_be_seen() {
        for theme in [&LIGHT, &DARK] {
            assert!(theme.accent.contrast(theme.background) >= 3.0);
            assert!(theme.accent.contrast(theme.surface) >= 3.0);
        }
    }

    #[test]
    fn the_system_mode_follows_the_system() {
        assert!(!Mode::System.is_dark(false));
        assert!(Mode::System.is_dark(true));
        assert!(!Mode::Light.is_dark(true));
        assert!(Mode::Dark.is_dark(false));
    }
}
