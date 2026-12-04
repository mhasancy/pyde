//! What the completion list and the parameter hint offer.
//!
//! Everything here reads the source only. Names from the standard library
//! come from the Python helper (`runner::ToolsServer`), which the app asks
//! separately.

use std::collections::BTreeSet;

use crate::syntax::{self, BUILTINS, KEYWORDS};

/// What the learner is typing at the cursor.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Typing {
    /// The part of the name typed so far.
    pub prefix: String,
    /// Where that part starts, in bytes.
    pub start: usize,
    /// The name before a dot, as in `math` for `math.sq`.
    pub object: Option<String>,
}

fn is_name_char(character: char) -> bool {
    character == '_' || character.is_alphanumeric()
}

fn floor_boundary(text: &str, offset: usize) -> usize {
    let mut offset = offset.min(text.len());
    while !text.is_char_boundary(offset) {
        offset -= 1;
    }
    offset
}

/// The start of the run of characters before `end` that `keep` accepts.
fn run_start(text: &str, end: usize, keep: impl Fn(char) -> bool) -> usize {
    text[..end]
        .char_indices()
        .rev()
        .take_while(|(_, character)| keep(*character))
        .last()
        .map_or(end, |(index, _)| index)
}

/// Reads the name being typed at `offset`, and the object before a dot.
pub fn typing_at(source: &str, offset: usize) -> Typing {
    let offset = floor_boundary(source, offset);
    let start = run_start(source, offset, is_name_char);
    let object = source[..start].strip_suffix('.').and_then(|before| {
        let object_start = run_start(before, before.len(), |c| is_name_char(c) || c == '.');
        let object = &before[object_start..];
        (!object.is_empty()).then(|| object.to_string())
    });
    Typing {
        prefix: source[start..offset].to_string(),
        start,
        object,
    }
}

/// The names a learner might want: the keywords, the common builtins, and
/// every name in the file.
pub fn words(source: &str) -> Vec<String> {
    let mut words: BTreeSet<String> = KEYWORDS
        .iter()
        .chain(BUILTINS.iter())
        .map(|word| word.to_string())
        .collect();
    if let Some(tree) = syntax::parse_tree(source) {
        let mut stack = vec![tree.root_node()];
        while let Some(node) = stack.pop() {
            if node.kind() == "identifier"
                && let Ok(text) = node.utf8_text(source.as_bytes())
            {
                words.insert(text.to_string());
            }
            let mut cursor = node.walk();
            stack.extend(node.children(&mut cursor));
        }
    }
    words.into_iter().collect()
}

/// The module a name stands for, from the file's `import` lines: `math` for
/// `import math`, and `os.path` for `import os.path as p` when asked for `p`.
pub fn module_named(source: &str, name: &str) -> Option<String> {
    let tree = syntax::parse_tree(source)?;
    let text = |node: tree_sitter::Node<'_>| node.utf8_text(source.as_bytes()).unwrap_or("");
    let mut stack = vec![tree.root_node()];
    while let Some(node) = stack.pop() {
        if node.kind() == "import_statement" {
            let mut cursor = node.walk();
            for child in node.named_children(&mut cursor) {
                match child.kind() {
                    "dotted_name" => {
                        let module = text(child);
                        if module == name || module.split('.').next() == Some(name) {
                            return Some(name.to_string());
                        }
                    }
                    "aliased_import" => {
                        let module = child.child_by_field_name("name").map(text);
                        let alias = child.child_by_field_name("alias").map(text);
                        if alias == Some(name) {
                            return module.map(str::to_string);
                        }
                    }
                    _ => {}
                }
            }
        }
        let mut cursor = node.walk();
        stack.extend(node.children(&mut cursor));
    }
    None
}

/// The call the cursor is inside, for the parameter hint.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Call {
    /// The function's name as written, such as `print` or `math.sqrt`.
    pub name: String,
    /// Which argument the cursor is on, from 0.
    pub argument: usize,
}

/// What a scan of the text before the cursor found.
struct Scan {
    /// Each open bracket: its position, whether it is `(`, and the commas in it.
    open: Vec<(usize, bool, usize)>,
    /// Whether the scan ended inside a comment or a string.
    in_text: bool,
}

/// Reads the text before `offset` once, skipping comments and strings. It
/// reads the text itself rather than the tree, because a line being typed is
/// rarely complete.
fn scan(source: &str, offset: usize) -> Scan {
    let bytes = &source.as_bytes()[..offset];
    let mut open: Vec<(usize, bool, usize)> = Vec::new();
    let mut in_text = false;
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'#' => {
                while index < bytes.len() && bytes[index] != b'\n' {
                    index += 1;
                }
                in_text = index >= bytes.len();
            }
            quote @ (b'\'' | b'"') => {
                let triple = bytes[index..].starts_with(&[quote; 3]);
                let width = if triple { 3 } else { 1 };
                index += width;
                let mut closed = false;
                while index < bytes.len() {
                    if bytes[index] == b'\\' {
                        index += 2;
                        continue;
                    }
                    // A one-line string that is never closed ends with its line.
                    if !triple && bytes[index] == b'\n' {
                        closed = true;
                        break;
                    }
                    if bytes[index..].starts_with(&[quote; 3][..width]) {
                        index += width - 1;
                        closed = true;
                        break;
                    }
                    index += 1;
                }
                in_text = !closed;
            }
            b'(' => open.push((index, true, 0)),
            b'[' | b'{' => open.push((index, false, 0)),
            b')' | b']' | b'}' => {
                open.pop();
            }
            b',' => {
                if let Some(last) = open.last_mut() {
                    last.2 += 1;
                }
            }
            _ => {}
        }
        index += 1;
    }
    Scan { open, in_text }
}

/// Whether `offset` is in code, not inside a comment or a string. The
/// completion list stays shut in comments and strings, where names are words.
pub fn is_code_at(source: &str, offset: usize) -> bool {
    !scan(source, floor_boundary(source, offset)).in_text
}

/// The call the parameter hint describes at `offset`: the function named
/// there when a `(` follows the name, or else the call the cursor is inside.
pub fn hint_call(source: &str, offset: usize) -> Option<Call> {
    let offset = floor_boundary(source, offset);
    let end = source[offset..]
        .char_indices()
        .find(|(_, character)| !is_name_char(*character))
        .map_or(source.len(), |(index, _)| offset + index);
    let after = source[end..].trim_start_matches([' ', '\t']);
    if after.starts_with('(') {
        let paren = source.len() - after.len();
        if let Some(call) = call_at(source, paren + 1) {
            return Some(Call {
                argument: 0,
                ..call
            });
        }
    }
    call_at(source, offset)
}

/// Finds the innermost unfinished call before `offset`.
pub fn call_at(source: &str, offset: usize) -> Option<Call> {
    let offset = floor_boundary(source, offset);
    let open = scan(source, offset).open;
    let &(paren, _, commas) = open.iter().rev().find(|(_, is_call, _)| *is_call)?;
    let before = source[..paren].trim_end();
    let start = run_start(before, before.len(), |c| is_name_char(c) || c == '.');
    let name = &before[start..];
    let first = name.split('.').next().unwrap_or("");
    if name.is_empty() || name.starts_with('.') || KEYWORDS.contains(&first) {
        return None;
    }
    Some(Call {
        name: name.to_string(),
        argument: commas,
    })
}

/// The signature of a function defined in the file, such as `area(width,
/// height=1)`. A dotted name is looked up by its last part.
pub fn signature_in_file(source: &str, name: &str) -> Option<String> {
    let last = name.rsplit('.').next()?;
    let tree = syntax::parse_tree(source)?;
    let mut stack = vec![tree.root_node()];
    while let Some(node) = stack.pop() {
        if node.kind() == "function_definition" {
            let found = node
                .child_by_field_name("name")
                .and_then(|name| name.utf8_text(source.as_bytes()).ok());
            if found == Some(last) {
                let parameters = node
                    .child_by_field_name("parameters")?
                    .utf8_text(source.as_bytes())
                    .ok()?;
                let parameters = parameters.split_whitespace().collect::<Vec<_>>().join(" ");
                let parameters = parameters.replace("( ", "(").replace(" )", ")");
                return Some(format!("{last}{parameters}"));
            }
        }
        let mut cursor = node.walk();
        stack.extend(node.children(&mut cursor));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_name_being_typed() {
        let typing = typing_at("x = pri", 7);
        assert_eq!(typing.prefix, "pri");
        assert_eq!(typing.start, 4);
        assert_eq!(typing.object, None);

        let typing = typing_at("import math\nmath.sq", 19);
        assert_eq!(typing.prefix, "sq");
        assert_eq!(typing.object.as_deref(), Some("math"));

        let typing = typing_at("os.path.", 8);
        assert_eq!(typing.prefix, "");
        assert_eq!(typing.object.as_deref(), Some("os.path"));
    }

    #[test]
    fn offers_keywords_builtins_and_the_files_names() {
        let words = words("total = 0\nfor item in items:\n    total += item\n");
        for word in ["total", "item", "items", "print", "while"] {
            assert!(words.iter().any(|w| w == word), "{word}");
        }
    }

    #[test]
    fn finds_the_module_behind_a_name() {
        let source = "import math\nimport os.path as p\nimport random as r\n";
        assert_eq!(module_named(source, "math").as_deref(), Some("math"));
        assert_eq!(module_named(source, "p").as_deref(), Some("os.path"));
        assert_eq!(module_named(source, "r").as_deref(), Some("random"));
        assert_eq!(module_named(source, "x"), None);
    }

    #[test]
    fn finds_the_call_and_the_argument() {
        let call = call_at("print(\"a, b\", ", 14).unwrap();
        assert_eq!(call.name, "print");
        assert_eq!(call.argument, 1);

        let call = call_at("x = math.pow(2", 14).unwrap();
        assert_eq!(call.name, "math.pow");
        assert_eq!(call.argument, 0);

        // Inside a list inside a call, the call still counts.
        let call = call_at("f(1, [2, 3", 10).unwrap();
        assert_eq!(call.name, "f");
        assert_eq!(call.argument, 1);

        assert_eq!(call_at("print(1)", 8), None);
        assert_eq!(call_at("if (x", 5), None);
        assert_eq!(call_at("# f(", 4), None);
    }

    #[test]
    fn knows_comments_and_strings_from_code() {
        assert!(is_code_at("x = a", 5));
        assert!(!is_code_at("x = 'ab", 7));
        assert!(!is_code_at("x = 1  # no", 11));
        assert!(is_code_at("x = 'a' + b", 11));
        assert!(!is_code_at("'''doc\nmore", 11));
        assert!(is_code_at("s = 'it\\'s'\nx", 13));
    }

    #[test]
    fn the_hint_names_the_function_under_the_cursor() {
        let source = "print(len(items))";
        assert_eq!(hint_call(source, 2).unwrap().name, "print");
        assert_eq!(hint_call(source, 7).unwrap().name, "len");
        assert_eq!(hint_call(source, 11).unwrap().name, "len");
        assert_eq!(hint_call("total = 1", 2), None);
    }

    #[test]
    fn reads_a_signature_from_the_file() {
        let source = "def area(width,\n         height=1):\n    return width * height\n";
        assert_eq!(
            signature_in_file(source, "area").as_deref(),
            Some("area(width, height=1)")
        );
        assert_eq!(signature_in_file(source, "volume"), None);
    }
}
