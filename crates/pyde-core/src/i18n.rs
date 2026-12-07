//! The learner's words in the learner's language.
//!
//! Each piece of text is looked up by its English wording, so the code reads
//! as English and a missing translation shows the English instead of a key.
//! English is the only language for now; another one is a new [`Language`]
//! and a table of `(English, translation)` pairs.
//!
//! ```
//! use pyde_core::i18n::{fill, t};
//! assert_eq!(t("Ready"), "Ready");
//! assert_eq!(fill(t("Waiting at line {line}"), &[("line", "3")]), "Waiting at line 3");
//! ```

use std::sync::atomic::{AtomicUsize, Ordering};

/// A language PyDE can speak.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    English,
}

impl Language {
    pub const ALL: [Language; 1] = [Language::English];

    /// The IETF tag, as in `en`.
    pub fn tag(self) -> &'static str {
        match self {
            Language::English => "en",
        }
    }

    /// The language for a tag such as `en` or `en-GB`, if PyDE has it.
    pub fn from_tag(tag: &str) -> Option<Self> {
        let primary = tag.split(['-', '_']).next()?.to_ascii_lowercase();
        Self::ALL
            .into_iter()
            .find(|language| language.tag() == primary)
    }

    /// The translations, as `(English, translation)` pairs.
    fn table(self) -> &'static [(&'static str, &'static str)] {
        match self {
            // English is the wording itself.
            Language::English => &[],
        }
    }
}

static CURRENT: AtomicUsize = AtomicUsize::new(0);

/// Speaks `language` from now on.
pub fn set_language(language: Language) {
    let index = Language::ALL
        .iter()
        .position(|candidate| *candidate == language)
        .unwrap_or(0);
    CURRENT.store(index, Ordering::Relaxed);
}

/// The language PyDE speaks now.
pub fn language() -> Language {
    Language::ALL[CURRENT.load(Ordering::Relaxed).min(Language::ALL.len() - 1)]
}

/// `english` in the current language, or as it is when there is no
/// translation yet.
pub fn t(english: &'static str) -> &'static str {
    translate(language(), english)
}

fn translate(language: Language, english: &'static str) -> &'static str {
    language
        .table()
        .iter()
        .find(|(key, _)| *key == english)
        .map_or(english, |(_, translated)| translated)
}

/// Puts the values into the `{name}` places of a text. The places stay
/// named, not numbered, because a translation may put them in another order.
pub fn fill(text: &str, values: &[(&str, &str)]) -> String {
    let mut out = text.to_string();
    for (name, value) in values {
        out = out.replace(&format!("{{{name}}}"), value);
    }
    out
}

/// The `{name}` places in a text, in order.
#[cfg(test)]
fn places(text: &str) -> Vec<&str> {
    let mut found = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find('{') {
        let Some(length) = rest[start..].find('}') else {
            break;
        };
        found.push(&rest[start + 1..start + length]);
        rest = &rest[start + length + 1..];
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn english_is_the_wording_itself() {
        assert_eq!(language(), Language::English);
        assert_eq!(t("Ready"), "Ready");
        assert_eq!(
            translate(Language::English, "Not in any table"),
            "Not in any table"
        );
    }

    #[test]
    fn places_are_filled_by_name() {
        assert_eq!(
            fill(
                "Line {line}, column {column}",
                &[("column", "7"), ("line", "2")]
            ),
            "Line 2, column 7"
        );
        assert_eq!(fill("No places", &[("line", "2")]), "No places");
    }

    #[test]
    fn tags_find_their_language() {
        assert_eq!(Language::from_tag("en"), Some(Language::English));
        assert_eq!(Language::from_tag("EN-gb"), Some(Language::English));
        assert_eq!(Language::from_tag("xx"), None);
        for language in Language::ALL {
            assert_eq!(Language::from_tag(language.tag()), Some(language));
        }
    }

    /// A translation that loses or invents a place would show `{line}` to
    /// the learner, or leave out the line.
    #[test]
    fn every_translation_keeps_the_places_of_its_english() {
        for language in Language::ALL {
            for (english, translated) in language.table() {
                let mut wanted = places(english);
                let mut got = places(translated);
                wanted.sort_unstable();
                got.sort_unstable();
                assert_eq!(wanted, got, "{}: {english}", language.tag());
                assert!(
                    !translated.contains('!'),
                    "{}: {translated}",
                    language.tag()
                );
            }
        }
    }

    #[test]
    fn places_are_found_in_order() {
        assert_eq!(places("{a} and {b}"), ["a", "b"]);
        assert!(places("none").is_empty());
    }
}
