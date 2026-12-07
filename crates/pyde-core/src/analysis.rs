//! The live check.
//!
//! Everything here reads the source and never runs it. The check is therefore
//! instant, works with no Python installed, and can never change what the
//! learner's program does.

use crate::syntax::{self, Diagnostic, DiagnosticKind, Parsed, Severity};

/// One problem the learner should know about.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CodeProblem {
    /// One-based line.
    pub line: u32,
    /// One-based column.
    pub column: u32,
    /// One-based last line.
    pub end_line: u32,
    /// One-based last column.
    pub end_column: u32,
    /// `error` or `warning`.
    pub severity: String,
    /// The plain-English description.
    pub message: String,
    /// What kind of problem it is.
    pub kind: String,
    /// The name involved, when there is one.
    pub name: Option<String>,
    /// A name that looks like what was meant.
    pub suggestion: Option<String>,
}

/// The result of one check.
#[derive(Clone, Debug, Default)]
pub struct Check {
    pub problems: Vec<CodeProblem>,
    pub outline: Vec<syntax::OutlineItem>,
    pub tree: Vec<syntax::TreeNode>,
    pub todos: Vec<syntax::TodoItem>,
    /// Every use of a name, for lighting up the name under the cursor.
    pub names: Vec<crate::names::NameUse>,
}

/// The most problems one check reports.
const MAX_PROBLEMS: usize = 50;

/// Check the source and collect everything the interface needs.
///
/// The check never starts a Python process, so it stays fast even for a long
/// file.
pub fn check(source: &str) -> Check {
    let mut check = Check {
        todos: syntax::todos(source),
        ..Check::default()
    };
    let Some(parsed) = Parsed::parse(source) else {
        return check;
    };
    check.outline = parsed.outline();
    check.tree = parsed.program_tree();

    let mut diagnostics: Vec<Diagnostic> = parsed.syntax_diagnostics();
    // A file that does not parse cannot be analysed for names: the parser's
    // recovery makes the tree meaningless.
    if diagnostics.is_empty() {
        diagnostics.extend(parsed.name_diagnostics());
        check.names = crate::names::uses(parsed.root(), source);
    }
    diagnostics.sort_by_key(|problem| {
        (
            problem.line,
            problem.column,
            matches!(problem.kind, DiagnosticKind::Syntax),
        )
    });
    // "Fix the first, ignore the rest": after one syntax mistake the parser
    // is lost, so the mistakes it reports after it are mostly echoes of the
    // first one.
    if diagnostics
        .first()
        .is_some_and(|first| matches!(first.kind, DiagnosticKind::Syntax))
    {
        diagnostics.truncate(1);
    }

    for diagnostic in diagnostics.into_iter().take(MAX_PROBLEMS) {
        check.problems.push(CodeProblem {
            line: diagnostic.line,
            column: diagnostic.column,
            end_line: diagnostic.end_line,
            end_column: diagnostic.end_column,
            severity: match diagnostic.severity {
                Severity::Error => "error".into(),
                Severity::Warning => "warning".into(),
            },
            message: diagnostic.message,
            kind: match diagnostic.kind {
                DiagnosticKind::Syntax => "syntax".into(),
                DiagnosticKind::Undefined => "undefined".into(),
                DiagnosticKind::UsedBeforeAssignment => "used-before-assignment".into(),
            },
            name: None,
            suggestion: None,
        });
    }
    check
}

/// The names the learner has created in this file.
///
/// Used for the completion list.
pub fn known_names(source: &str) -> Vec<String> {
    let Some(parsed) = Parsed::parse(source) else {
        return Vec::new();
    };
    let mut names: Vec<String> = Vec::new();
    for item in parsed.outline() {
        names.push(item.name);
    }
    names.sort();
    names.dedup();
    names
}

/// The words that come after a dot, for the completion list.
pub fn attribute_of(source: &str, word: &str) -> Option<String> {
    let parsed = Parsed::parse(source)?;
    let tree = parsed.root();
    let mut found = None;
    let mut stack = vec![tree];
    while let Some(node) = stack.pop() {
        if node.kind() == "attribute" {
            let object = node.child_by_field_name("object");
            let attribute = node.child_by_field_name("attribute");
            if let (Some(object), Some(attribute)) = (object, attribute) {
                let object_text = object.utf8_text(source.as_bytes()).unwrap_or("");
                let attribute_text = attribute.utf8_text(source.as_bytes()).unwrap_or("");
                if object_text == word && found.is_none() {
                    found = Some(attribute_text.to_string());
                }
            }
        }
        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            stack.push(child);
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_first_syntax_mistake_is_reported() {
        let check = check(
            "print('a'
x = = 2
if y
    pass
",
        );
        assert_eq!(check.problems.len(), 1, "{:?}", check.problems);
        assert_eq!(check.problems[0].kind, "syntax");
        assert!(check.names.is_empty(), "names wait for code that parses");
    }

    #[test]
    fn every_missing_name_is_still_listed() {
        let check = check(
            "print(nme)
print(totl)
",
        );
        assert_eq!(check.problems.len(), 2, "{:?}", check.problems);
        assert_eq!(check.problems[0].line, 1);
        assert!(!check.names.is_empty());
    }

    #[test]
    fn a_clean_file_has_no_problems() {
        let check = check("x = 1\nprint(x)\n");
        assert!(check.problems.is_empty(), "{:?}", check.problems);
    }

    #[test]
    fn a_syntax_error_is_reported() {
        let check = check("if x = 1:\n    pass\n");
        assert_eq!(check.problems.len(), 1, "{:?}", check.problems);
        assert_eq!(check.problems[0].kind, "syntax");
        assert_eq!(check.problems[0].severity, "error");
    }

    #[test]
    fn an_unknown_name_is_reported() {
        let check = check("print(nme)\n");
        assert_eq!(check.problems.len(), 1, "{:?}", check.problems);
        assert_eq!(check.problems[0].kind, "undefined");
        assert!(check.problems[0].message.contains("nme"));
    }

    #[test]
    fn the_check_never_runs_the_code() {
        // The check must not create a file, even though the code would.
        let dir = tempfile::tempdir().expect("temp dir");
        let marker = dir.path().join("created.txt");
        let code = format!("open({:?}, 'w').write('x')", marker.display().to_string());
        check(&code);
        assert!(!marker.exists(), "the code was run");
    }

    #[test]
    fn the_check_needs_no_python() {
        // This works because everything happens in Rust.
        let check = check("import math\nprint(math.pi)\n");
        assert!(check.problems.is_empty());
    }

    #[test]
    fn the_outline_and_tree_come_with_the_check() {
        let check = check("def f():\n    if True:\n        pass\n");
        assert_eq!(check.outline.len(), 1);
        assert_eq!(check.tree.len(), 1);
        assert_eq!(check.tree[0].label, "def");
    }
}
