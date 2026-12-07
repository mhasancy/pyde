//! Which name each word of the code means.
//!
//! Python decides where a name lives by where it is assigned: a name given a
//! value inside a function belongs to that function, unless the function says
//! `global` or `nonlocal`. This module works that out from the source alone,
//! so the editor can light up every use of the name under the cursor and show
//! a function's own names differently from the file's, as Thonny does.

use std::collections::{HashMap, HashSet};
use std::ops::Range;

use tree_sitter::Node;

/// One word of the code that names something.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NameUse {
    /// UTF-8 byte range in the source.
    pub range: Range<usize>,
    /// Uses with the same number mean the same name in the same place.
    pub binding: u32,
    /// The name belongs to a function (or a lambda or comprehension), not to
    /// the file or a class.
    pub local: bool,
}

/// Every use of a name in the file, in source order.
pub fn uses(root: Node<'_>, source: &str) -> Vec<NameUse> {
    let mut walk = Walk {
        source,
        scopes: vec![ScopeData::new(Kind::Module, None)],
        seen: Vec::new(),
    };
    walk.block(root, 0);
    walk.resolve()
}

/// The binding of the word at `offset`, when the cursor is on or right after
/// a name.
pub fn binding_at(uses: &[NameUse], offset: usize) -> Option<u32> {
    uses.iter()
        .find(|item| item.range.start <= offset && offset <= item.range.end)
        .map(|item| item.binding)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Module,
    Function,
    Class,
    Comprehension,
}

struct ScopeData {
    kind: Kind,
    parent: Option<usize>,
    bound: HashSet<String>,
    globals: HashSet<String>,
    nonlocals: HashSet<String>,
}

impl ScopeData {
    fn new(kind: Kind, parent: Option<usize>) -> Self {
        Self {
            kind,
            parent,
            bound: HashSet::new(),
            globals: HashSet::new(),
            nonlocals: HashSet::new(),
        }
    }
}

struct Walk<'a> {
    source: &'a str,
    scopes: Vec<ScopeData>,
    /// Each word, the scope it was written in, and its name.
    seen: Vec<(Range<usize>, usize, String)>,
}

impl Walk<'_> {
    fn text(&self, node: Node<'_>) -> String {
        self.source[node.byte_range()].to_string()
    }

    fn scope(&mut self, kind: Kind, parent: usize) -> usize {
        self.scopes.push(ScopeData::new(kind, Some(parent)));
        self.scopes.len() - 1
    }

    /// A word that refers to a name.
    fn refer(&mut self, node: Node<'_>, scope: usize) {
        let name = self.text(node);
        self.seen.push((node.byte_range(), scope, name));
    }

    /// A word that gives a name a value.
    fn bind(&mut self, node: Node<'_>, scope: usize) {
        let name = self.text(node);
        self.scopes[scope].bound.insert(name);
        self.refer(node, scope);
    }

    fn block(&mut self, node: Node<'_>, scope: usize) {
        let mut cursor = node.walk();
        let children: Vec<Node<'_>> = node.named_children(&mut cursor).collect();
        for child in children {
            self.node(child, scope);
        }
    }

    fn field<'t>(node: Node<'t>, name: &str) -> Option<Node<'t>> {
        node.child_by_field_name(name)
    }

    fn node(&mut self, node: Node<'_>, scope: usize) {
        match node.kind() {
            "identifier" => self.refer(node, scope),
            "comment" => {}
            "function_definition" => {
                if let Some(name) = Self::field(node, "name") {
                    self.bind(name, scope);
                }
                let inner = self.scope(Kind::Function, scope);
                if let Some(parameters) = Self::field(node, "parameters") {
                    self.parameters(parameters, inner, scope);
                }
                if let Some(returns) = Self::field(node, "return_type") {
                    self.node(returns, scope);
                }
                if let Some(body) = Self::field(node, "body") {
                    self.block(body, inner);
                }
            }
            "lambda" => {
                let inner = self.scope(Kind::Function, scope);
                if let Some(parameters) = Self::field(node, "parameters") {
                    self.parameters(parameters, inner, scope);
                }
                if let Some(body) = Self::field(node, "body") {
                    self.node(body, inner);
                }
            }
            "class_definition" => {
                if let Some(name) = Self::field(node, "name") {
                    self.bind(name, scope);
                }
                if let Some(bases) = Self::field(node, "superclasses") {
                    self.node(bases, scope);
                }
                let inner = self.scope(Kind::Class, scope);
                if let Some(body) = Self::field(node, "body") {
                    self.block(body, inner);
                }
            }
            "list_comprehension"
            | "set_comprehension"
            | "dictionary_comprehension"
            | "generator_expression" => {
                let inner = self.scope(Kind::Comprehension, scope);
                let mut cursor = node.walk();
                let children: Vec<Node<'_>> = node.named_children(&mut cursor).collect();
                for child in children {
                    if child.kind() == "for_in_clause" {
                        if let Some(left) = Self::field(child, "left") {
                            self.targets(left, inner);
                        }
                        if let Some(right) = Self::field(child, "right") {
                            self.node(right, inner);
                        }
                    } else {
                        self.node(child, inner);
                    }
                }
            }
            "assignment" | "augmented_assignment" => {
                if let Some(left) = Self::field(node, "left") {
                    self.targets(left, scope);
                }
                if let Some(kind) = Self::field(node, "type") {
                    self.node(kind, scope);
                }
                if let Some(right) = Self::field(node, "right") {
                    self.node(right, scope);
                }
            }
            "for_statement" => {
                if let Some(left) = Self::field(node, "left") {
                    self.targets(left, scope);
                }
                for name in ["right", "body", "alternative"] {
                    if let Some(part) = Self::field(node, name) {
                        self.node(part, scope);
                    }
                }
            }
            "as_pattern" => {
                let alias = Self::field(node, "alias");
                let mut cursor = node.walk();
                let children: Vec<Node<'_>> = node.named_children(&mut cursor).collect();
                for child in children {
                    if Some(child) == alias {
                        self.targets(child, scope);
                    } else {
                        self.node(child, scope);
                    }
                }
            }
            "named_expression" => {
                // `:=` inside a comprehension gives the name to the function
                // around it.
                let mut target = scope;
                while self.scopes[target].kind == Kind::Comprehension {
                    target = self.scopes[target].parent.unwrap_or(0);
                }
                if let Some(name) = Self::field(node, "name") {
                    let text = self.text(name);
                    self.scopes[target].bound.insert(text);
                    self.refer(name, scope);
                }
                if let Some(value) = Self::field(node, "value") {
                    self.node(value, scope);
                }
            }
            "global_statement" | "nonlocal_statement" => {
                let global = node.kind() == "global_statement";
                let mut cursor = node.walk();
                let children: Vec<Node<'_>> = node.named_children(&mut cursor).collect();
                for child in children.into_iter().filter(|c| c.kind() == "identifier") {
                    let name = self.text(child);
                    let data = &mut self.scopes[scope];
                    if global {
                        data.globals.insert(name);
                    } else {
                        data.nonlocals.insert(name);
                    }
                    self.refer(child, scope);
                }
            }
            "import_statement" => {
                let mut cursor = node.walk();
                let children: Vec<Node<'_>> = node.named_children(&mut cursor).collect();
                for child in children {
                    self.imported(child, scope);
                }
            }
            "import_from_statement" => {
                let module = Self::field(node, "module_name");
                let mut cursor = node.walk();
                let children: Vec<Node<'_>> = node.named_children(&mut cursor).collect();
                for child in children.into_iter().filter(|child| Some(*child) != module) {
                    self.imported(child, scope);
                }
            }
            "attribute" => {
                // `point.x`: only `point` is a name; `x` belongs to it.
                if let Some(object) = Self::field(node, "object") {
                    self.node(object, scope);
                }
            }
            "keyword_argument" => {
                if let Some(value) = Self::field(node, "value") {
                    self.node(value, scope);
                }
            }
            _ => self.block(node, scope),
        }
    }

    /// `import a.b` gives `a`; `import a as b` and `from m import a as b`
    /// give `b`.
    fn imported(&mut self, node: Node<'_>, scope: usize) {
        match node.kind() {
            "dotted_name" => {
                if let Some(first) = node.named_child(0) {
                    self.bind(first, scope);
                }
            }
            "aliased_import" => {
                if let Some(alias) = Self::field(node, "alias") {
                    self.bind(alias, scope);
                }
            }
            _ => {}
        }
    }

    /// The left of `=` or `for`: plain names are given values; anything else
    /// (`a.b`, `a[0]`) only reads names.
    fn targets(&mut self, node: Node<'_>, scope: usize) {
        match node.kind() {
            "identifier" => self.bind(node, scope),
            "pattern_list"
            | "tuple_pattern"
            | "list_pattern"
            | "tuple"
            | "list"
            | "expression_list"
            | "parenthesized_expression"
            | "list_splat_pattern"
            | "list_splat"
            | "as_pattern_target" => {
                let mut cursor = node.walk();
                let children: Vec<Node<'_>> = node.named_children(&mut cursor).collect();
                for child in children {
                    self.targets(child, scope);
                }
            }
            _ => self.node(node, scope),
        }
    }

    /// A function's parameters are its own names. Defaults and annotations
    /// are worked out where the function is written.
    fn parameters(&mut self, node: Node<'_>, inner: usize, outer: usize) {
        let mut cursor = node.walk();
        let children: Vec<Node<'_>> = node.named_children(&mut cursor).collect();
        for child in children {
            match child.kind() {
                "identifier" => self.bind(child, inner),
                "default_parameter" | "typed_default_parameter" => {
                    if let Some(name) = Self::field(child, "name") {
                        self.targets(name, inner);
                    }
                    for part in ["type", "value"] {
                        if let Some(part) = Self::field(child, part) {
                            self.node(part, outer);
                        }
                    }
                }
                "typed_parameter" => {
                    let kind = Self::field(child, "type");
                    let mut inner_cursor = child.walk();
                    let parts: Vec<Node<'_>> = child.named_children(&mut inner_cursor).collect();
                    for part in parts {
                        if Some(part) == kind {
                            self.node(part, outer);
                        } else {
                            self.parameter_name(part, inner);
                        }
                    }
                }
                _ => self.parameter_name(child, inner),
            }
        }
    }

    /// `x`, `*args` or `**kwargs`.
    fn parameter_name(&mut self, node: Node<'_>, inner: usize) {
        match node.kind() {
            "identifier" => self.bind(node, inner),
            "list_splat_pattern" | "dictionary_splat_pattern" => {
                let mut cursor = node.walk();
                let children: Vec<Node<'_>> = node.named_children(&mut cursor).collect();
                for child in children {
                    self.parameter_name(child, inner);
                }
            }
            _ => {}
        }
    }

    /// The scope a name written in `scope` belongs to.
    fn owner(&self, scope: usize, name: &str) -> usize {
        let data = &self.scopes[scope];
        if data.globals.contains(name) {
            return 0;
        }
        if data.bound.contains(name) && !data.nonlocals.contains(name) {
            return scope;
        }
        // A class's names are not seen from the functions inside it.
        let mut next = data.parent;
        while let Some(index) = next {
            let outer = &self.scopes[index];
            if outer.kind == Kind::Module {
                return 0;
            }
            if outer.kind != Kind::Class && outer.bound.contains(name) {
                if outer.globals.contains(name) {
                    return 0;
                }
                if !outer.nonlocals.contains(name) {
                    return index;
                }
            }
            next = outer.parent;
        }
        0
    }

    fn resolve(self) -> Vec<NameUse> {
        let mut numbers: HashMap<(usize, &str), u32> = HashMap::new();
        let mut uses = Vec::with_capacity(self.seen.len());
        for (range, scope, name) in &self.seen {
            let owner = self.owner(*scope, name);
            let next = numbers.len() as u32;
            let binding = *numbers.entry((owner, name.as_str())).or_insert(next);
            uses.push(NameUse {
                range: range.clone(),
                binding,
                local: matches!(
                    self.scopes[owner].kind,
                    Kind::Function | Kind::Comprehension
                ),
            });
        }
        uses.sort_by_key(|item| item.range.start);
        uses
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::syntax::Parsed;

    fn uses_of(source: &str) -> Vec<NameUse> {
        let parsed = Parsed::parse(source).expect("parses");
        uses(parsed.root(), source)
    }

    /// The words that mean the same name as the word at `at`.
    fn same_as(source: &str, at: &str) -> Vec<(String, bool)> {
        let uses = uses_of(source);
        let offset = source.find(at).expect("in the source");
        let binding = binding_at(&uses, offset).expect("a name");
        uses.iter()
            .filter(|item| item.binding == binding)
            .map(|item| (source[item.range.clone()].to_string(), item.local))
            .collect()
    }

    fn count(source: &str, at: &str) -> usize {
        same_as(source, at).len()
    }

    #[test]
    fn a_global_name_is_the_same_everywhere_it_is_only_read() {
        let source = "total = 0\ndef show():\n    print(total)\nshow()\nprint(total)\n";
        let found = same_as(source, "total = 0");
        assert_eq!(found.len(), 3);
        assert!(found.iter().all(|(_, local)| !local));
    }

    #[test]
    fn a_name_assigned_in_a_function_is_its_own() {
        let source = "x = 1\ndef f():\n    x = 2\n    return x\nprint(x)\n";
        let inside = source.find("    x = 2").unwrap() + 4;
        let uses = uses_of(source);
        let local = binding_at(&uses, inside).unwrap();
        let mine: Vec<_> = uses.iter().filter(|item| item.binding == local).collect();
        assert_eq!(mine.len(), 2);
        assert!(mine.iter().all(|item| item.local));
        assert_eq!(
            count(source, "x = 1"),
            2,
            "the file's x: its line and print(x)"
        );
    }

    #[test]
    fn global_and_nonlocal_reach_outwards() {
        let source = "n = 0\ndef up():\n    global n\n    n = n + 1\n";
        assert_eq!(count(source, "n = 0"), 4);
        let source = "def outer():\n    k = 0\n    def inner():\n        nonlocal k\n        k += 1\n    return k\n";
        let found = same_as(source, "k = 0");
        assert_eq!(found.len(), 4);
        assert!(found.iter().all(|(_, local)| *local));
    }

    #[test]
    fn parameters_belong_to_their_function_and_defaults_do_not() {
        let source = "size = 3\ndef area(size=size):\n    return size * size\n";
        assert_eq!(count(source, "size = 3"), 2, "the line and the default");
        let at = source.find("(size").unwrap() + 1;
        let uses = uses_of(source);
        let parameter = binding_at(&uses, at).unwrap();
        assert_eq!(
            uses.iter().filter(|item| item.binding == parameter).count(),
            3
        );
    }

    #[test]
    fn attributes_and_keywords_are_not_names() {
        let source = "point = Point()\npoint.x = 1\nprint(point.x, sep=point)\n";
        let words: Vec<String> = uses_of(source)
            .iter()
            .map(|item| source[item.range.clone()].to_string())
            .collect();
        assert!(!words.contains(&"x".to_string()), "{words:?}");
        assert!(!words.contains(&"sep".to_string()), "{words:?}");
        assert_eq!(count(source, "point ="), 4);
    }

    #[test]
    fn a_comprehension_keeps_its_loop_name_to_itself() {
        let source = "i = 10\nsquares = [i * i for i in range(3)]\nprint(i)\n";
        assert_eq!(count(source, "i = 10"), 2);
        let at = source.find("i * i").unwrap();
        let found = same_as(source, &source[at..at + 5]);
        assert_eq!(found.len(), 3);
        assert!(found.iter().all(|(_, local)| *local));
    }

    #[test]
    fn imports_give_names() {
        let source = "import os.path\nfrom math import sqrt as root\nprint(os, root(4))\n";
        assert_eq!(count(source, "os.path"), 2);
        assert_eq!(count(source, "root"), 2);
    }

    #[test]
    fn class_names_are_not_seen_from_its_methods() {
        let source =
            "size = 1\nclass Box:\n    size = 2\n    def get(self):\n        return size\n";
        assert_eq!(
            count(source, "size = 1"),
            2,
            "the method reads the file's size"
        );
    }

    #[test]
    fn the_cursor_right_after_a_name_still_finds_it() {
        let source = "count = 1\n";
        let uses = uses_of(source);
        assert!(binding_at(&uses, 5).is_some());
        assert!(binding_at(&uses, 8).is_none());
    }
}
