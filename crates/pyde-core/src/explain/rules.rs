//! The rules that turn an error into an explanation.
//!
//! Every rule is independent, matches on facts rather than on Python's exact
//! wording where it can, and is written for someone in their first weeks of
//! programming. The order matters: the first rule that matches wins, so the
//! specific ones come before the general ones.

use crate::explain::{Example, code, on_line, value_notes};
use crate::report::ErrorReport;

/// What a rule produces.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RuleOutput {
    pub title: String,
    pub summary: String,
    pub steps: Vec<String>,
    pub example: Option<Example>,
}

/// One rule.
pub struct Rule {
    pub id: &'static str,
    pub test: fn(&ErrorReport) -> bool,
    pub explain: fn(&ErrorReport) -> Result<RuleOutput, String>,
}

/// The modules beginners forget to import.
const COMMON_MODULES: [&str; 11] = [
    "math",
    "random",
    "time",
    "datetime",
    "os",
    "sys",
    "json",
    "re",
    "string",
    "statistics",
    "turtle",
];

/// The functions a beginner is likely to use.
const BUILTIN_FUNCTIONS: [&str; 22] = [
    "abs", "all", "any", "dict", "float", "input", "int", "len", "list", "max", "min", "open",
    "print", "range", "round", "set", "sorted", "str", "sum", "tuple", "type", "sum",
];

/// The names on PyPI differ from the names beginners try to import.
const PIP_NAMES: [(&str, &str); 6] = [
    ("cv2", "opencv-python"),
    ("PIL", "pillow"),
    ("sklearn", "scikit-learn"),
    ("bs4", "beautifulsoup4"),
    ("yaml", "pyyaml"),
    ("dotenv", "python-dotenv"),
];

/// The words that open a block and need a colon.
const BLOCK_WORDS: &str =
    "`if`, `elif`, `else`, `for`, `while`, `def`, `class`, `try`, `except`, `finally`, `with`";

/// The words Python keeps for itself.
const RESERVED_WORDS: &str = "`if`, `else`, `elif`, `for`, `while`, `def`, `class`, `return`, \
                             `import`, `from`, `and`, `or`, `not`, `in`, `is`, `lambda`, `None`, \
                             `True`, `False`, `try`, `except`, `finally`, `with`, `pass`, `break`, \
                             `continue`, `global`, `nonlocal`, `yield`, `async`, `await`, `raise`";

fn lower(report: &ErrorReport) -> String {
    report.message.to_lowercase()
}

/// The names in quotes in a message.
fn quoted_names(message: &str) -> Vec<String> {
    let mut names = Vec::new();
    let mut rest = message;
    while let Some(start) = rest.find('\'') {
        let after = &rest[start + 1..];
        match after.find('\'') {
            Some(end) => {
                names.push(after[..end].to_string());
                rest = &after[end + 1..];
            }
            None => break,
        }
    }
    names
}

/// The name in the message, as the agent reported it.
fn reported_name(report: &ErrorReport) -> String {
    report.details.name.clone().unwrap_or_else(|| {
        quoted_names(&report.message)
            .first()
            .cloned()
            .unwrap_or_default()
    })
}

/// The explanation for a value that is `None`.
pub fn none_output() -> RuleOutput {
    RuleOutput {
        title: "A value is `None`".into(),
        summary: "Somewhere along the way this value was set to `None`, and `None` is not a \
                  number or a list, so it cannot be used as one."
            .into(),
        steps: vec![
            "Look at the line before, and find where the value was set to `None`.".to_string(),
            "A function that returns nothing gives back `None`.".to_string(),
            "Check that the function actually returned a value.".to_string(),
        ],
        example: None,
    }
}

/// The explanation for a file that hides a standard-library module.
pub fn shadowed_output(module: &str, path: Option<&str>) -> RuleOutput {
    let where_ = match path {
        Some(path) => format!(" Your file `{path}` has the same name."),
        None => String::new(),
    };
    RuleOutput {
        title: format!("Your file hides Python's `{module}` module"),
        summary: format!(
            "Python's `{module}` module is hidden by one of your own files.{where_} When you \
             `import {module}`, your file is used instead of Python's."
        ),
        steps: vec![
            format!("Rename your file, so its name is not `{module}.py`."),
            "Delete the `__pycache__` folder next to it, so the old copy is not used.".to_string(),
            format!("Then `import {module}` will use Python's own module again."),
        ],
        example: None,
    }
}

// --------------------------------------------------------------------------- //
// The rules
// --------------------------------------------------------------------------- //

/// Every rule, ordered from the most specific to the most general.
pub static RULES: &[Rule] = &[
    // ---- syntax that looks like other syntax -----------------------------
    Rule {
        id: "syntax-else-if",
        test: |report| {
            report.error_type == "SyntaxError"
                && report
                    .source_line
                    .as_deref()
                    .is_some_and(|line| line.trim_start().starts_with("else if"))
        },
        explain: |report| {
            Ok(RuleOutput {
                title: "Python writes `elif`, not `else if`".into(),
                summary: "To test another condition after an `if`, Python uses one word: `elif`."
                    .into(),
                steps: vec![
                    format!("Change `else if` to `elif` on {}.", on_line(report)),
                    "Keep the colon at the end of the line.".to_string(),
                ],
                example: Some(Example {
                    wrong: "if x > 0:\n    print(\"big\")\nelse if x < 0:\n    print(\"small\")"
                        .into(),
                    right: "if x > 0:\n    print(\"big\")\nelif x < 0:\n    print(\"small\")"
                        .into(),
                }),
            })
        },
    },
    Rule {
        id: "syntax-keyword-as-name",
        test: |report| {
            if report.error_type != "SyntaxError" {
                return false;
            }
            let Some(line) = report.source_line.as_deref() else {
                return false;
            };
            let trimmed = line.trim_start();
            let Some(word) = trimmed.split_whitespace().next() else {
                return false;
            };
            let Some(rest) = trimmed.strip_prefix(word) else {
                return false;
            };
            let rest = rest.trim_start();
            if !rest.starts_with('=') || rest.starts_with("==") {
                return false;
            }
            crate::syntax::KEYWORDS.contains(&word)
        },
        explain: |report| {
            let line = report.source_line.clone().unwrap_or_default();
            let word = line.split_whitespace().next().unwrap_or("").to_string();
            Ok(RuleOutput {
                title: format!("`{word}` is a Python word and can't be a variable name"),
                summary: "Python keeps some words for itself, like `if`, `for` and `class`. They \
                          can't hold values."
                    .into(),
                steps: vec![
                    format!("Give the variable another name, for example `{word}_value`."),
                    format!("These words are reserved: {RESERVED_WORDS}."),
                ],
                example: Some(Example {
                    wrong: format!("{word} = 10"),
                    right: format!("{word}_value = 10"),
                }),
            })
        },
    },
    // ---- syntax ---------------------------------------------------------
    Rule {
        id: "syntax-missing-colon",
        test: |report| report.error_type == "SyntaxError" && lower(report).contains("expected ':'"),
        explain: |report| {
            Ok(RuleOutput {
                title: "Missing colon `:`".into(),
                summary: "A line that opens a block has to end with a colon.".into(),
                steps: vec![
                    format!("Put a `:` at the end of {}.", on_line(report)),
                    format!("These words open a block: {BLOCK_WORDS}."),
                ],
                example: Some(Example {
                    wrong: "if x > 0\n    print(\"big\")".into(),
                    right: "if x > 0:\n    print(\"big\")".into(),
                }),
            })
        },
    },
    Rule {
        id: "syntax-unclosed-bracket",
        test: |report| {
            let message = lower(report);
            report.error_type == "SyntaxError"
                && (message.contains("was never closed") || message.contains("was never closed"))
        },
        explain: |report| {
            let bracket = if lower(report).contains("'('") {
                "("
            } else if lower(report).contains("'['") {
                "["
            } else {
                "{"
            };
            Ok(RuleOutput {
                title: format!("A `{bracket}` is never closed"),
                summary: "One of the brackets in this line is missing its partner, so Python \
                          does not know where the line ends."
                    .into(),
                steps: vec![
                    format!("Count the `{bracket}` and `)` on {}.", on_line(report)),
                    "Every `(` needs a `)`, every `[` needs a `]`.".to_string(),
                ],
                example: None,
            })
        },
    },
    Rule {
        id: "syntax-unmatched-bracket",
        test: |report| {
            let message = lower(report);
            report.error_type == "SyntaxError"
                && (message.contains("unmatched ')")
                    || message.contains("unmatched ']")
                    || message.contains("unmatched '}")
                    || message.contains("does not match"))
        },
        explain: |report| {
            Ok(RuleOutput {
                title: "Extra or mismatched closing bracket".into(),
                summary: "There is a closing bracket here that has no opening partner.".into(),
                steps: vec![
                    format!("Look at {}.", on_line(report)),
                    "Remove the extra bracket, or open one earlier in the line.".to_string(),
                ],
                example: None,
            })
        },
    },
    Rule {
        id: "syntax-assign-in-condition",
        test: |report| {
            let message = lower(report);
            let starts_with_if = report.source_line.as_deref().is_some_and(|line| {
                let trimmed = line.trim_start();
                trimmed.starts_with("if ")
                    || trimmed.starts_with("elif ")
                    || trimmed.starts_with("while ")
            });
            report.error_type == "SyntaxError"
                && message.contains("maybe you meant '=='")
                && starts_with_if
        },
        explain: |report| {
            Ok(RuleOutput {
                title: "Use `==` to compare".into(),
                summary: "`=` gives a value to a name. To ask whether two things are equal, \
                          Python uses `==`."
                    .into(),
                steps: vec![
                    format!("Change the `=` to `==` on {}.", on_line(report)),
                    "`=` stores, `==` asks a question.".to_string(),
                ],
                example: Some(Example {
                    wrong: "if x = 5:\n    print(\"five\")".into(),
                    right: "if x == 5:\n    print(\"five\")".into(),
                }),
            })
        },
    },
    Rule {
        id: "syntax-assign-target",
        test: |report| {
            report.error_type == "SyntaxError" && lower(report).contains("cannot assign to")
        },
        explain: |report| {
            Ok(RuleOutput {
                title: "The left side of `=` must be a name".into(),
                summary: "Only a name can hold a value. A number, a word in quotes or a \
                          calculation cannot."
                    .into(),
                steps: vec![
                    format!("Look at what is left of the `=` on {}.", on_line(report)),
                    "Use a name on the left, and put the value on the right.".to_string(),
                ],
                example: Some(Example {
                    wrong: "5 = x".into(),
                    right: "x = 5".into(),
                }),
            })
        },
    },
    Rule {
        id: "syntax-unterminated-string",
        test: |report| {
            let message = lower(report);
            report.error_type == "SyntaxError"
                && (message.contains("unterminated string literal")
                    || message.contains("eol while scanning string")
                    || message.contains("eof while scanning string")
                    || message.contains("unterminated triple-quoted"))
        },
        explain: |report| {
            Ok(RuleOutput {
                title: "A string is missing its closing quote".into(),
                summary: "A text in quotes has to end with the same quote it started with.".into(),
                steps: vec![
                    format!("Look at {}.", on_line(report)),
                    "Add the missing `\"` at the end of the text.".to_string(),
                    "A `\"` inside the text has to be written as `\\\"`.".to_string(),
                ],
                example: Some(Example {
                    wrong: "print(\"hello)".into(),
                    right: "print(\"hello\")".into(),
                }),
            })
        },
    },
    Rule {
        id: "syntax-print-without-parentheses",
        test: |report| lower(report).contains("missing parentheses in call to 'print'"),
        explain: |report| {
            Ok(RuleOutput {
                title: "`print` needs parentheses".into(),
                summary: "In Python 3, the text to print goes inside brackets.".into(),
                steps: vec![format!("Put the text in brackets on {}.", on_line(report))],
                example: Some(Example {
                    wrong: "print \"hello\"".into(),
                    right: "print(\"hello\")".into(),
                }),
            })
        },
    },
    Rule {
        id: "syntax-missing-comma",
        test: |report| lower(report).contains("perhaps you forgot a comma"),
        explain: |report| {
            Ok(RuleOutput {
                title: "Missing comma".into(),
                summary: "Two things next to each other have to be separated by a comma.".into(),
                steps: vec![
                    format!("Look between the two pieces on {}.", on_line(report)),
                    "Add a `,` after the first one.".to_string(),
                    "In a list, each item ends with a comma.".to_string(),
                ],
                example: Some(Example {
                    wrong: "numbers = [1 2 3]".into(),
                    right: "numbers = [1, 2, 3]".into(),
                }),
            })
        },
    },
    Rule {
        id: "syntax-invalid-character",
        test: |report| {
            let message = lower(report);
            report.error_type == "SyntaxError"
                && (message.contains("invalid character")
                    || message.contains("invalid non-printable character"))
        },
        explain: |report| {
            Ok(RuleOutput {
                title: "A character Python doesn't understand".into(),
                summary: "There is a symbol on this line that is not part of Python.".into(),
                steps: vec![
                    format!("Look at {}.", on_line(report)),
                    "Smart quotes (“ ”) have to be replaced with plain ones (\" \").".to_string(),
                    "The dash `–` has to be the minus sign `-`.".to_string(),
                ],
                example: None,
            })
        },
    },
    Rule {
        id: "indent-expected",
        test: |report| {
            report.error_type == "IndentationError"
                && lower(report).contains("expected an indented block")
        },
        explain: |report| {
            Ok(RuleOutput {
                title: "This block is empty".into(),
                summary: "The line opens a block, but nothing is inside it.".into(),
                steps: vec![
                    format!("Put the next line under {}.", on_line(report)),
                    "Indent it with 4 spaces, or press the Tab key.".to_string(),
                    "Or write `pass` to say that the block is empty on purpose.".to_string(),
                ],
                example: Some(Example {
                    wrong: "if x > 0:\nprint(\"big\")".into(),
                    right: "if x > 0:\n    print(\"big\")".into(),
                }),
            })
        },
    },
    Rule {
        id: "indent-unexpected",
        test: |report| {
            report.error_type == "IndentationError" && lower(report).contains("unexpected indent")
        },
        explain: |report| {
            Ok(RuleOutput {
                title: "This line is indented, but should not be".into(),
                summary: "There is nothing above this line that this line could belong to.".into(),
                steps: vec![
                    format!("Remove the indent from {}.", on_line(report)),
                    "Only lines inside a block are indented.".to_string(),
                ],
                example: None,
            })
        },
    },
    Rule {
        id: "indent-unindent-mismatch",
        test: |report| {
            lower(report).contains("unindent does not match any outer indentation level")
        },
        explain: |report| {
            Ok(RuleOutput {
                title: "Indentation does not line up".into(),
                summary: "This line is indented a different amount from the line it belongs \
                          with."
                    .into(),
                steps: vec![
                    format!("Look at {}.", on_line(report)),
                    "All the lines of one block need the same indent.".to_string(),
                    "Use 4 spaces for each level, and press Tab to indent.".to_string(),
                ],
                example: None,
            })
        },
    },
    Rule {
        id: "tab-error",
        test: |report| report.error_type == "TabError",
        explain: |report| {
            Ok(RuleOutput {
                title: "Tabs and spaces are mixed".into(),
                summary: "Some lines of this file are indented with tabs and some with spaces, \
                          and Python cannot tell how deep they are."
                    .into(),
                steps: vec![
                    "Use the Edit menu's \"Replace Tabs with Spaces\" to change every tab into 4 \
                     spaces."
                        .to_string(),
                    format!("Then check {}.", on_line(report)),
                ],
                example: None,
            })
        },
    },
    Rule {
        id: "syntax-generic",
        test: |report| {
            report.kind == "syntax"
                || matches!(
                    report.error_type.as_str(),
                    "SyntaxError" | "IndentationError"
                )
        },
        explain: |report| {
            let mut steps = vec![format!("Look at {}.", on_line(report))];
            if let Some(previous) = report.details.previous_line.as_deref() {
                steps.push(format!("The line before it is: {}", code(previous)));
                steps.push("The mistake is often on the line before the one marked.".to_string());
            }
            steps.push(
                "Check that every bracket has a partner and every colon is there.".to_string(),
            );
            Ok(RuleOutput {
                title: "Python could not understand this line".into(),
                summary: "Python reads the program from the top, and it stopped at this line \
                          because something there is not written the way Python expects."
                    .into(),
                steps,
                example: None,
            })
        },
    },
    // ---- types ----------------------------------------------------------
    Rule {
        id: "type-str-item-assignment",
        test: |report| lower(report).contains("'str' object does not support item assignment"),
        explain: |report| {
            Ok(RuleOutput {
                title: "Text can't be changed letter by letter".into(),
                summary: "A text is read-only in Python. To change one letter, you have to build \
                          a new text."
                    .into(),
                steps: vec![
                    format!("Look at {}.", on_line(report)),
                    "To change one letter, slice the text and build a new one.".to_string(),
                    "To change the whole text, give it a new value.".to_string(),
                ],
                example: Some(Example {
                    wrong: "word = \"cat\"\nword[0] = \"b\"".into(),
                    right: "word = \"bat\"".into(),
                }),
            })
        },
    },
    Rule {
        id: "type-str-as-int",
        test: |report| lower(report).contains("'str' object cannot be interpreted as an integer"),
        explain: |_| {
            Ok(RuleOutput {
                title: "A whole number was needed, but this is text".into(),
                summary: "The value here is text, and Python will not use text where a whole \
                          number is needed."
                    .into(),
                steps: vec![
                    "Wrap it in `int(...)` to turn the text into a number.".to_string(),
                    "Or read the number with `int(input(...))` in the first place.".to_string(),
                ],
                example: Some(Example {
                    wrong: "print(\"3\" + 4)".into(),
                    right: "print(int(\"3\") + 4)".into(),
                }),
            })
        },
    },
    Rule {
        id: "type-index-not-int",
        test: |report| lower(report).contains("indices must be integers or slices, not"),
        explain: |_| {
            Ok(RuleOutput {
                title: "List positions are numbers, not text".into(),
                summary: "To pick one item out of a list, you need its position as a number."
                    .into(),
                steps: vec![
                    "Wrap the position in `int(...)`.".to_string(),
                    "Remember that the first item is at position 0.".to_string(),
                ],
                example: Some(Example {
                    wrong: "items = [10, 20]\nprint(items[\"0\"])".into(),
                    right: "items = [10, 20]\nprint(items[0])".into(),
                }),
            })
        },
    },
    Rule {
        id: "type-none-operand",
        test: |report| report.error_type == "TypeError" && lower(report).contains("'nonetype'"),
        explain: |report| {
            let mut output = none_output();
            output.steps.insert(
                0,
                format!("The value used on {} is `None`.", on_line(report)),
            );
            Ok(output)
        },
    },
    Rule {
        id: "type-unsupported-operand",
        test: |report| lower(report).contains("unsupported operand type"),
        explain: |report| {
            let message = lower(report);
            let kinds = quoted_names(&report.message);
            let first = kinds.first().cloned().unwrap_or_default();
            let second = kinds.get(1).cloned().unwrap_or_default();
            let title = if !first.is_empty() && !second.is_empty() {
                format!("`{}` and `{}` cannot be used together", first, second)
            } else {
                "These two values cannot be used together".to_string()
            };
            let _ = message;
            Ok(RuleOutput {
                title,
                summary: "Python does not know how to do this with these two kinds of value."
                    .into(),
                steps: vec![
                    "Check what the values are on the line marked.".to_string(),
                    "Text and numbers need different handling: use `int(...)` or `str(...)` to \
                     change one into the other."
                        .to_string(),
                ],
                example: Some(Example {
                    wrong: "print(\"age: \" + 12)".into(),
                    right: "print(\"age: \" + str(12))".into(),
                }),
            })
        },
    },
    Rule {
        id: "type-not-callable",
        test: |report| lower(report).contains("object is not callable"),
        explain: |report| {
            let hidden = report
                .values
                .iter()
                .chain(report.locals.iter())
                .find(|value| {
                    BUILTIN_FUNCTIONS.contains(&value.name.as_str())
                        && !matches!(
                            value.type_name.as_str(),
                            "function" | "builtin_function_or_method"
                        )
                });
            if let Some(value) = hidden {
                return Ok(RuleOutput {
                    title: format!("`{}` is a value, not a function", value.name),
                    summary: format!(
                        "A value called `{}` was stored earlier, and it hides Python's own \
                         `{}` function.",
                        value.name, value.name
                    ),
                    steps: vec![
                        format!(
                            "Rename your variable, so it does not use the name `{}`.",
                            value.name
                        ),
                        "Then Python's own function is free to be used again.".to_string(),
                    ],
                    example: None,
                });
            }
            let kinds = quoted_names(&report.message);
            let kind = kinds.first().cloned().unwrap_or_else(|| "value".into());
            Ok(RuleOutput {
                title: format!("A {} was used like a function", kind),
                summary: "The brackets `()` mean \"do this\". This value is not something that \
                          can be done."
                    .into(),
                steps: vec![
                    "Check what is in the brackets on the line marked.".to_string(),
                    "If it should be a number, maybe it needs `*` before it, as in `2 * (3 + 4)`."
                        .to_string(),
                ],
                example: Some(Example {
                    wrong: "print(2 * (3 + 4))".into(),
                    right: "print(2 * 3 + 4)".into(),
                }),
            })
        },
    },
    Rule {
        id: "type-not-subscriptable",
        test: |report| lower(report).contains("object is not subscriptable"),
        explain: |report| {
            let kinds = quoted_names(&report.message);
            let kind = kinds.first().cloned().unwrap_or_default();
            if kind == "NoneType" {
                let mut output = none_output();
                output.title = "A value is `None`".into();
                output.summary =
                    "Somewhere along the way this value was set to `None`, and `None` has \
                     nothing inside it, so `[ ]` cannot be used on it."
                        .into();
                return Ok(output);
            }
            if matches!(
                kind.as_str(),
                "function" | "builtin_function_or_method" | "method"
            ) {
                return Ok(RuleOutput {
                    title: "Use `( )` to call a function, not `[ ]`".into(),
                    summary: "Square brackets pick one item out of a list. This is a function, \
                              so it has to be called with round brackets."
                        .into(),
                    steps: vec!["Change the square brackets to round ones.".to_string()],
                    example: Some(Example {
                        wrong: "print = len(\"abc\")\nprint(print[0])".into(),
                        right: "size = len(\"abc\")\nprint(size)".into(),
                    }),
                });
            }
            Ok(RuleOutput {
                title: "Can't use `[ ]` on this".into(),
                summary: "Square brackets pick one item out of a list. This value is not a list, \
                          so it has nothing to pick."
                    .into(),
                steps: vec![
                    "Check what is in the brackets on the line marked.".to_string(),
                    "If it should be a list, build it with `[ ]` first.".to_string(),
                ],
                example: None,
            })
        },
    },
    Rule {
        id: "type-not-iterable",
        test: |report| {
            let message = lower(report);
            message.contains("'int' object is not iterable")
                || message.contains("'float' object is not iterable")
        },
        explain: |report| {
            Ok(RuleOutput {
                title: "Can't loop over a number".into(),
                summary: "A `for` loop goes through the items of a list, a text or a range. A \
                          single number is not a group of items."
                    .into(),
                steps: vec![
                    format!("Look at what is being looped over on {}.", on_line(report)),
                    "To repeat a number of times, use `range(...)`.".to_string(),
                ],
                example: Some(Example {
                    wrong: "for number in 5:\n    print(number)".into(),
                    right: "for number in range(5):\n    print(number)".into(),
                }),
            })
        },
    },
    Rule {
        id: "type-missing-argument",
        test: |report| {
            let message = lower(report);
            message.contains("required positional argument")
                || message.contains("required keyword-only argument")
        },
        explain: |report| {
            let names = quoted_names(&report.message);
            let list = names
                .iter()
                .map(|name| code(name))
                .collect::<Vec<_>>()
                .join(", ");
            Ok(RuleOutput {
                title: "This function needs more values".into(),
                summary: "The function was called with fewer values than it needs.".into(),
                steps: vec![
                    format!(
                        "Pass the missing value{}: {}.",
                        if names.len() == 1 { "" } else { "s" },
                        list
                    ),
                    "Check how the function is defined, and how it is called.".to_string(),
                ],
                example: None,
            })
        },
    },
    Rule {
        id: "type-too-many-arguments",
        test: |report| {
            let message = lower(report);
            message.contains("positional argument") || message.contains("positional arguments")
        },
        explain: |report| {
            let message = report.message.clone();
            let takes = extract_number(&message, "takes ");
            let given = extract_number(&message, " but ");
            let mut steps =
                vec!["Check how the function is defined, and how it is called.".to_string()];
            let mut example = None;
            if let (Some(takes), Some(given)) = (takes, given)
                && given == takes + 1
                && report.values.iter().any(|value| value.name == "self")
            {
                return Ok(RuleOutput {
                    title: "Did you forget `self`?".into(),
                    summary: "A method inside a class always takes the object it belongs to as \
                              its first value."
                        .into(),
                    steps: vec![
                        "Call the method on the object, like `object.method()`.".to_string(),
                    ],
                    example: None,
                });
            }
            if let (Some(takes), Some(given)) = (takes, given) {
                steps.insert(
                    0,
                    format!(
                        "The function takes {takes} value{}, but {given} were given.",
                        if takes == 1 { "" } else { "s" }
                    ),
                );
                example = Some(Example {
                    wrong: "def greet(name):\n    print(name)\n\ngreet(\"Ada\", \"Hi\")".into(),
                    right: "def greet(name):\n    print(name)\n\ngreet(\"Ada\")".into(),
                });
            }
            Ok(RuleOutput {
                title: "This function got too many values".into(),
                summary: "The function was called with more values than it can take.".into(),
                steps,
                example,
            })
        },
    },
    // ---- values ---------------------------------------------------------
    Rule {
        id: "value-not-in-list",
        test: |report| {
            let message = lower(report);
            message.contains("not in list") || message.contains("is not in list")
        },
        explain: |_| {
            Ok(RuleOutput {
                title: "That value isn't in the list".into(),
                summary: "The `in` test asks whether the list holds that value, and it does \
                          not."
                    .into(),
                steps: vec![
                    "Check the spelling of the value.".to_string(),
                    "Check the spelling of the items in the list.".to_string(),
                ],
                example: None,
            })
        },
    },
    Rule {
        id: "value-math-domain",
        test: |report| {
            let message = lower(report);
            message.contains("math domain error")
                || message.contains("expected a nonnegative input")
                || message.contains("expected a positive input")
        },
        explain: |_| {
            Ok(RuleOutput {
                title: "This math function can't take that number".into(),
                summary: "Some numbers do not make sense for some calculations, and this is one \
                          of them."
                    .into(),
                steps: vec![
                    "The square root needs a number that is 0 or more.".to_string(),
                    "Check the number that was used.".to_string(),
                ],
                example: Some(Example {
                    wrong: "import math\nprint(math.sqrt(-4))".into(),
                    right: "import math\nprint(math.sqrt(4))".into(),
                }),
            })
        },
    },
    Rule {
        id: "value-int-parse",
        test: |report| lower(report).contains("invalid literal for int()"),
        explain: |report| {
            let raw = quoted_names(&report.message);
            let text = raw.first().cloned().unwrap_or_default();
            let trimmed = text.trim_matches('\'').to_string();
            let mut steps = Vec::new();
            let mut summary = format!(
                "`int()` turns text into a whole number. The text {} is not a whole number.",
                code(&format!("'{trimmed}'"))
            );
            if trimmed.is_empty() {
                summary = "`int()` turns text into a whole number. The text was empty.".into();
                steps.push("Maybe Enter was pressed without typing anything.".to_string());
            } else if trimmed.parse::<f64>().is_ok() {
                steps.push("The text has a dot in it, so use `float(...)` instead.".to_string());
            } else {
                steps.push(
                    "Make sure the text is a whole number, with no extra letters.".to_string(),
                );
            }
            steps.push("Or catch the mistake and ask again.".to_string());
            Ok(RuleOutput {
                title: format!("`int()` could not turn '{trimmed}' into a whole number"),
                summary,
                steps,
                example: Some(Example {
                    wrong: "print(int(\"3.5\"))".into(),
                    right: "print(float(\"3.5\"))".into(),
                }),
            })
        },
    },
    Rule {
        id: "value-float-parse",
        test: |report| lower(report).contains("could not convert string to float"),
        explain: |report| {
            let raw = quoted_names(&report.message);
            let text = raw.first().cloned().unwrap_or_default();
            let trimmed = text.trim_matches('\'').to_string();
            Ok(RuleOutput {
                title: format!("`float()` could not turn '{trimmed}' into a number"),
                summary: "`float()` turns text into a number. This text is not a number.".into(),
                steps: vec![
                    "Make sure the text is a number, with no extra letters.".to_string(),
                    "Or catch the mistake and ask again.".to_string(),
                ],
                example: None,
            })
        },
    },
    Rule {
        id: "value-unpack",
        test: |report| {
            let message = lower(report);
            message.contains("not enough values to unpack")
                || message.contains("too many values to unpack")
        },
        explain: |report| {
            let too_many = lower(report).contains("too many values");
            Ok(RuleOutput {
                title: "The number of names doesn't match the number of values".into(),
                summary: "When several names are given several values at once, the two counts \
                          have to be the same."
                    .into(),
                steps: vec![
                    if too_many {
                        "There are more values than names. Remove a name, or give it more values."
                            .to_string()
                    } else {
                        "There are more names than values. Remove a name, or give it more values."
                            .to_string()
                    },
                    "Count the names on the left and the values on the right.".to_string(),
                ],
                example: Some(Example {
                    wrong: "a, b = [1, 2, 3]".into(),
                    right: "a, b, c = [1, 2, 3]".into(),
                }),
            })
        },
    },
    Rule {
        id: "index-out-of-range",
        test: |report| {
            report.error_type == "IndexError" && lower(report).contains("index out of range")
        },
        explain: |report| {
            let mut steps = vec![
                "The first item of a list is at position 0, so the last one is at position \
                 `len(your_list) - 1`."
                    .to_string(),
            ];
            let name = reported_name(report);
            for value in report.values.iter().chain(report.locals.iter()) {
                if let Some(length) = value.length
                    && (name.is_empty() || value.name == name)
                {
                    let last = length.saturating_sub(1);
                    steps.push(format!(
                        "{} has {length} item{}, so the valid positions are 0 to {last}.",
                        code(&value.name),
                        if length == 1 { "" } else { "s" }
                    ));
                    break;
                }
            }
            steps.push(
                "A `for` loop can go through every item without needing a position.".to_string(),
            );
            Ok(RuleOutput {
                title: "That position doesn't exist".into(),
                summary: "The program asked for an item at a position that the list does not \
                          have."
                    .into(),
                steps,
                example: None,
            })
        },
    },
    Rule {
        id: "key-missing",
        test: |report| report.error_type == "KeyError",
        explain: |report| {
            let key = report.details.key.clone().unwrap_or_else(|| {
                quoted_names(&report.message)
                    .first()
                    .cloned()
                    .unwrap_or_default()
            });
            let mut steps = vec![format!(
                "Check that the key {} is written the same way.",
                code(&key)
            )];
            for value in report.values.iter().chain(report.locals.iter()) {
                if let Some(keys) = &value.keys
                    && !keys.is_empty()
                {
                    let list = keys
                        .iter()
                        .map(|key| code(key))
                        .collect::<Vec<_>>()
                        .join(", ");
                    steps.push(format!("The dictionary has these keys: {list}."));
                    break;
                }
            }
            steps.push("Use `dictionary.get(key, default)` to have a fallback.".to_string());
            Ok(RuleOutput {
                title: format!("The key {key} is not in the dictionary"),
                summary: "A dictionary holds named values, and it does not hold this one.".into(),
                steps,
                example: None,
            })
        },
    },
    // ---- names ----------------------------------------------------------
    Rule {
        id: "unbound-local",
        test: |report| report.error_type == "UnboundLocalError",
        explain: |report| {
            let name = reported_name(report);
            Ok(RuleOutput {
                title: format!("`{name}` is used before it gets a value in this function"),
                summary: "Python creates a variable the moment the function says it exists, \
                          and it is empty until then."
                    .into(),
                steps: vec![
                    "Give the variable a value before it is used.".to_string(),
                    "Or use `global` to change the variable outside the function.".to_string(),
                ],
                example: Some(Example {
                    wrong: "count = 0\ndef add():\n    count = count + 1".into(),
                    right: "count = 0\ndef add():\n    global count\n    count = count + 1".into(),
                }),
            })
        },
    },
    Rule {
        id: "name-typo",
        test: |report| report.error_type == "NameError" && report.details.suggestion.is_some(),
        explain: |report| {
            let name = reported_name(report);
            let suggestion = report.details.suggestion.clone().unwrap_or_default();
            Ok(RuleOutput {
                title: format!("Unknown name `{name}`. Did you mean `{suggestion}`?"),
                summary: format!(
                    "Python does not know a name called `{name}`, but `{suggestion}` looks very \
                     much like it."
                ),
                steps: vec![
                    format!("Change `{name}` to `{suggestion}`."),
                    "Check the spelling of the name everywhere it is used.".to_string(),
                ],
                example: None,
            })
        },
    },
    Rule {
        id: "name-module-not-imported",
        test: |report| {
            report.error_type == "NameError"
                && COMMON_MODULES.contains(&reported_name(report).as_str())
        },
        explain: |report| {
            let name = reported_name(report);
            Ok(RuleOutput {
                title: format!("`{name}` is a module that needs importing"),
                summary: format!(
                    "`{name}` comes with Python, but it has to be brought in before it can be \
                     used."
                ),
                steps: vec![
                    format!("Add `import {name}` at the top of the program."),
                    "Or use `from {name} import ...` for just one part of it.".to_string(),
                ],
                example: Some(Example {
                    wrong: "print(math.pi)".into(),
                    right: "import math\nprint(math.pi)".into(),
                }),
            })
        },
    },
    Rule {
        id: "name-undefined",
        test: |report| report.error_type == "NameError",
        explain: |report| {
            let name = reported_name(report);
            Ok(RuleOutput {
                title: format!("Unknown name `{name}`"),
                summary: "Python does not know this name, so it cannot use it.".into(),
                steps: vec![
                    "Was it created earlier in the program? Add a line that gives it a value."
                        .to_string(),
                    "Is it spelled the same everywhere it is used?".to_string(),
                    "Did you mean text? Text goes in quotes.".to_string(),
                ],
                example: Some(Example {
                    wrong: "print(name)".into(),
                    right: "name = \"Ada\"\nprint(name)".into(),
                }),
            })
        },
    },
    // ---- attributes, modules and files ---------------------------------
    Rule {
        id: "attribute-shadowed-module",
        test: |report| {
            report.details.shadowed_module.is_some()
                && matches!(report.error_type.as_str(), "AttributeError" | "ImportError")
        },
        explain: |report| {
            let module = report.details.shadowed_module.clone().unwrap_or_default();
            Ok(shadowed_output(
                &module,
                report.details.shadow_path.as_deref(),
            ))
        },
    },
    Rule {
        id: "attribute-partially-initialized",
        test: |report| lower(report).contains("partially initialized module"),
        explain: |report| {
            let module = quoted_names(&report.message)
                .first()
                .cloned()
                .unwrap_or_else(|| "your file".into());
            Ok(shadowed_output(&module, None))
        },
    },
    Rule {
        id: "attribute-none",
        test: |report| {
            report.error_type == "AttributeError"
                && report.details.object_type.as_deref() == Some("NoneType")
        },
        explain: |report| {
            let mut output = none_output();
            output.title = "A value is `None`".into();
            output.summary =
                "Somewhere along the way this value was set to `None`, and `None` has no parts, \
                 so it cannot give you one."
                    .into();
            output.steps.insert(
                0,
                format!("The value used on {} is `None`.", on_line(report)),
            );
            Ok(output)
        },
    },
    Rule {
        id: "attribute-typo",
        test: |report| report.error_type == "AttributeError" && report.details.suggestion.is_some(),
        explain: |report| {
            let name = reported_name(report);
            let suggestion = report.details.suggestion.clone().unwrap_or_default();
            let kind = report.details.object_type.clone().unwrap_or_default();
            Ok(RuleOutput {
                title: format!("`{kind}` has no `{name}`. Did you mean `{suggestion}`?"),
                summary: format!(
                    "The value does not have a part called `{name}`, but `{suggestion}` looks \
                     very much like it."
                ),
                steps: vec![
                    format!("Change `{name}` to `{suggestion}`."),
                    "Check the spelling everywhere it is used.".to_string(),
                ],
                example: None,
            })
        },
    },
    Rule {
        id: "attribute-generic",
        test: |report| report.error_type == "AttributeError",
        explain: |report| {
            let name = reported_name(report);
            let kind = report.details.object_type.clone().unwrap_or_default();
            Ok(RuleOutput {
                title: format!("`{kind}` doesn't have `{name}`"),
                summary: format!("The value here does not have a part called `{name}`."),
                steps: vec![
                    format!("Check what the value is on {}.", on_line(report)),
                    "Use `dir(value)` in the shell to see the parts it has.".to_string(),
                ],
                example: None,
            })
        },
    },
    Rule {
        id: "module-not-found",
        test: |report| report.error_type == "ModuleNotFoundError",
        explain: |report| {
            let name = reported_name(report);
            let pip_name = PIP_NAMES
                .iter()
                .find(|(from, _)| *from == name)
                .map(|(_, to)| to.to_string());
            let mut steps = vec![format!("Install it with: `python -m pip install {name}`")];
            if let Some(pip_name) = &pip_name {
                steps.insert(
                    0,
                    format!("The package is called `{pip_name}` on PyPI, not `{name}`."),
                );
                steps[1] = format!("Install it with: `python -m pip install {pip_name}`");
            }
            steps.push("Check the spelling of the name as well.".to_string());
            Ok(RuleOutput {
                title: format!("Python can't find the module `{name}`"),
                summary: "The module is not part of Python, and it is not installed either.".into(),
                steps,
                example: None,
            })
        },
    },
    Rule {
        id: "import-name",
        test: |report| {
            report.error_type == "ImportError" && lower(report).contains("cannot import name")
        },
        explain: |report| {
            let names = quoted_names(&report.message);
            let module = names.first().cloned().unwrap_or_default();
            let name = names.get(1).cloned().unwrap_or_default();
            Ok(RuleOutput {
                title: format!("`{module}` has no `{name}`"),
                summary: format!(
                    "The module was found, but it does not have a part called `{name}`."
                ),
                steps: vec![
                    "Check the spelling of the name.".to_string(),
                    "Use `dir(module)` in the shell to see the names it has.".to_string(),
                ],
                example: None,
            })
        },
    },
    Rule {
        id: "file-not-found",
        test: |report| report.error_type == "FileNotFoundError",
        explain: |report| {
            let filename = report.details.filename.clone().unwrap_or_else(|| {
                quoted_names(&report.message)
                    .first()
                    .cloned()
                    .unwrap_or_default()
            });
            let mut steps = vec![format!(
                "Check that {} exists and is spelled right.",
                code(&filename)
            )];
            if let Some(cwd) = report.details.cwd.as_deref() {
                steps.push(format!("The program is running in {}.", code(cwd)));
            }
            if let Some(suggestion) = report.details.suggestion.as_deref() {
                steps.push(format!("Did you mean {suggestion}?"));
            }
            steps.push("On Windows, the file extension may be hidden.".to_string());
            Ok(RuleOutput {
                title: format!("Can't find the file {filename}"),
                summary: "Python looked for this file and it was not there.".into(),
                steps,
                example: None,
            })
        },
    },
    Rule {
        id: "permission-error",
        test: |report| report.error_type == "PermissionError",
        explain: |report| {
            let filename = report.details.filename.clone().unwrap_or_default();
            Ok(RuleOutput {
                title: "Not allowed to use this file".into(),
                summary: "Python found the file, but it is not allowed to open it that way.".into(),
                steps: vec![
                    if filename.is_empty() {
                        "Check that the file is not open in another program.".to_string()
                    } else {
                        format!(
                            "Check that {} is not open in another program.",
                            code(&filename)
                        )
                    },
                    "Check that the file is not read-only.".to_string(),
                    "A folder cannot be opened as a file.".to_string(),
                ],
                example: None,
            })
        },
    },
    Rule {
        id: "is-a-directory",
        test: |report| report.error_type == "IsADirectoryError",
        explain: |_| {
            Ok(RuleOutput {
                title: "That's a folder, not a file".into(),
                summary: "The program tried to open a folder as if it were a file.".into(),
                steps: vec![
                    "Check the path in the program.".to_string(),
                    "If you meant to look inside the folder, use `os.listdir(...)`.".to_string(),
                ],
                example: None,
            })
        },
    },
    // ---- the rest -------------------------------------------------------
    Rule {
        id: "zero-division",
        test: |report| report.error_type == "ZeroDivisionError",
        explain: |report| {
            let mut steps = vec![
                "Check the number that is being divided by.".to_string(),
                "You can ask first: `if count != 0:`.".to_string(),
            ];
            let notes = value_notes(&report.values);
            steps.extend(notes);
            Ok(RuleOutput {
                title: "Dividing by zero".into(),
                summary: "There is no answer when a number is divided by zero, so Python stops \
                          with this error."
                    .into(),
                steps,
                example: Some(Example {
                    wrong: "print(10 / 0)".into(),
                    right: "if divisor != 0:\n    print(10 / divisor)".into(),
                }),
            })
        },
    },
    Rule {
        id: "recursion",
        test: |report| report.error_type == "RecursionError",
        explain: |report| {
            let function = report.details.function.clone().unwrap_or_default();
            let mut steps = Vec::new();
            if !function.is_empty() {
                steps.push(format!(
                    "The function {} keeps calling itself, and never stops.",
                    code(&function)
                ));
            }
            steps.push(
                "Every function needs a way to stop: a condition that ends the calling."
                    .to_string(),
            );
            Ok(RuleOutput {
                title: "A function keeps calling itself".into(),
                summary: "The program asked for more steps than Python is willing to give.".into(),
                steps,
                example: Some(Example {
                    wrong: "def down(n):\n    return down(n - 1)".into(),
                    right: "def down(n):\n    if n <= 0:\n        return 0\n    return down(n - 1)"
                        .into(),
                }),
            })
        },
    },
    Rule {
        id: "eof-input",
        test: |report| report.error_type == "EOFError",
        explain: |_| {
            Ok(RuleOutput {
                title: "`input()` didn't get an answer".into(),
                summary: "The program asked for something, but there was nothing left to read."
                    .into(),
                steps: vec![
                    "Run the program again, type your answer in the box below the output, and \
                     press Enter."
                        .to_string(),
                    "Check that the program does not ask for more answers than it reads."
                        .to_string(),
                ],
                example: None,
            })
        },
    },
    Rule {
        id: "keyboard-interrupt",
        test: |report| report.error_type == "KeyboardInterrupt",
        explain: |_| {
            Ok(RuleOutput {
                title: "The program was interrupted".into(),
                summary: "The program was stopped while it was running.".into(),
                steps: vec!["Press Run to start it again.".to_string()],
                example: None,
            })
        },
    },
    Rule {
        id: "assertion",
        test: |report| report.error_type == "AssertionError",
        explain: |_| {
            Ok(RuleOutput {
                title: "An `assert` check failed".into(),
                summary: "The program checked something it expected to be true, and it was not."
                    .into(),
                steps: vec![
                    "Look at the `assert` line: it says what was expected.".to_string(),
                    "Print the values it checks to see which one is different.".to_string(),
                ],
                example: None,
            })
        },
    },
    Rule {
        id: "memory",
        test: |report| report.error_type == "MemoryError",
        explain: |_| {
            Ok(RuleOutput {
                title: "Out of memory".into(),
                summary: "The program tried to use more memory than the computer wanted to give \
                          it."
                .into(),
                steps: vec![
                    "Check whether the program builds a list that never stops growing.".to_string(),
                    "Close other programs that use a lot of memory.".to_string(),
                ],
                example: None,
            })
        },
    },
    Rule {
        id: "overflow",
        test: |report| report.error_type == "OverflowError",
        explain: |_| {
            Ok(RuleOutput {
                title: "The number got too big".into(),
                summary: "The result of the calculation is larger than Python can hold.".into(),
                steps: vec![
                    "Numbers that grow very fast, like `2 ** 10000`, are too big.".to_string(),
                    "Try a smaller number, or use `decimal` for very exact work.".to_string(),
                ],
                example: None,
            })
        },
    },
    Rule {
        id: "type-str-number-mix",
        test: |report| {
            let message = lower(report);
            message.contains("can only concatenate str")
                || message.contains("unsupported operand type(s) for +")
                || message.contains("unsupported operand type(s) for -")
                || message.contains("unsupported operand type(s) for *")
        },
        explain: |_| {
            Ok(RuleOutput {
                title: "Text and a number can't be added together".into(),
                summary: "One of the two values is text and the other is a number, and Python \
                          does not mix the two."
                    .into(),
                steps: vec![
                    "Use `str(...)` to turn the number into text, or `int(...)` to turn the text \
                     into a number."
                        .to_string(),
                    "Print the two values to see which one is which.".to_string(),
                ],
                example: Some(Example {
                    wrong: "print(\"total: \" + 5)".into(),
                    right: "print(\"total: \" + str(5))".into(),
                }),
            })
        },
    },
    // ---- the fallback ---------------------------------------------------
    Rule {
        id: "generic",
        test: |_| true,
        explain: |report| {
            Ok(RuleOutput {
                title: format!("The program stopped with a {}", report.error_type),
                summary: "Python stopped here and could not carry on.".into(),
                steps: vec![
                    format!("Look at {}.", on_line(report)),
                    "Read the message below: it says what Python expected.".to_string(),
                    "Try printing the values that are used on that line.".to_string(),
                ],
                example: None,
            })
        },
    },
];

/// The number after a phrase in a message.
fn extract_number(message: &str, after: &str) -> Option<i64> {
    let rest = message.split(after).nth(1)?.trim_start();
    let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    digits.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::explain::explain_error;
    use crate::report::{ErrorDetails, ValueInfo};

    fn runtime(error_type: &str, message: &str) -> ErrorReport {
        ErrorReport {
            kind: "runtime".into(),
            error_type: error_type.into(),
            message: message.into(),
            ..Default::default()
        }
    }

    fn syntax(message: &str, source: &str) -> ErrorReport {
        ErrorReport {
            kind: "syntax".into(),
            error_type: "SyntaxError".into(),
            message: message.into(),
            source_line: Some(source.into()),
            ..Default::default()
        }
    }

    #[test]
    fn every_rule_explains_something() {
        for rule in RULES {
            // The rules that match everything are tested with a made-up error.
            let report = runtime("MadeUpError", "something odd happened");
            if (rule.test)(&report) {
                let output = (rule.explain)(&report).expect("explains");
                assert!(!output.title.is_empty(), "{}", rule.id);
                assert!(!output.summary.is_empty(), "{}", rule.id);
            }
        }
    }

    #[test]
    fn a_missing_colon_is_explained() {
        let report = syntax("expected ':'", "if x > 0");
        assert_eq!(explain_error(&report).rule_id, "syntax-missing-colon");
    }

    #[test]
    fn else_if_is_explained() {
        let report = syntax("invalid syntax", "else if x < 0:");
        assert_eq!(explain_error(&report).rule_id, "syntax-else-if");
    }

    #[test]
    fn a_keyword_as_a_name_is_explained() {
        let report = syntax("invalid syntax", "class = 5");
        assert_eq!(explain_error(&report).rule_id, "syntax-keyword-as-name");
    }

    #[test]
    fn a_module_that_was_not_imported_is_explained() {
        let report = runtime("NameError", "name 'math' is not defined");
        assert_eq!(explain_error(&report).rule_id, "name-module-not-imported");
    }

    #[test]
    fn an_unknown_name_is_explained() {
        let report = runtime("NameError", "name 'zzz' is not defined");
        assert_eq!(explain_error(&report).rule_id, "name-undefined");
    }

    #[test]
    fn a_typo_is_explained() {
        let mut report = runtime("NameError", "name 'nme' is not defined");
        report.details = ErrorDetails {
            name: Some("nme".into()),
            suggestion: Some("name".into()),
            ..Default::default()
        };
        assert_eq!(explain_error(&report).rule_id, "name-typo");
    }

    #[test]
    fn a_hidden_builtin_is_explained() {
        let mut report = runtime("TypeError", "'int' object is not callable");
        report.values = vec![ValueInfo {
            name: "sum".into(),
            type_name: "int".into(),
            repr: "5".into(),
            length: None,
            keys: None,
        }];
        let explanation = explain_error(&report);
        assert_eq!(explanation.rule_id, "type-not-callable");
        assert!(explanation.title.contains("sum"), "{}", explanation.title);
    }

    #[test]
    fn a_missing_colon_lists_the_block_words() {
        let report = syntax("expected ':'", "if x > 0");
        let explanation = explain_error(&report);
        assert!(
            explanation
                .steps
                .iter()
                .any(|step| step.contains("`while`"))
        );
    }

    #[test]
    fn a_missing_argument_lists_the_names() {
        let report = runtime(
            "TypeError",
            "greet() missing 1 required positional argument: 'name'",
        );
        let explanation = explain_error(&report);
        assert_eq!(explanation.rule_id, "type-missing-argument");
        assert!(explanation.steps.iter().any(|step| step.contains("name")));
    }

    #[test]
    fn a_shadowed_module_is_explained() {
        let mut report = runtime(
            "AttributeError",
            "module 'random' has no attribute 'randint'",
        );
        report.details = ErrorDetails {
            shadowed_module: Some("random".into()),
            shadow_path: Some("/project/random.py".into()),
            ..Default::default()
        };
        let explanation = explain_error(&report);
        assert_eq!(explanation.rule_id, "attribute-shadowed-module");
        assert!(explanation.title.contains("random"));
    }

    #[test]
    fn every_explanation_is_kind() {
        let reports = [
            runtime("NameError", "name 'x' is not defined"),
            runtime(
                "TypeError",
                "unsupported operand type(s) for +: 'int' and 'str'",
            ),
            runtime("ValueError", "invalid literal for int() with base 10: 'x'"),
            runtime("ZeroDivisionError", "division by zero"),
            runtime("IndexError", "list index out of range"),
            runtime("KeyError", "'missing'"),
            runtime("RecursionError", "maximum recursion depth exceeded"),
            runtime("FileNotFoundError", "No such file or directory: 'x.txt'"),
            syntax("expected ':'", "if x"),
        ];
        for report in &reports {
            let explanation = explain_error(report);
            assert!(!explanation.title.is_empty());
            assert!(!explanation.summary.is_empty());
            assert!(
                !explanation.summary.contains("Traceback"),
                "{}",
                explanation.summary
            );
        }
    }
}
