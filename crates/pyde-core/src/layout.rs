//! Which views are open, where the panels sit, and the program's arguments,
//! kept between sessions in `layout.json`.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct WindowPlacement {
    /// Logical desktop coordinates, including negative origins on secondary screens.
    pub bounds: [i32; 4],
    pub maximized: bool,
    pub fullscreen: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Layout {
    /// The views on the rail, by name.
    pub views: Vec<String>,
    /// The view on show beside the rail. `None` leaves only the rail.
    pub active: Option<String>,
    /// Output on the right and the views at the bottom.
    pub swapped: bool,
    /// Whether the Output and Shell panel is on show.
    pub output_open: bool,
    /// The program's arguments, as typed.
    pub args: String,
    pub window: Option<WindowPlacement>,
    /// Panel sizes at 100% interface scale. Older layouts use the design defaults.
    pub side_width: Option<u16>,
    pub bottom_height: Option<u16>,
}

impl Default for Layout {
    fn default() -> Self {
        Self {
            // Variables is the main window into what a program does, so a
            // new learner finds it straight away.
            views: vec!["assistant".into(), "variables".into()],
            active: Some("assistant".into()),
            swapped: false,
            output_open: true,
            args: String::new(),
            window: None,
            side_width: None,
            bottom_height: None,
        }
    }
}

/// Where the layout is kept.
pub fn path() -> Option<PathBuf> {
    Some(crate::settings::data_dir()?.join("layout.json"))
}

/// Reads a stored layout. A file that is damaged gives the first-run layout.
pub fn parse(text: &str) -> Layout {
    serde_json::from_str(text).unwrap_or_default()
}

pub fn load() -> Layout {
    path()
        .and_then(|path| std::fs::read_to_string(path).ok())
        .map(|text| parse(&text))
        .unwrap_or_default()
}

pub fn save(layout: &Layout) -> Result<(), String> {
    let Some(path) = path() else {
        return Err("The settings folder could not be found.".into());
    };
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let text = serde_json::to_string(layout).map_err(|error| error.to_string())?;
    std::fs::write(path, text).map_err(|error| error.to_string())
}

/// Splits what was typed as arguments into words. Text in quotes stays one
/// word, and a quote that is never closed keeps the rest of the line.
pub fn split_args(line: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut word = String::new();
    let mut quote = None;
    // `""` is a word too, though it holds nothing.
    let mut quoted = false;
    for c in line.chars() {
        match quote {
            Some(open) if c == open => quote = None,
            Some(_) => word.push(c),
            None if c == '"' || c == '\'' => {
                quote = Some(c);
                quoted = true;
            }
            None if c.is_whitespace() => {
                if quoted || !word.is_empty() {
                    words.push(std::mem::take(&mut word));
                    quoted = false;
                }
            }
            None => word.push(c),
        }
    }
    if quoted || !word.is_empty() {
        words.push(word);
    }
    words
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_learner_sees_the_assistant_and_the_variables() {
        let layout = Layout::default();
        assert_eq!(layout.views, ["assistant", "variables"]);
        assert_eq!(layout.active.as_deref(), Some("assistant"));
    }

    #[test]
    fn a_stored_layout_keeps_its_own_views() {
        let layout = parse(r#"{"views":["files","notes"],"active":"files"}"#);
        assert_eq!(layout.views, ["files", "notes"]);
    }

    #[test]
    fn words_are_split_at_spaces_and_quotes_keep_them_together() {
        assert_eq!(
            split_args(r#"5  --fast "my file.txt" 'a b'"#),
            ["5", "--fast", "my file.txt", "a b"]
        );
        assert_eq!(split_args(r#"say "never closed"#), ["say", "never closed"]);
        assert_eq!(split_args(r#"a "" b"#), ["a", "", "b"]);
        assert!(split_args("   ").is_empty());
    }

    #[test]
    fn a_damaged_or_partial_file_still_gives_a_layout() {
        assert_eq!(parse("not json"), Layout::default());
        let layout = parse(r#"{"swapped": true}"#);
        assert!(layout.swapped);
        assert!(layout.output_open);
        assert_eq!(layout.views, Layout::default().views);
    }

    #[test]
    fn a_layout_is_read_back_as_written() {
        let layout = Layout {
            views: vec!["files".into()],
            active: None,
            swapped: true,
            output_open: false,
            args: "1 2".into(),
            side_width: Some(330),
            bottom_height: Some(220),
            window: Some(WindowPlacement {
                bounds: [-1280, 10, 1000, 700],
                maximized: true,
                fullscreen: false,
            }),
        };
        let text = serde_json::to_string(&layout).expect("writes");
        assert_eq!(parse(&text), layout);
    }
}
