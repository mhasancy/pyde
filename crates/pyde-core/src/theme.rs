//! The colours of the app.
//!
//! Eight palettes and fifteen accents, the same set the original used. Every
//! combination is checked against a 4.5:1 contrast floor before it is used,
//! so a text colour is always readable on the surface it sits on.

use serde::{Deserialize, Serialize};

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

    /// A transparent colour.
    pub const TRANSPARENT: Self = Self {
        r: 0,
        g: 0,
        b: 0,
        a: 0,
    };

    /// Read a `#rrggbb` string.
    pub fn from_hex(hex: &str) -> Option<Self> {
        let hex = hex.trim().strip_prefix('#').unwrap_or(hex.trim());
        if hex.len() != 6 {
            return None;
        }
        let value = u32::from_str_radix(hex, 16).ok()?;
        Some(Self::rgb(
            ((value >> 16) & 0xff) as u8,
            ((value >> 8) & 0xff) as u8,
            (value & 0xff) as u8,
        ))
    }

    /// The `#rrggbb` form.
    pub fn to_hex(self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }

    /// The same colour with another alpha.
    pub fn with_alpha(self, alpha: u8) -> Self {
        Self { a: alpha, ..self }
    }

    /// Mix towards another colour. `amount` is 0 for `self`, 255 for `other`.
    pub fn mix(self, other: Self, amount: u8) -> Self {
        let mix = |a: u8, b: u8| -> u8 {
            ((a as u32 * (255 - amount as u32) + b as u32 * amount as u32) / 255) as u8
        };
        Self {
            r: mix(self.r, other.r),
            g: mix(self.g, other.g),
            b: mix(self.b, other.b),
            a: self.a,
        }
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

/// The contrast ratio between two colours.
pub fn contrast_ratio(a: Color, b: Color) -> f32 {
    a.contrast(b)
}

/// The name of a palette colour.
pub const COLOR_NAMES: [&str; 26] = [
    "red",
    "maroon",
    "peach",
    "yellow",
    "green",
    "teal",
    "sky",
    "sapphire",
    "blue",
    "lavender",
    "mauve",
    "pink",
    "flamingo",
    "rosewater",
    "text",
    "subtext1",
    "subtext0",
    "overlay2",
    "overlay1",
    "overlay0",
    "surface2",
    "surface1",
    "surface0",
    "base",
    "mantle",
    "crust",
];

/// The Catppuccin accents, ordered by hue.
pub const ACCENT_NAMES: [&str; 14] = [
    "red",
    "maroon",
    "peach",
    "yellow",
    "green",
    "teal",
    "sky",
    "sapphire",
    "blue",
    "lavender",
    "mauve",
    "pink",
    "flamingo",
    "rosewater",
];

/// A palette.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Flavor {
    pub id: &'static str,
    pub label: &'static str,
    pub dark: bool,
    pub colors: [Color; 26],
}

/// Which palette to use in which mode.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ThemeChoice {
    /// `light`, `dark` or `system`.
    pub mode: Mode,
    pub light: String,
    pub dark: String,
    pub accent: String,
}

/// The three ways to pick light or dark.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Light,
    Dark,
    System,
}

impl Default for ThemeChoice {
    fn default() -> Self {
        Self {
            mode: Mode::System,
            light: "macos-light".into(),
            dark: "macos-dark".into(),
            accent: "blue".into(),
        }
    }
}

impl Mode {
    /// The name shown in the menu.
    pub fn label(self) -> &'static str {
        match self {
            Mode::Light => "Light",
            Mode::Dark => "Dark",
            Mode::System => "System",
        }
    }
}

const fn hex(value: u32) -> Color {
    Color::rgb(
        ((value >> 16) & 0xff) as u8,
        ((value >> 8) & 0xff) as u8,
        (value & 0xff) as u8,
    )
}

/// Build a palette from its 26 colours, in the order of [`COLOR_NAMES`].
const fn palette(id: &'static str, label: &'static str, dark: bool, colors: [u32; 26]) -> Flavor {
    let colors = [
        hex(colors[0]),
        hex(colors[1]),
        hex(colors[2]),
        hex(colors[3]),
        hex(colors[4]),
        hex(colors[5]),
        hex(colors[6]),
        hex(colors[7]),
        hex(colors[8]),
        hex(colors[9]),
        hex(colors[10]),
        hex(colors[11]),
        hex(colors[12]),
        hex(colors[13]),
        hex(colors[14]),
        hex(colors[15]),
        hex(colors[16]),
        hex(colors[17]),
        hex(colors[18]),
        hex(colors[19]),
        hex(colors[20]),
        hex(colors[21]),
        hex(colors[22]),
        hex(colors[23]),
        hex(colors[24]),
        hex(colors[25]),
    ];
    Flavor {
        id,
        label,
        dark,
        colors,
    }
}

// The order of the colours is: the fourteen accents, then text, subtext1,
// subtext0, overlay2, overlay1, overlay0, surface2, surface1, surface0, base,
// mantle, crust.

const MACOS_LIGHT: Flavor = palette(
    "macos-light",
    "macOS",
    false,
    [
        0xd20f39, 0xe64553, 0xfe640b, 0xdf8e1d, 0x40a02b, 0x179299, 0x04a5e5, 0x209fb5, 0x0077d6,
        0x7287fd, 0x9e7cf8, 0xd45daf, 0xe64553, 0xdc8a78, 0x1d1d1f, 0x48484a, 0x636366, 0x76767b,
        0x8e8e93, 0x98989d, 0xb7b7bd, 0xd1d1d6, 0xe5e5ea, 0xffffff, 0xf5f5f7, 0xe5e5ea,
    ],
);

const MACOS_DARK: Flavor = palette(
    "macos-dark",
    "macOS",
    true,
    [
        0xff5f57, 0xde4b58, 0xff8b3d, 0xe5a50a, 0x43c463, 0x2bc7bd, 0x3aa8ff, 0x00bcd4, 0x0a84ff,
        0x5e5ce6, 0xbf5af2, 0xff375f, 0xff6482, 0xff7e93, 0xf5f5f7, 0xd1d1d6, 0xb5b5ba, 0x99999e,
        0x85858a, 0x707075, 0x555555, 0x414141, 0x353535, 0x1e1e1e, 0x2b2b2b, 0x191919,
    ],
);

const PYLABS_LIGHT: Flavor = palette(
    "pylabs-light",
    "PyLabs",
    false,
    [
        0xd20f39, 0xe64553, 0xfe640b, 0xdf8e1d, 0x40a02b, 0x179299, 0x04a5e5, 0x209fb5, 0x0077d6,
        0x7287fd, 0x9e7cf8, 0xd45daf, 0xe64553, 0xdc8a78, 0x0f172a, 0x334155, 0x526174, 0x7c7f93,
        0x8c8fa1, 0x94a3b8, 0x94a3b8, 0xcbd5e1, 0xe2e8f0, 0xf8fafc, 0xffffff, 0xe2e8f0,
    ],
);

const PYLABS_DARK: Flavor = palette(
    "pylabs-dark",
    "PyLabs",
    true,
    [
        0xff5f57, 0xde4b58, 0xff8b3d, 0xe5a50a, 0x43c463, 0x2bc7bd, 0x3aa8ff, 0x00bcd4, 0x0a84ff,
        0x5e5ce6, 0xbf5af2, 0xff375f, 0xff6482, 0xff7e93, 0xf4f4f5, 0xd4d4d8, 0xa1a1aa, 0x9399b2,
        0x7f849c, 0x52525b, 0x4a4a55, 0x33333d, 0x24242e, 0x05050a, 0x0d0d18, 0x05050a,
    ],
);

const LATTE: Flavor = palette(
    "latte",
    "Latte",
    false,
    [
        0xd20f39, 0xe64553, 0xfe640b, 0xdf8e1d, 0x40a02b, 0x179299, 0x04a5e5, 0x209fb5, 0x1e66f5,
        0x7287fd, 0x8839ef, 0xea76cb, 0xe64553, 0xdc8a78, 0x4c4f69, 0x5c5f77, 0x6c6f85, 0x7c7f93,
        0x8c8fa1, 0x9ca0b0, 0xacb0be, 0xbcc0cc, 0xccd0da, 0xeff1f5, 0xe6e9ef, 0xdce0e8,
    ],
);

const FRAPPE: Flavor = palette(
    "frappe",
    "Frappé",
    true,
    [
        0xe78284, 0xea999c, 0xef9f76, 0xe5c890, 0xa6d189, 0x81c8be, 0x99d1db, 0x85c1dc, 0x8caaee,
        0xb4befe, 0xcba6f7, 0xf4b8e4, 0xf2cdcd, 0xf2d5cf, 0xc6d0f5, 0xb5bfe2, 0xa5adce, 0x949cbb,
        0x838ba7, 0x737994, 0x626880, 0x51576d, 0x414559, 0x303446, 0x292c3c, 0x232634,
    ],
);

const MACCHIATO: Flavor = palette(
    "macchiato",
    "Macchiato",
    true,
    [
        0xed8796, 0xee99a0, 0xf5a97f, 0xeed49f, 0xa6da95, 0x8bd5ca, 0x8bd5ca, 0x91d7e3, 0x8aadf4,
        0xb7bdf8, 0xc6a0f6, 0xf5bde6, 0xf2cdcd, 0xf2d5cf, 0xcad3f5, 0xb8c0e0, 0xa5adcb, 0x939ab7,
        0x8087a2, 0x6e738d, 0x5b6078, 0x494d64, 0x363a4f, 0x24273a, 0x1e2030, 0x181926,
    ],
);

const MOCHA: Flavor = palette(
    "mocha",
    "Mocha",
    true,
    [
        0xf38ba8, 0xeba0ac, 0xf9ae97, 0xf9e2af, 0xa6e3a1, 0x94e2d5, 0x89dceb, 0x74c7ec, 0x89b4fa,
        0xb4befe, 0xcba6f7, 0xf5c2e7, 0xf2cdcd, 0xf5d2f0, 0xcdd6f4, 0xbac2de, 0xa6adc8, 0x9399b2,
        0x7f849c, 0x6c7086, 0x585b70, 0x45475a, 0x313244, 0x1e1e2e, 0x181825, 0x11111b,
    ],
);

/// Every palette.
pub const FLAVORS: [Flavor; 8] = [
    MACOS_LIGHT,
    MACOS_DARK,
    PYLABS_LIGHT,
    PYLABS_DARK,
    LATTE,
    FRAPPE,
    MACCHIATO,
    MOCHA,
];

/// The palettes that are light.
pub const LIGHT_FLAVORS: [&str; 3] = ["macos-light", "pylabs-light", "latte"];

/// The palettes that are dark.
pub const DARK_FLAVORS: [&str; 5] = ["macos-dark", "pylabs-dark", "frappe", "macchiato", "mocha"];

/// Every accent, including the PyLabs brand teal.
pub const ACCENTS: [&str; 15] = [
    "pylabs",
    "red",
    "maroon",
    "peach",
    "yellow",
    "green",
    "teal",
    "sky",
    "sapphire",
    "blue",
    "lavender",
    "mauve",
    "pink",
    "flamingo",
    "rosewater",
];

/// The PyLabs brand teal.
const PYLABS_LIGHT_ACCENT: Color = hex(0x0b6a83);
const PYLABS_DARK_ACCENT: Color = hex(0x22d3ee);

/// Find a palette by its id.
pub fn flavor(id: &str) -> Option<&'static Flavor> {
    FLAVORS.iter().find(|flavor| flavor.id == id)
}

/// The colour of one palette entry.
pub fn color_of(flavor: &Flavor, name: &str) -> Color {
    let index = COLOR_NAMES
        .iter()
        .position(|candidate| *candidate == name)
        .unwrap_or(0);
    flavor.colors[index]
}

/// The colour of one accent.
pub fn accent_of(flavor: &Flavor, accent: &str) -> Color {
    if accent == "pylabs" {
        return if flavor.dark {
            PYLABS_DARK_ACCENT
        } else {
            PYLABS_LIGHT_ACCENT
        };
    }
    color_of(flavor, accent)
}

/// The name of an accent, as shown in the menu.
pub fn accent_label(accent: &str) -> String {
    if accent == "pylabs" {
        return "PyLabs".into();
    }
    let mut chars = accent.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

/// Mix a colour towards the text colour until it is readable.
///
/// The palette hues are kept; only the distance to the background changes.
pub fn readable(flavor: &Flavor, color: Color) -> Color {
    let text = color_of(flavor, "text");
    let surfaces = [
        color_of(flavor, "base"),
        color_of(flavor, "mantle"),
        color_of(flavor, "surface0"),
        color_of(flavor, "surface1"),
    ];
    let mut result = color;
    for step in 1..=20 {
        result = color.mix(text, (step * 255 / 20) as u8);
        let ok = surfaces
            .iter()
            .all(|surface| result.contrast(*surface) >= 4.5);
        if ok {
            return result;
        }
    }
    result
}

/// Every colour the app uses, already checked for contrast.
#[derive(Clone, Debug)]
pub struct Palette {
    pub flavor: &'static Flavor,
    pub accent: String,
    pub background: Color,
    pub foreground: Color,
    pub chrome: Color,
    pub primary: Color,
    pub primary_foreground: Color,
    pub muted: Color,
    pub muted_foreground: Color,
    pub border: Color,
    pub control: Color,
    pub control_border: Color,
    pub accent_surface: Color,
    pub destructive: Color,
    pub success: Color,
    pub warning: Color,
    pub info: Color,
    pub selection: Color,
    /// Every palette colour, with the accents already made readable.
    pub palette_colors: Vec<(String, Color)>,
}

impl Palette {
    /// The colour of one palette entry.
    pub fn color(&self, name: &str) -> Color {
        self.palette_colors
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, color)| *color)
            .unwrap_or(self.foreground)
    }
}

/// Build the colours for one palette and accent.
pub fn palette_for(flavor_id: &str, accent: &str) -> Option<Palette> {
    let flavor = flavor(flavor_id)?;
    Some(build(flavor, accent))
}

/// Build the colours for one palette and accent.
pub fn build(flavor: &'static Flavor, accent: &str) -> Palette {
    let color = |name: &str| color_of(flavor, name);
    let accent_color = accent_of(flavor, accent);
    let primary = readable(flavor, accent_color);
    let preferred_on = if flavor.dark {
        color("crust")
    } else {
        Color::rgb(0xff, 0xff, 0xff)
    };
    let primary_foreground = if primary.contrast(preferred_on) >= 4.5 {
        preferred_on
    } else {
        Color::rgb(0x11, 0x11, 0x1b)
    };
    let destructive = readable(flavor, color("red"));

    let mut palette_colors = Vec::with_capacity(COLOR_NAMES.len() + 1);
    for name in COLOR_NAMES {
        let value = color_of(flavor, name);
        let value = if ACCENT_NAMES.contains(&name) {
            readable(flavor, value)
        } else {
            value
        };
        palette_colors.push((name.to_string(), value));
    }
    palette_colors.push(("pylabs".to_string(), readable(flavor, accent_color)));

    Palette {
        flavor,
        accent: accent.to_string(),
        background: color("base"),
        foreground: color("text"),
        chrome: color("mantle"),
        primary,
        primary_foreground,
        muted: color("surface0"),
        muted_foreground: readable(flavor, color("subtext0")),
        border: color("surface0"),
        control: if flavor.dark {
            color("surface1")
        } else {
            Color::rgb(0xff, 0xff, 0xff)
        },
        control_border: if flavor.dark {
            Color::rgb(0xff, 0xff, 0xff).with_alpha(31)
        } else {
            Color::rgb(0x00, 0x00, 0x00).with_alpha(31)
        },
        accent_surface: if flavor.dark {
            color("surface1")
        } else {
            color("surface0")
        },
        destructive,
        success: readable(flavor, color("green")),
        warning: readable(flavor, color("yellow")),
        info: readable(flavor, color("blue")),
        selection: primary.with_alpha(64),
        palette_colors,
    }
}

/// Which palette and accent to use for a choice, given the system's setting.
pub fn resolve(choice: &ThemeChoice, system_dark: bool) -> (&'static Flavor, String) {
    let use_dark = match choice.mode {
        Mode::Light => false,
        Mode::Dark => true,
        Mode::System => system_dark,
    };
    let id = if use_dark {
        &choice.dark
    } else {
        &choice.light
    };
    let flavor = flavor(id)
        .or_else(|| {
            flavor(if use_dark {
                "macos-dark"
            } else {
                "macos-light"
            })
        })
        .unwrap_or(&MACOS_LIGHT);
    (flavor, choice.accent.clone())
}

/// Read a saved choice, falling back to the default.
pub fn parse_choice(text: &str) -> ThemeChoice {
    serde_json::from_str(text).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_contrast_formula_is_right() {
        assert!(
            (contrast_ratio(Color::rgb(0, 0, 0), Color::rgb(0xff, 0xff, 0xff)) - 21.0).abs()
                < 0.001
        );
        assert!(
            (contrast_ratio(Color::rgb(0x77, 0x77, 0x77), Color::rgb(0xff, 0xff, 0xff)) - 4.478)
                .abs()
                < 0.01
        );
    }

    #[test]
    fn every_palette_and_accent_is_readable() {
        for flavor in FLAVORS.iter() {
            for accent in ACCENTS.iter() {
                let palette = build(flavor, accent);
                let surfaces = [
                    palette.background,
                    palette.chrome,
                    palette.muted,
                    palette.control,
                ];
                for surface in surfaces {
                    assert!(
                        palette.foreground.contrast(surface) >= 4.5,
                        "{} on {} in {}/{}",
                        palette.foreground.to_hex(),
                        surface.to_hex(),
                        flavor.id,
                        accent
                    );
                    assert!(
                        palette.primary.contrast(surface) >= 4.5,
                        "primary on {} in {}/{}",
                        surface.to_hex(),
                        flavor.id,
                        accent
                    );
                    assert!(
                        palette.muted_foreground.contrast(surface) >= 4.5,
                        "muted on {} in {}/{}",
                        surface.to_hex(),
                        flavor.id,
                        accent
                    );
                    assert!(
                        palette.destructive.contrast(surface) >= 4.5,
                        "destructive on {} in {}/{}",
                        surface.to_hex(),
                        flavor.id,
                        accent
                    );
                    assert!(
                        palette.success.contrast(surface) >= 4.5,
                        "success on {} in {}/{}",
                        surface.to_hex(),
                        flavor.id,
                        accent
                    );
                }
                assert!(
                    palette.primary.contrast(palette.primary_foreground) >= 4.5,
                    "primary text in {}/{}",
                    flavor.id,
                    accent
                );
            }
        }
    }

    #[test]
    fn the_system_mode_follows_the_system() {
        let choice = ThemeChoice {
            mode: Mode::System,
            light: "latte".into(),
            dark: "mocha".into(),
            accent: "blue".into(),
        };
        let (light, _) = resolve(&choice, false);
        assert_eq!(light.id, "latte");
        let (dark, _) = resolve(&choice, true);
        assert_eq!(dark.id, "mocha");
    }

    #[test]
    fn the_pylabs_accent_is_the_brand_teal() {
        let light = flavor("macos-light").expect("a palette");
        assert_eq!(accent_of(light, "pylabs").to_hex(), "#0b6a83");
        let dark = flavor("macos-dark").expect("a palette");
        assert_eq!(accent_of(dark, "pylabs").to_hex(), "#22d3ee");
    }
}
