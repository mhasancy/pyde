//! Turning facts into plain English.
//!
//! The Python agent reports *facts*. This module turns them into an
//! explanation a beginner can act on. The rules are ordered from the most
//! specific to the most general, and the first one that matches wins.

mod rules;

use crate::report::ErrorReport;

pub use rules::RULES;

/// The explanation of one error.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Explanation {
    /// Which rule produced this.
    pub rule_id: String,
    /// The name of the Python error.
    pub error_type: String,
    /// The message Python itself gave.
    pub message: String,
    /// The line the error is on.
    pub line: Option<u32>,
    /// A short headline, in plain words.
    pub title: String,
    /// One or two sentences about what happened.
    pub summary: String,
    /// Things to check, the most likely first.
    pub steps: Vec<String>,
    /// A tiny example of the mistake and the fix.
    pub example: Option<Example>,
    /// A link to Python's own documentation.
    pub learn_more: Option<LearnMore>,
}

/// A small "instead of this, write this" pair.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Example {
    pub wrong: String,
    pub right: String,
}

/// A link to Python's own documentation.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LearnMore {
    pub label: String,
    pub url: String,
}

/// The error types that have their own page in Python's documentation.
const DOCUMENTED: [&str; 29] = [
    "ArithmeticError",
    "AssertionError",
    "AttributeError",
    "EOFError",
    "FileExistsError",
    "FileNotFoundError",
    "ImportError",
    "IndexError",
    "IsADirectoryError",
    "KeyError",
    "KeyboardInterrupt",
    "LookupError",
    "MemoryError",
    "ModuleNotFoundError",
    "NameError",
    "NotADirectoryError",
    "NotImplementedError",
    "OSError",
    "OverflowError",
    "PermissionError",
    "RecursionError",
    "RuntimeError",
    "StopIteration",
    "TypeError",
    "UnboundLocalError",
    "UnicodeDecodeError",
    "UnicodeEncodeError",
    "ValueError",
    "ZeroDivisionError",
];

/// The link for an error type, when there is one.
pub fn learn_more_for(error_type: &str) -> Option<LearnMore> {
    if matches!(error_type, "SyntaxError" | "IndentationError" | "TabError") {
        return Some(LearnMore {
            label: "Syntax errors in the Python tutorial".into(),
            url: "https://docs.python.org/3/tutorial/errors.html#syntax-errors".into(),
        });
    }
    DOCUMENTED.contains(&error_type).then(|| LearnMore {
        label: format!("{error_type} in the Python documentation"),
        url: format!("https://docs.python.org/3/library/exceptions.html#{error_type}"),
    })
}

/// Explain an error report.
///
/// A broken rule must never hide the error, so each rule is tried in turn and
/// a failure moves on to the next one.
pub fn explain_error(report: &ErrorReport) -> Explanation {
    for rule in RULES.iter() {
        if !(rule.test)(report) {
            continue;
        }
        match (rule.explain)(report) {
            Ok(output) => {
                return Explanation {
                    rule_id: rule.id.to_string(),
                    error_type: report.error_type.clone(),
                    message: report.message.clone(),
                    line: report.line,
                    title: output.title,
                    summary: output.summary,
                    steps: output.steps,
                    example: output.example,
                    learn_more: learn_more_for(&report.error_type),
                };
            }
            Err(_) => continue,
        }
    }
    Explanation {
        rule_id: "none".into(),
        error_type: report.error_type.clone(),
        message: report.message.clone(),
        line: report.line,
        title: report.error_type.clone(),
        summary: report.message.clone(),
        steps: Vec::new(),
        example: None,
        learn_more: learn_more_for(&report.error_type),
    }
}

/// Add a note about a background thread, when the error happened in one.
fn with_thread_note(report: &ErrorReport, mut explanation: Explanation) -> Explanation {
    let Some(thread) = report.details.thread.as_deref() else {
        return explanation;
    };
    let name = if thread.is_empty() {
        String::new()
    } else {
        format!(" `{thread}`")
    };
    explanation.summary = format!(
        "{} It happened in the background thread{name}, so only that thread stopped and the rest \
         of your program kept going.",
        explanation.summary
    );
    explanation
}

/// Explain an error report, with the thread note.
pub fn explain(report: &ErrorReport) -> Explanation {
    with_thread_note(report, explain_error(report))
}

/// Wrap a word in backticks, so the panel shows it as code.
pub fn code(text: &str) -> String {
    format!("`{text}`")
}

/// "on line 4", or a softer phrase when the line is unknown.
pub fn on_line(report: &ErrorReport) -> String {
    match report.line {
        Some(line) => format!("line {line}"),
        None => "the marked line".to_string(),
    }
}

/// The types that come with `TypeError`.
pub fn is_type(report: &ErrorReport, names: &[&str]) -> bool {
    names.contains(&report.error_type.as_str())
}

/// A line about each value the learner can see.
pub fn value_notes(values: &[crate::report::ValueInfo]) -> Vec<String> {
    values
        .iter()
        .map(|value| {
            format!(
                "Right now {} is {} (type {}).",
                code(&value.name),
                code(&value.repr),
                code(&value.type_name)
            )
        })
        .collect()
}

/// Does this value look like a number written as text?
pub fn looks_numeric(value: &crate::report::ValueInfo) -> bool {
    if value.type_name != "str" {
        return false;
    }
    let trimmed = value.repr.trim_matches('\'');
    trimmed.parse::<f64>().is_ok() && !trimmed.is_empty()
}

/// The explanation for a value that is `None`.
pub fn none() -> crate::explain::rules::RuleOutput {
    rules::none_output()
}

/// The explanation for a file that hides a standard-library module.
pub fn shadowed_module(module: &str, path: Option<&str>) -> crate::explain::rules::RuleOutput {
    rules::shadowed_output(module, path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::report::ErrorDetails;

    fn report(error_type: &str, message: &str) -> ErrorReport {
        ErrorReport {
            kind: "runtime".into(),
            error_type: error_type.into(),
            message: message.into(),
            ..Default::default()
        }
    }

    #[test]
    fn every_rule_has_a_unique_id() {
        let mut ids: Vec<&str> = RULES.iter().map(|rule| rule.id).collect();
        let count = ids.len();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), count, "two rules share an id");
    }

    #[test]
    fn an_unknown_error_still_gets_an_explanation() {
        let explanation = explain(&report("WeirdError", "something odd"));
        assert!(!explanation.title.is_empty());
        assert!(!explanation.summary.is_empty());
    }

    #[test]
    fn a_name_typo_suggests_the_right_name() {
        let mut facts = report("NameError", "name 'nme' is not defined");
        facts.details = ErrorDetails {
            name: Some("nme".into()),
            suggestion: Some("name".into()),
            ..Default::default()
        };
        let explanation = explain(&facts);
        assert_eq!(explanation.rule_id, "name-typo");
        assert!(explanation.title.contains("name"), "{}", explanation.title);
    }

    #[test]
    fn a_thread_note_is_added() {
        let mut facts = report("ValueError", "bad");
        facts.details.thread = Some("worker".into());
        let explanation = explain(&facts);
        assert!(
            explanation.summary.contains("worker"),
            "{}",
            explanation.summary
        );
    }

    #[test]
    fn the_documentation_link_is_found() {
        let link = learn_more_for("ValueError").expect("a link");
        assert!(link.url.ends_with("#ValueError"));
        assert!(learn_more_for("NotARealError").is_none());
    }
}
