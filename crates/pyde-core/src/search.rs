//! Find and replace, with whole words and regular expressions.
//!
//! The editor's own search knows plain text only; this adds the two options a
//! learner meets in `main`. Ranges are byte offsets into the text.

use std::ops::Range;

use regex::{Regex, RegexBuilder};

/// The most matches one search reports, so a one-letter search in a huge
/// file stays quick.
pub const MAX_MATCHES: usize = 10_000;

/// How to match.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SearchOptions {
    pub case_sensitive: bool,
    pub whole_word: bool,
    /// Treat the query as a regular expression.
    pub regex: bool,
}

/// A compiled search.
pub struct Search {
    pattern: Regex,
    regex: bool,
}

impl Search {
    /// Builds a search. An empty query gives `Ok(None)`; a broken regular
    /// expression gives a plain-English reason.
    pub fn new(query: &str, options: SearchOptions) -> Result<Option<Self>, String> {
        if query.is_empty() {
            return Ok(None);
        }
        let body = if options.regex {
            query.to_string()
        } else {
            regex::escape(query)
        };
        let body = if options.whole_word {
            format!(r"\b(?:{body})\b")
        } else {
            body
        };
        let pattern = RegexBuilder::new(&body)
            .case_insensitive(!options.case_sensitive)
            .multi_line(true)
            .size_limit(1 << 20)
            .build()
            .map_err(|_| {
                "This pattern is not a valid regular expression. Check its brackets \
                 and backslashes."
                    .to_string()
            })?;
        Ok(Some(Self {
            pattern,
            regex: options.regex,
        }))
    }

    /// Every match, in order. Empty matches are left out, because they cannot
    /// be seen or replaced.
    pub fn find_all(&self, text: &str) -> Vec<Range<usize>> {
        self.pattern
            .find_iter(text)
            .filter(|found| !found.is_empty())
            .take(MAX_MATCHES)
            .map(|found| found.range())
            .collect()
    }

    /// The text that replaces one match. With a regular expression, `$1` and
    /// `${name}` stand for the groups of the match.
    pub fn replacement(&self, text: &str, range: Range<usize>, replacement: &str) -> String {
        if !self.regex {
            return replacement.to_string();
        }
        // Matched again in the whole text, so `\b` and `^` see what is around
        // the match, as they did when it was found.
        self.pattern
            .captures_at(text, range.start)
            .filter(|captures| captures.get(0).is_some_and(|found| found.range() == range))
            .map(|captures| {
                let mut out = String::new();
                captures.expand(replacement, &mut out);
                out
            })
            .unwrap_or_else(|| replacement.to_string())
    }

    /// The text with every match replaced, and how many were replaced.
    pub fn replace_all(&self, text: &str, replacement: &str) -> (String, usize) {
        let matches = self.find_all(text);
        let mut out = String::with_capacity(text.len());
        let mut last = 0;
        for range in &matches {
            out.push_str(&text[last..range.start]);
            out.push_str(&self.replacement(text, range.clone(), replacement));
            last = range.end;
        }
        out.push_str(&text[last..]);
        (out, matches.len())
    }
}

/// The match at or after `offset`, wrapping round to the first one.
pub fn next_match(matches: &[Range<usize>], offset: usize) -> Option<usize> {
    if matches.is_empty() {
        return None;
    }
    Some(
        matches
            .iter()
            .position(|range| range.start >= offset)
            .unwrap_or(0),
    )
}

/// The match before `offset`, wrapping round to the last one.
pub fn previous_match(matches: &[Range<usize>], offset: usize) -> Option<usize> {
    if matches.is_empty() {
        return None;
    }
    Some(
        matches
            .iter()
            .rposition(|range| range.start < offset)
            .unwrap_or(matches.len() - 1),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn find<'a>(text: &'a str, query: &str, options: SearchOptions) -> Vec<&'a str> {
        let search = Search::new(query, options).unwrap().unwrap();
        search
            .find_all(text)
            .into_iter()
            .map(|range| &text[range])
            .collect()
    }

    #[test]
    fn plain_text_ignores_case_unless_asked() {
        let text = "Total = total + TOTAL";
        assert_eq!(find(text, "total", SearchOptions::default()).len(), 3);
        let exact = SearchOptions {
            case_sensitive: true,
            ..SearchOptions::default()
        };
        assert_eq!(find(text, "total", exact), ["total"]);
    }

    #[test]
    fn plain_text_is_not_a_pattern() {
        assert_eq!(find("a.b axb", "a.b", SearchOptions::default()), ["a.b"]);
    }

    #[test]
    fn whole_words_skip_parts_of_longer_names() {
        let options = SearchOptions {
            whole_word: true,
            ..SearchOptions::default()
        };
        assert_eq!(find("count = counter + count", "count", options).len(), 2);
    }

    #[test]
    fn regular_expressions_and_their_groups() {
        let options = SearchOptions {
            regex: true,
            ..SearchOptions::default()
        };
        assert_eq!(find("x1 y22 z", r"\d+", options), ["1", "22"]);
        let search = Search::new(r"(\w+) = (\d+)", options).unwrap().unwrap();
        let (text, count) = search.replace_all("a = 1\nb = 2", "$2 = $1");
        assert_eq!(text, "1 = a\n2 = b");
        assert_eq!(count, 2);
    }

    #[test]
    fn groups_see_the_text_around_the_match() {
        let options = SearchOptions {
            regex: true,
            ..SearchOptions::default()
        };
        // `\B` needs the letter before the match to hold.
        let search = Search::new(r"\B(o)", options).unwrap().unwrap();
        assert_eq!(search.replace_all("foo", "[$1]").0, "f[o][o]");
    }

    #[test]
    fn a_broken_pattern_is_explained_and_an_empty_query_finds_nothing() {
        let options = SearchOptions {
            regex: true,
            ..SearchOptions::default()
        };
        let error = Search::new("(unclosed", options).err().unwrap();
        assert!(error.contains("not a valid regular expression"));
        assert!(Search::new("", options).unwrap().is_none());
    }

    #[test]
    fn plain_replacement_keeps_dollar_signs() {
        let search = Search::new("cost", SearchOptions::default())
            .unwrap()
            .unwrap();
        assert_eq!(search.replace_all("cost", "$5").0, "$5");
    }

    #[test]
    fn next_and_previous_wrap_round() {
        let matches = [2..3, 6..7];
        assert_eq!(next_match(&matches, 0), Some(0));
        assert_eq!(next_match(&matches, 3), Some(1));
        assert_eq!(next_match(&matches, 7), Some(0));
        assert_eq!(previous_match(&matches, 6), Some(0));
        assert_eq!(previous_match(&matches, 0), Some(1));
        assert_eq!(next_match(&[], 0), None);
    }
}
