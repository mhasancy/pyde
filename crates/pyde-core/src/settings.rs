//! The learner's preferences, and where they are kept.
//!
//! The settings live in one small file in the user's data folder, so they
//! survive a restart and are easy to back up.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// The preferences of the app.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    /// The size of the text in the editor, the output and the shell.
    pub font_size: u32,
    /// The size of the whole interface, in percent.
    pub ui_scale: u32,
    /// The path of the Python to use. Empty means "find it yourself".
    pub python_path: String,
    /// The local model to ask for help. Empty means none.
    pub local_model: String,
    /// How many spaces one indent is.
    pub tab_size: u32,
    /// Whether mistakes are underlined while typing.
    pub live_check: bool,
    /// Light, Dark, or the same as the computer.
    pub theme: crate::theme::Mode,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            font_size: 15,
            ui_scale: 100,
            python_path: String::new(),
            local_model: String::new(),
            tab_size: 4,
            live_check: true,
            theme: crate::theme::Mode::default(),
        }
    }
}

/// The sizes the text can have.
pub const FONT_SIZES: (u32, u32) = (11, 28);

/// The sizes the interface can have.
pub const UI_SCALES: [u32; 5] = [100, 125, 150, 175, 200];

/// The indent widths on offer.
pub const TAB_SIZES: [u32; 3] = [2, 4, 8];

impl Settings {
    /// The settings as they should be, whatever was read from disk.
    pub fn sanitized(mut self) -> Self {
        self.font_size = self.font_size.clamp(FONT_SIZES.0, FONT_SIZES.1);
        if !UI_SCALES.contains(&self.ui_scale) {
            self.ui_scale = 100;
        }
        if !TAB_SIZES.contains(&self.tab_size) {
            self.tab_size = 4;
        }
        self
    }
}

/// The folder the app keeps its files in.
pub fn data_dir() -> Option<PathBuf> {
    directories::ProjectDirs::from("io", "pyde", "PyDE").map(|dirs| dirs.data_dir().to_path_buf())
}

/// The settings file.
pub fn settings_path() -> Option<PathBuf> {
    Some(data_dir()?.join("settings.json"))
}

/// Read the settings, falling back to the defaults.
pub fn load() -> Settings {
    let Some(path) = settings_path() else {
        return Settings::default();
    };
    parse(&std::fs::read_to_string(path).unwrap_or_default())
}

/// Read the text of a settings file, old or new.
pub fn parse(text: &str) -> Settings {
    serde_json::from_str::<Settings>(text)
        .unwrap_or_default()
        .sanitized()
}

/// Write the settings.
pub fn save(settings: &Settings) -> Result<(), String> {
    let Some(path) = settings_path() else {
        return Err("The settings folder could not be found.".into());
    };
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let text = serde_json::to_string_pretty(settings).map_err(|error| error.to_string())?;
    std::fs::write(&path, text).map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::Mode;

    #[test]
    fn the_defaults_are_sane() {
        let settings = Settings::default();
        assert_eq!(settings.font_size, 15);
        assert_eq!(settings.tab_size, 4);
        assert!(settings.live_check);
    }

    #[test]
    fn odd_values_are_brought_back_in_range() {
        let settings = Settings {
            font_size: 99,
            ui_scale: 133,
            tab_size: 3,
            ..Default::default()
        }
        .sanitized();
        assert_eq!(settings.font_size, 28);
        assert_eq!(settings.ui_scale, 100);
        assert_eq!(settings.tab_size, 4);
    }

    #[test]
    fn an_old_theme_choice_becomes_the_new_setting() {
        let old = r#"{"fontSize": 18, "theme": {"mode": "dark",
            "light": "latte", "dark": "mocha", "accent": "mauve"}}"#;
        let settings = parse(old);
        assert_eq!(settings.theme, Mode::Dark);
        assert_eq!(settings.font_size, 18);
        let saved = serde_json::to_string(&settings).expect("writes");
        assert!(saved.contains(r#""theme":"dark""#), "{saved}");
        assert_eq!(parse(&saved), settings);
    }

    #[test]
    fn an_unknown_theme_keeps_the_other_settings() {
        for theme in [r#""sepia""#, "7", "null", r#"{"accent": "red"}"#] {
            let settings = parse(&format!(r#"{{"tabSize": 2, "theme": {theme}}}"#));
            assert_eq!(settings.theme, Mode::System, "{theme}");
            assert_eq!(settings.tab_size, 2, "{theme}");
        }
    }

    #[test]
    fn a_saved_file_is_read_back() {
        let settings = Settings {
            font_size: 18,
            ..Default::default()
        };
        let text = serde_json::to_string(&settings).expect("writes");
        let read: Settings = serde_json::from_str(&text).expect("reads");
        assert_eq!(read.font_size, 18);
    }
}
