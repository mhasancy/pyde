//! Reading Python without running it.
//!
//! Everything here works on the source text alone: no interpreter is started,
//! so the live check is instant and works with no Python at all. The tree is
//! produced by `tree-sitter`, the same parser that many editors use.

use std::collections::{HashMap, HashSet};

use tree_sitter::{Node, Parser, Tree};

/// The kind of a piece of text, for colouring.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SyntaxKind {
    Keyword,
    Comment,
    String,
    Escape,
    Number,
    Constant,
    FunctionName,
    FunctionCall,
    ClassName,
    MethodCall,
    Attribute,
    Decorator,
    Type,
    Variable,
    ModuleName,
    Parameter,
    Operator,
    Punctuation,
    Builtin,
    Error,
}

/// One coloured piece of text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span {
    pub start: usize,
    pub end: usize,
    pub kind: SyntaxKind,
}

/// How serious a problem is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Severity {
    Warning,
    Error,
}

/// Something the learner should know about their code.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnostic {
    /// One-based line.
    pub line: u32,
    /// One-based column.
    pub column: u32,
    /// One-based last line.
    pub end_line: u32,
    /// One-based last column.
    pub end_column: u32,
    pub severity: Severity,
    /// A short, plain description.
    pub message: String,
    /// The name of the problem, for the learner's own rules.
    pub kind: DiagnosticKind,
}

/// What kind of problem it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiagnosticKind {
    /// Python cannot read the code at all.
    Syntax,
    /// A name that is never created.
    Undefined,
    /// A name that is created only later.
    UsedBeforeAssignment,
}

/// One `def` or `class` in the file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OutlineItem {
    pub name: String,
    /// One-based line.
    pub line: u32,
    /// How deeply it is nested.
    pub depth: u32,
    pub is_class: bool,
}

/// One line of the program tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeNode {
    /// The short label, such as `def` or `if`.
    pub label: String,
    /// The code of the line, trimmed.
    pub code: String,
    /// One-based line.
    pub line: u32,
    /// How deeply it is nested.
    pub depth: u32,
    /// The lines it contains.
    pub children: Vec<TreeNode>,
}

/// A `TODO` found in the code.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TodoItem {
    /// One-based line.
    pub line: u32,
    pub text: String,
}

/// The Python keywords.
pub const KEYWORDS: [&str; 35] = [
    "False", "None", "True", "and", "as", "assert", "async", "await", "break", "class", "continue",
    "def", "del", "elif", "else", "except", "finally", "for", "from", "global", "if", "import",
    "in", "is", "lambda", "nonlocal", "not", "or", "pass", "raise", "return", "try", "while",
    "with", "yield",
];

/// The Python builtins a learner is most likely to use.
pub const BUILTINS: [&str; 38] = [
    "abs",
    "all",
    "any",
    "bin",
    "bool",
    "bytes",
    "callable",
    "chr",
    "dict",
    "dir",
    "divmod",
    "enumerate",
    "filter",
    "float",
    "format",
    "frozenset",
    "getattr",
    "hasattr",
    "hash",
    "help",
    "hex",
    "id",
    "input",
    "int",
    "isinstance",
    "issubclass",
    "iter",
    "len",
    "list",
    "map",
    "max",
    "min",
    "next",
    "object",
    "oct",
    "open",
    "ord",
    "print",
];

/// The keywords that open a block.
pub const BLOCK_KEYWORDS: [&str; 14] = [
    "def", "class", "if", "elif", "else", "for", "while", "try", "except", "finally", "with",
    "match", "case", "async",
];

/// A parsed Python file.
pub struct Parsed {
    tree: Tree,
    source: String,
}

impl Parsed {
    /// Parse the source. `None` when the parser itself is unavailable.
    pub fn parse(source: &str) -> Option<Self> {
        let mut parser = Parser::new();
        parser
            .set_language(&tree_sitter_python::LANGUAGE.into())
            .ok()?;
        let tree = parser.parse(source, None)?;
        Some(Self {
            tree,
            source: source.to_string(),
        })
    }

    /// The root node of the tree.
    pub fn root(&self) -> Node<'_> {
        self.tree.root_node()
    }

    /// The coloured pieces of the file.
    pub fn spans(&self) -> Vec<Span> {
        let mut spans = Vec::new();
        collect_spans(self.root(), &self.source, &mut spans);
        spans.sort_by_key(|span| (span.start, span.end));
        spans
    }

    /// The problems the parser found.
    pub fn syntax_diagnostics(&self) -> Vec<Diagnostic> {
        let mut out = Vec::new();
        collect_errors(self.root(), &mut out);
        out.sort_by_key(|problem| (problem.line, problem.column));
        out
    }

    /// The `def` and `class` items of the file.
    pub fn outline(&self) -> Vec<OutlineItem> {
        let mut out = Vec::new();
        collect_outline(self.root(), &self.source, 0, &mut out);
        out
    }

    /// The statements of the file, as a tree.
    pub fn program_tree(&self) -> Vec<TreeNode> {
        let root = self.root();
        let mut out = Vec::new();
        let mut cursor = root.walk();
        for child in root.named_children(&mut cursor) {
            if let Some(node) = statement_node(child, &self.source) {
                out.push(node);
            }
        }
        out
    }

    /// The names that are used but never created.
    pub fn name_diagnostics(&self) -> Vec<Diagnostic> {
        let mut scope = Scope::new();
        scope.run(self.root(), &self.source);
        scope.diagnostics
    }
}

/// Build the parser for Python once.
fn parser() -> Option<Parser> {
    let mut parser = Parser::new();
    parser
        .set_language(&tree_sitter_python::LANGUAGE.into())
        .ok()?;
    Some(parser)
}

/// Parse and return the tree, for callers that need the raw tree.
pub fn parse_tree(source: &str) -> Option<Tree> {
    parser()?.parse(source, None)
}

// --------------------------------------------------------------------------- //
// Colouring
// --------------------------------------------------------------------------- //

fn collect_spans(node: Node<'_>, source: &str, spans: &mut Vec<Span>) {
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        if !child.is_named() {
            let kind = child.kind();
            if KEYWORDS.contains(&kind) {
                spans.push(Span {
                    start: child.start_byte(),
                    end: child.end_byte(),
                    kind: SyntaxKind::Keyword,
                });
            } else if is_operator(kind) {
                spans.push(Span {
                    start: child.start_byte(),
                    end: child.end_byte(),
                    kind: SyntaxKind::Operator,
                });
            } else if is_punctuation(kind) {
                spans.push(Span {
                    start: child.start_byte(),
                    end: child.end_byte(),
                    kind: SyntaxKind::Punctuation,
                });
            }
        }
    }
    if let Some(kind) = classify(node, source) {
        spans.push(Span {
            start: node.start_byte(),
            end: node.end_byte(),
            kind,
        });
    }
    // A definition or a call is coloured on its name, not on the whole line.
    match node.kind() {
        "function_definition" => {
            if let Some(span) = name_span(node, source, SyntaxKind::FunctionName) {
                spans.push(span);
            }
        }
        "class_definition" => {
            if let Some(span) = name_span(node, source, SyntaxKind::ClassName) {
                spans.push(span);
            }
        }
        "call" => {
            if let Some(function) = node.child_by_field_name("function") {
                let kind = match function.kind() {
                    "attribute" => SyntaxKind::MethodCall,
                    _ => SyntaxKind::FunctionCall,
                };
                let target = match function.kind() {
                    "attribute" => function.child_by_field_name("attribute"),
                    _ => Some(function),
                };
                if let Some(target) = target {
                    spans.push(Span {
                        start: target.start_byte(),
                        end: target.end_byte(),
                        kind,
                    });
                }
            }
        }
        "attribute" => {
            if let Some(attribute) = node.child_by_field_name("attribute") {
                spans.push(Span {
                    start: attribute.start_byte(),
                    end: attribute.end_byte(),
                    kind: SyntaxKind::Attribute,
                });
            }
        }
        "parameters" | "default_parameter" | "typed_parameter" => {
            if let Some(name) = node.child_by_field_name("name") {
                spans.push(Span {
                    start: name.start_byte(),
                    end: name.end_byte(),
                    kind: SyntaxKind::Parameter,
                });
            }
        }
        _ => {}
    }
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        collect_spans(child, source, spans);
    }
}

fn classify(node: Node<'_>, source: &str) -> Option<SyntaxKind> {
    let kind = node.kind();
    Some(match kind {
        "comment" => SyntaxKind::Comment,
        "string" | "concatenated_string" => SyntaxKind::String,
        "string_content" => SyntaxKind::String,
        "escape_sequence" => SyntaxKind::Escape,
        "interpolation" => SyntaxKind::String,
        "integer" | "float" => SyntaxKind::Number,
        "true" | "false" | "none" => SyntaxKind::Constant,
        "decorator" => SyntaxKind::Decorator,
        "type" => SyntaxKind::Type,
        "identifier" => {
            let text = node.utf8_text(source.as_bytes()).unwrap_or("");
            if BUILTINS.contains(&text) {
                SyntaxKind::Builtin
            } else {
                SyntaxKind::Variable
            }
        }
        _ => return None,
    })
}

/// The name of a definition or a call, coloured on its own.
fn name_span(node: Node<'_>, _source: &str, kind: SyntaxKind) -> Option<Span> {
    let name = node.child_by_field_name("name")?;
    Some(Span {
        start: name.start_byte(),
        end: name.end_byte(),
        kind,
    })
}

fn is_operator(kind: &str) -> bool {
    matches!(
        kind,
        "+" | "-"
            | "*"
            | "/"
            | "//"
            | "%"
            | "**"
            | "="
            | "+="
            | "-="
            | "*="
            | "/="
            | "//="
            | "%="
            | "**="
            | "=="
            | "!="
            | "<"
            | ">"
            | "<="
            | ">="
            | "and"
            | "or"
            | "not"
            | "in"
            | "is"
            | "|"
            | "&"
            | "^"
            | "<<"
            | ">>"
            | "~"
            | "@"
            | "->"
            | ":="
    )
}

fn is_punctuation(kind: &str) -> bool {
    matches!(
        kind,
        "(" | ")" | "[" | "]" | "{" | "}" | "," | ":" | "." | ";" | "="
    )
}

// --------------------------------------------------------------------------- //
// Errors
// --------------------------------------------------------------------------- //

fn collect_errors(node: Node<'_>, out: &mut Vec<Diagnostic>) {
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        if child.is_error() || child.is_missing() {
            let start = child.start_position();
            let end = child.end_position();
            let message = if child.is_missing() {
                format!("Python expects {} here.", missing_word(child.kind()))
            } else {
                "Python cannot read this part of the code.".to_string()
            };
            out.push(Diagnostic {
                line: start.row as u32 + 1,
                column: start.column as u32 + 1,
                end_line: end.row as u32 + 1,
                end_column: end.column as u32 + 1,
                severity: Severity::Error,
                message,
                kind: DiagnosticKind::Syntax,
            });
            // A missing node has no children worth walking.
            if !child.is_missing() {
                collect_errors(child, out);
            }
            continue;
        }
        collect_errors(child, out);
    }
}

fn missing_word(kind: &str) -> &'static str {
    match kind {
        ")" => "a closing bracket",
        "]" => "a closing bracket",
        "}" => "a closing bracket",
        ":" => "a colon",
        "," => "a comma",
        "newline" => "a new line",
        _ => "something",
    }
}

// --------------------------------------------------------------------------- //
// Outline and program tree
// --------------------------------------------------------------------------- //

fn collect_outline(node: Node<'_>, source: &str, depth: u32, out: &mut Vec<OutlineItem>) {
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        let kind = child.kind();
        if kind == "function_definition" || kind == "class_definition" {
            let name = child
                .child_by_field_name("name")
                .and_then(|node| node.utf8_text(source.as_bytes()).ok())
                .unwrap_or("")
                .to_string();
            let line = child.start_position().row as u32 + 1;
            out.push(OutlineItem {
                name,
                line,
                depth,
                is_class: kind == "class_definition",
            });
            collect_outline(child, source, depth + 1, out);
            continue;
        }
        collect_outline(child, source, depth, out);
    }
}

/// The short label of a statement.
fn statement_label(node: Node<'_>) -> String {
    let kind = node.kind();
    match kind {
        "function_definition" => "def".into(),
        "class_definition" => "class".into(),
        "if_statement" => "if".into(),
        "elif_clause" => "elif".into(),
        "else_clause" => "else".into(),
        "for_statement" => "for".into(),
        "while_statement" => "while".into(),
        "try_statement" => "try".into(),
        "except_clause" => "except".into(),
        "finally_clause" => "finally".into(),
        "with_statement" => "with".into(),
        "match_statement" => "match".into(),
        "case_clause" => "case".into(),
        "expression_statement" => "code".into(),
        "return_statement" => "return".into(),
        "import_statement" | "import_from_statement" => "import".into(),
        "pass_statement" => "pass".into(),
        "break_statement" => "break".into(),
        "continue_statement" => "continue".into(),
        "raise_statement" => "raise".into(),
        "delete_statement" => "delete".into(),
        "global_statement" => "global".into(),
        "nonlocal_statement" => "nonlocal".into(),
        "assert_statement" => "assert".into(),
        "decorated_definition" => "decorated".into(),
        _ => kind.replace('_', " "),
    }
}

/// The code of a statement, on one line and trimmed.
fn statement_code(node: Node<'_>, source: &str) -> String {
    let start = node.start_position();
    let lines: Vec<&str> = source.lines().collect();
    let Some(first) = lines.get(start.row) else {
        return String::new();
    };
    let mut text = first[start.column..].to_string();
    if text.len() > 50 {
        text.truncate(50);
        text.push('\u{2026}');
    }
    text.trim().to_string()
}

/// Turn a statement into a tree node.
fn statement_node(node: Node<'_>, source: &str) -> Option<TreeNode> {
    let label = statement_label(node);
    let line = node.start_position().row as u32 + 1;
    let code = statement_code(node, source);
    let mut children = Vec::new();
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        if child.is_named() && is_block(child.kind()) {
            let mut cursor = child.walk();
            for inner in child.named_children(&mut cursor) {
                if let Some(node) = statement_node(inner, source) {
                    children.push(node);
                }
            }
        }
    }
    Some(TreeNode {
        label,
        code,
        line,
        depth: 0,
        children,
    })
}

fn is_block(kind: &str) -> bool {
    matches!(
        kind,
        "block" | "case_clause" | "elif_clause" | "else_clause" | "finally_clause"
    )
}

// --------------------------------------------------------------------------- //
// Names and scopes
// --------------------------------------------------------------------------- //

#[derive(Clone, Debug)]
struct ScopeInfo {
    /// Names bound in this scope, with the place they were bound.
    bound: HashMap<String, usize>,
    /// Names this scope declares global or nonlocal.
    outer: HashSet<String>,
    /// Names this scope promises to create.
    children: Vec<(String, usize)>,
    /// The scope that contains this one.
    parent: Option<usize>,
    /// What kind of scope this is.
    kind: ScopeKind,
}

#[derive(Clone, Debug)]
struct Load {
    name: String,
    offset: usize,
    line: u32,
    column: u32,
    end_column: u32,
    scope: usize,
}

struct Scope {
    scopes: Vec<ScopeInfo>,
    /// The scope that is being walked. Scopes are never removed, so the
    /// index a use was recorded with stays valid.
    current: usize,
    loads: Vec<Load>,
    diagnostics: Vec<Diagnostic>,
}

/// The kinds of scope Python has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ScopeKind {
    Module,
    Function,
    Comprehension,
}

/// Is this node a statement?
fn is_statement_kind(kind: &str) -> bool {
    matches!(
        kind,
        "function_definition"
            | "class_definition"
            | "assignment"
            | "augmented_assignment"
            | "for_statement"
            | "while_statement"
            | "if_statement"
            | "with_statement"
            | "try_statement"
            | "except_clause"
            | "finally_clause"
            | "import_statement"
            | "import_from_statement"
            | "future_import_statement"
            | "global_statement"
            | "nonlocal_statement"
            | "return_statement"
            | "pass_statement"
            | "break_statement"
            | "continue_statement"
            | "raise_statement"
            | "delete_statement"
            | "assert_statement"
            | "expression_statement"
            | "match_statement"
            | "case_clause"
            | "block"
            | "elif_clause"
            | "else_clause"
            | "decorated_definition"
    )
}

impl Scope {
    fn new() -> Self {
        Self {
            scopes: vec![ScopeInfo {
                bound: HashMap::new(),
                outer: HashSet::new(),
                children: Vec::new(),
                parent: None,
                kind: ScopeKind::Module,
            }],
            current: 0,
            loads: Vec::new(),
            diagnostics: Vec::new(),
        }
    }

    /// Enter a new scope.
    fn push_scope(&mut self, kind: ScopeKind) {
        let parent = self.current;
        self.scopes.push(ScopeInfo {
            bound: HashMap::new(),
            outer: HashSet::new(),
            children: Vec::new(),
            parent: Some(parent),
            kind,
        });
        self.current = self.scopes.len() - 1;
    }

    /// Leave the current scope.
    fn pop_scope(&mut self) {
        if let Some(parent) = self.scopes[self.current].parent {
            self.current = parent;
        }
    }

    /// Bind a name in the current scope.
    fn bind(&mut self, name: &str, offset: usize) {
        if name.is_empty() {
            return;
        }
        let scope = self.current;
        let entry = self.scopes[scope]
            .bound
            .entry(name.to_string())
            .or_insert(offset);
        if offset < *entry {
            *entry = offset;
        }
    }

    /// Record a use of a name.
    fn load(&mut self, name: &str, node: Node<'_>) {
        let scope = self.current;
        let position = node.start_position();
        let end = node.end_position();
        self.loads.push(Load {
            name: name.to_string(),
            offset: node.start_byte(),
            line: position.row as u32 + 1,
            column: position.column as u32 + 1,
            end_column: (end.column as u32 + 1).max(position.column as u32 + 1),
            scope,
        });
    }

    /// Walk the tree, collecting bindings and uses.
    fn run(&mut self, root: Node<'_>, source: &str) {
        // The module's own children are its statements.
        let mut cursor = root.walk();
        let children: Vec<Node<'_>> = root.named_children(&mut cursor).collect();
        for child in children {
            self.statement(child, source);
        }
        self.check();
    }

    /// Walk one statement.
    fn statement(&mut self, node: Node<'_>, source: &str) {
        match node.kind() {
            "function_definition" => {
                let name = field_text(node, "name", source);
                let start = node.start_byte();
                self.bind(&name, start);
                let scope = self.current;
                self.scopes[scope].children.push((name, start));
                self.push_scope(ScopeKind::Function);
                if let Some(parameters) = node.child_by_field_name("parameters") {
                    self.parameters(parameters, source);
                }
                if let Some(body) = node.child_by_field_name("body") {
                    self.block(body, source);
                }
                self.pop_scope();
            }
            "class_definition" => {
                let name = field_text(node, "name", source);
                let start = node.start_byte();
                self.bind(&name, start);
                let scope = self.current;
                self.scopes[scope].children.push((name, start));
                self.push_scope(ScopeKind::Function);
                if let Some(body) = node.child_by_field_name("body") {
                    self.block(body, source);
                }
                self.pop_scope();
            }
            "lambda" => {
                self.push_scope(ScopeKind::Function);
                if let Some(parameters) = node.child_by_field_name("parameters") {
                    self.parameters(parameters, source);
                }
                if let Some(body) = node.child_by_field_name("body") {
                    self.expression(body, source);
                }
                self.pop_scope();
            }
            "assignment" => {
                if let Some(left) = node.child_by_field_name("left") {
                    let mut names = Vec::new();
                    collect_pattern_names(left, source, &mut names);
                    for name in names {
                        self.bind(&name, left.start_byte());
                    }
                }
                if let Some(right) = node.child_by_field_name("right") {
                    self.expression(right, source);
                }
                if let Some(kind) = node.child_by_field_name("type") {
                    self.expression(kind, source);
                }
            }
            "augmented_assignment" => {
                if let Some(left) = node.child_by_field_name("left") {
                    let mut names = Vec::new();
                    collect_pattern_names(left, source, &mut names);
                    for name in names {
                        self.bind(&name, left.start_byte());
                    }
                    self.expression(left, source);
                }
                if let Some(right) = node.child_by_field_name("right") {
                    self.expression(right, source);
                }
            }
            "for_statement" => {
                if let Some(left) = node.child_by_field_name("left") {
                    let mut names = Vec::new();
                    collect_pattern_names(left, source, &mut names);
                    for name in names {
                        self.bind(&name, left.start_byte());
                    }
                }
                if let Some(right) = node.child_by_field_name("right") {
                    self.expression(right, source);
                }
                if let Some(body) = node.child_by_field_name("body") {
                    self.block(body, source);
                }
            }
            "with_statement" => {
                let mut cursor = node.walk();
                for child in node.children(&mut cursor) {
                    if child.kind() == "with_clause" || child.kind() == "with_item" {
                        self.with_item(child, source);
                    }
                }
                if let Some(body) = node.child_by_field_name("body") {
                    self.block(body, source);
                }
            }
            "except_clause" => {
                if let Some(value) = node.child_by_field_name("value") {
                    self.as_pattern(value, source);
                }
                self.generic(node, source);
            }
            "import_statement" | "import_from_statement" | "future_import_statement" => {
                self.imports(node, source);
            }
            "global_statement" | "nonlocal_statement" => {
                let scope = self.current;
                let mut cursor = node.walk();
                for child in node.children(&mut cursor) {
                    if child.kind() == "identifier" {
                        let name = child.utf8_text(source.as_bytes()).unwrap_or("").to_string();
                        self.scopes[scope].outer.insert(name);
                    }
                }
            }
            "expression_statement" => {
                let mut cursor = node.walk();
                for child in node.named_children(&mut cursor) {
                    match child.kind() {
                        "assignment" | "augmented_assignment" | "named_expression" => {
                            self.statement(child, source);
                        }
                        _ => self.expression(child, source),
                    }
                }
            }
            _ => self.generic(node, source),
        }
    }

    /// Walk the children of a node, telling statements and expressions apart.
    fn generic(&mut self, node: Node<'_>, source: &str) {
        let mut cursor = node.walk();
        for child in node.named_children(&mut cursor) {
            if is_statement_kind(child.kind()) {
                self.statement(child, source);
            } else {
                self.expression(child, source);
            }
        }
    }

    /// Walk the statements of a block.
    fn block(&mut self, node: Node<'_>, source: &str) {
        let mut cursor = node.walk();
        for child in node.named_children(&mut cursor) {
            self.statement(child, source);
        }
    }

    /// Walk one `with` item, for example `open("a") as handle`.
    fn with_item(&mut self, node: Node<'_>, source: &str) {
        match node.kind() {
            "with_clause" => {
                let mut cursor = node.walk();
                for child in node.named_children(&mut cursor) {
                    self.with_item(child, source);
                }
            }
            "with_item" => {
                if let Some(value) = node.child_by_field_name("value") {
                    self.as_pattern(value, source);
                }
            }
            _ => {}
        }
    }

    /// Walk an `as` pattern, binding the new name and using the old one.
    fn as_pattern(&mut self, node: Node<'_>, source: &str) {
        if node.kind() == "as_pattern" {
            if let Some(alias) = node.child_by_field_name("alias") {
                let mut names = Vec::new();
                collect_pattern_names(alias, source, &mut names);
                for name in names {
                    self.bind(&name, alias.start_byte());
                }
            }
            if let Some(value) = node.child_by_field_name("value") {
                self.expression(value, source);
            }
            return;
        }
        self.expression(node, source);
    }

    /// Walk the names an import brings in.
    fn imports(&mut self, node: Node<'_>, source: &str) {
        let mut cursor = node.walk();
        for child in node.named_children(&mut cursor) {
            match child.kind() {
                "dotted_name" => {
                    let name = child.utf8_text(source.as_bytes()).unwrap_or("");
                    if let Some(first) = name.split('.').next() {
                        self.bind(first, child.start_byte());
                    }
                }
                "aliased_import" => {
                    let alias = child
                        .child_by_field_name("alias")
                        .and_then(|node| node.utf8_text(source.as_bytes()).ok())
                        .map(str::to_string);
                    let name = child
                        .child_by_field_name("name")
                        .and_then(|node| node.utf8_text(source.as_bytes()).ok())
                        .map(str::to_string);
                    let bound = match (alias, name) {
                        (Some(alias), _) => alias,
                        (None, Some(name)) => name.split('.').next().unwrap_or("").to_string(),
                        (None, None) => String::new(),
                    };
                    self.bind(&bound, child.start_byte());
                }
                "import_prefix" => {
                    // `from . import name`
                    let mut cursor = child.walk();
                    for inner in child.named_children(&mut cursor) {
                        if inner.kind() == "dotted_name" {
                            let name = inner.utf8_text(source.as_bytes()).unwrap_or("");
                            if let Some(first) = name.split('.').next() {
                                self.bind(first, inner.start_byte());
                            }
                        }
                    }
                }
                _ => {}
            }
        }
    }

    fn parameters(&mut self, node: Node<'_>, source: &str) {
        let mut cursor = node.walk();
        for child in node.named_children(&mut cursor) {
            match child.kind() {
                "identifier" => {
                    let name = child.utf8_text(source.as_bytes()).unwrap_or("").to_string();
                    self.bind(&name, child.start_byte());
                }
                "default_parameter" | "typed_parameter" | "typed_default_parameter" => {
                    if let Some(name) = child.child_by_field_name("name") {
                        let text = name.utf8_text(source.as_bytes()).unwrap_or("").to_string();
                        self.bind(&text, name.start_byte());
                    }
                    if let Some(value) = child.child_by_field_name("value") {
                        self.expression(value, source);
                    }
                    if let Some(kind) = child.child_by_field_name("type") {
                        self.expression(kind, source);
                    }
                }
                "list_splat_pattern" | "dictionary_splat_pattern" => {
                    let mut names = Vec::new();
                    collect_pattern_names(child, source, &mut names);
                    for name in names {
                        self.bind(&name, child.start_byte());
                    }
                }
                _ => {}
            }
        }
    }

    /// Walk an expression, recording the names it uses.
    fn expression(&mut self, node: Node<'_>, source: &str) {
        match node.kind() {
            "identifier" => {
                let name = node.utf8_text(source.as_bytes()).unwrap_or("").to_string();
                self.load(&name, node);
            }
            "named_expression" => {
                if let Some(name) = node.child_by_field_name("name") {
                    let text = name.utf8_text(source.as_bytes()).unwrap_or("").to_string();
                    self.bind(&text, name.start_byte());
                }
                if let Some(value) = node.child_by_field_name("value") {
                    self.expression(value, source);
                }
            }
            "as_pattern" => self.as_pattern(node, source),
            "attribute" => {
                // `thing.pi` uses the name `thing`; `pi` is only the name of a
                // part, not a name on its own.
                if let Some(object) = node.child_by_field_name("object") {
                    self.expression(object, source);
                }
            }
            "keyword_argument" => {
                if let Some(value) = node.child_by_field_name("value") {
                    self.expression(value, source);
                }
            }
            "assignment" | "augmented_assignment" => self.statement(node, source),
            "lambda" | "function_definition" | "class_definition" => self.statement(node, source),
            "list_comprehension"
            | "set_comprehension"
            | "generator_expression"
            | "dictionary_comprehension" => {
                self.push_scope(ScopeKind::Comprehension);
                // The loop targets are bound before the body is used, so they
                // are handled first.
                let mut clauses = Vec::new();
                let mut cursor = node.walk();
                for child in node.named_children(&mut cursor) {
                    if child.kind() == "for_in_clause" {
                        clauses.push(child);
                    }
                }
                for clause in clauses {
                    if let Some(left) = clause.child_by_field_name("left") {
                        let mut names = Vec::new();
                        collect_pattern_names(left, source, &mut names);
                        for name in names {
                            self.bind(&name, left.start_byte());
                        }
                    }
                    if let Some(right) = clause.child_by_field_name("right") {
                        self.expression(right, source);
                    }
                }
                let mut cursor = node.walk();
                for child in node.named_children(&mut cursor) {
                    match child.kind() {
                        "for_in_clause" => {}
                        "if_clause" => {
                            let mut cursor = child.walk();
                            for inner in child.named_children(&mut cursor) {
                                self.expression(inner, source);
                            }
                        }
                        _ => self.expression(child, source),
                    }
                }
                self.pop_scope();
            }
            _ => {
                let mut cursor = node.walk();
                for child in node.named_children(&mut cursor) {
                    if is_statement_kind(child.kind()) {
                        self.statement(child, source);
                    } else {
                        self.expression(child, source);
                    }
                }
            }
        }
    }

    /// Compare every use against the names that exist.
    fn check(&mut self) {
        let loads = std::mem::take(&mut self.loads);
        let scopes = std::mem::take(&mut self.scopes);
        for load in &loads {
            if BUILTINS.contains(&load.name.as_str()) {
                continue;
            }
            let mut scope = Some(load.scope);
            let mut found_anywhere = false;
            let mut found_before = false;
            while let Some(index) = scope {
                let info = &scopes[index];
                if info.outer.contains(&load.name) {
                    found_anywhere = true;
                    found_before = true;
                    break;
                }
                if let Some(offset) = info.bound.get(&load.name) {
                    found_anywhere = true;
                    if *offset <= load.offset {
                        found_before = true;
                        break;
                    }
                }
                scope = info.parent;
            }
            if found_before {
                continue;
            }
            if found_anywhere {
                // The name is created, but only later in the same function.
                let info = &scopes[load.scope];
                if info.kind == ScopeKind::Function {
                    self.diagnostics.push(Diagnostic {
                        line: load.line,
                        column: load.column,
                        end_line: load.line,
                        end_column: load.end_column,
                        severity: Severity::Warning,
                        message: format!(
                            "`{}` is used before it gets a value in this function.",
                            load.name
                        ),
                        kind: DiagnosticKind::UsedBeforeAssignment,
                    });
                }
                continue;
            }
            self.diagnostics.push(Diagnostic {
                line: load.line,
                column: load.column,
                end_line: load.line,
                end_column: load.end_column,
                severity: Severity::Warning,
                message: format!("`{}` is not created anywhere in this file yet.", load.name),
                kind: DiagnosticKind::Undefined,
            });
        }
        self.scopes = scopes;
    }
}

/// The names a pattern creates.
fn collect_pattern_names(node: Node<'_>, source: &str, out: &mut Vec<String>) {
    match node.kind() {
        "identifier" => {
            if let Ok(text) = node.utf8_text(source.as_bytes()) {
                out.push(text.to_string());
            }
        }
        "as_pattern_target" => {
            let mut cursor = node.walk();
            for child in node.named_children(&mut cursor) {
                collect_pattern_names(child, source, out);
            }
        }
        "pattern_list" | "tuple_pattern" | "list_pattern" => {
            let mut cursor = node.walk();
            for child in node.named_children(&mut cursor) {
                collect_pattern_names(child, source, out);
            }
        }
        _ => {}
    }
}

/// The text of a named field.
fn field_text(node: Node<'_>, field: &str, source: &str) -> String {
    node.child_by_field_name(field)
        .and_then(|child| child.utf8_text(source.as_bytes()).ok())
        .unwrap_or("")
        .to_string()
}

/// Find the `TODO` and `FIXME` notes in the source.
pub fn todos(source: &str) -> Vec<TodoItem> {
    let mut out = Vec::new();
    for (index, line) in source.lines().enumerate() {
        let upper = line.to_uppercase();
        if let Some(position) = upper.find("TODO").or_else(|| upper.find("FIXME")) {
            let text = line[position..].trim().trim_start_matches('#').trim();
            if !text.is_empty() {
                out.push(TodoItem {
                    line: index as u32 + 1,
                    text: text.to_string(),
                });
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_a_simple_program() {
        let parsed = Parsed::parse("x = 1\nprint(x)\n").expect("parses");
        assert!(parsed.syntax_diagnostics().is_empty());
    }

    #[test]
    fn finds_a_syntax_error() {
        let parsed = Parsed::parse("if x = 1:\n    pass\n").expect("parses");
        let problems = parsed.syntax_diagnostics();
        assert!(!problems.is_empty(), "{problems:?}");
        assert_eq!(problems[0].severity, Severity::Error);
    }

    #[test]
    fn finds_an_unclosed_bracket() {
        let parsed = Parsed::parse("print('hi'\n").expect("parses");
        assert!(!parsed.syntax_diagnostics().is_empty());
    }

    #[test]
    fn knows_a_name_that_is_never_created() {
        let parsed = Parsed::parse("print(nme)\n").expect("parses");
        let problems = parsed.name_diagnostics();
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert_eq!(problems[0].kind, DiagnosticKind::Undefined);
        assert!(problems[0].message.contains("nme"), "{problems:?}");
    }

    #[test]
    fn knows_a_name_that_is_created() {
        let parsed = Parsed::parse("nme = 1\nprint(nme)\n").expect("parses");
        assert!(parsed.name_diagnostics().is_empty());
    }

    #[test]
    fn knows_a_name_created_later_in_the_same_function() {
        let parsed = Parsed::parse("def f():\n    print(nme)\n    nme = 1\n").expect("parses");
        let problems = parsed.name_diagnostics();
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert_eq!(problems[0].kind, DiagnosticKind::UsedBeforeAssignment);
    }

    #[test]
    fn knows_a_name_created_later_at_the_top_level() {
        // At the top level this is legal, so it must not be reported.
        let parsed = Parsed::parse("print(nme)\nnme = 1\n").expect("parses");
        assert!(
            parsed.name_diagnostics().is_empty(),
            "{:?}",
            parsed.name_diagnostics()
        );
    }

    #[test]
    fn knows_a_name_from_an_enclosing_function() {
        let parsed =
            Parsed::parse("def outer():\n    value = 1\n    def inner():\n        return value\n")
                .expect("parses");
        assert!(
            parsed.name_diagnostics().is_empty(),
            "{:?}",
            parsed.name_diagnostics()
        );
    }

    #[test]
    fn knows_the_builtins() {
        let parsed = Parsed::parse("print(len('abc'))\n").expect("parses");
        assert!(parsed.name_diagnostics().is_empty());
    }

    #[test]
    fn knows_an_imported_name() {
        let parsed = Parsed::parse("import math\nprint(math.pi)\n").expect("parses");
        assert!(parsed.name_diagnostics().is_empty());
    }

    #[test]
    fn knows_a_name_from_an_import_alias() {
        let parsed = Parsed::parse("import numpy as np\nprint(np.array)\n").expect("parses");
        assert!(parsed.name_diagnostics().is_empty());
    }

    #[test]
    fn knows_a_name_from_a_for_loop() {
        let parsed = Parsed::parse("for item in [1, 2]:\n    print(item)\n").expect("parses");
        assert!(parsed.name_diagnostics().is_empty());
    }

    #[test]
    fn knows_a_name_from_a_with_statement() {
        let parsed =
            Parsed::parse("with open('a') as handle:\n    print(handle)\n").expect("parses");
        assert!(parsed.name_diagnostics().is_empty());
    }

    #[test]
    fn knows_a_name_from_an_except_clause() {
        let parsed =
            Parsed::parse("try:\n    pass\nexcept ValueError as problem:\n    print(problem)\n")
                .expect("parses");
        assert!(parsed.name_diagnostics().is_empty());
    }

    #[test]
    fn knows_a_name_from_a_comprehension() {
        let parsed = Parsed::parse("print([item for item in [1, 2]])\n").expect("parses");
        assert!(parsed.name_diagnostics().is_empty());
    }

    #[test]
    fn knows_a_name_from_a_walrus() {
        let parsed = Parsed::parse("if (total := 3) > 2:\n    print(total)\n").expect("parses");
        assert!(parsed.name_diagnostics().is_empty());
    }

    #[test]
    fn knows_a_parameter() {
        let parsed = Parsed::parse("def greet(name):\n    print(name)\n").expect("parses");
        assert!(parsed.name_diagnostics().is_empty());
    }

    #[test]
    fn lists_the_outline() {
        let parsed =
            Parsed::parse("def one():\n    def two():\n        pass\n\nclass Three:\n    pass\n")
                .expect("parses");
        let outline = parsed.outline();
        assert_eq!(outline.len(), 3, "{outline:?}");
        assert_eq!(outline[0].name, "one");
        assert_eq!(outline[0].depth, 0);
        assert_eq!(outline[1].name, "two");
        assert_eq!(outline[1].depth, 1);
        assert_eq!(outline[2].name, "Three");
        assert!(outline[2].is_class);
    }

    #[test]
    fn builds_the_program_tree() {
        let parsed = Parsed::parse("def f():\n    if True:\n        print(1)\n").expect("parses");
        let tree = parsed.program_tree();
        assert_eq!(tree.len(), 1);
        assert_eq!(tree[0].label, "def");
        assert_eq!(tree[0].children.len(), 1);
        assert_eq!(tree[0].children[0].label, "if");
        assert_eq!(tree[0].children[0].children.len(), 1);
    }

    #[test]
    fn colours_the_keywords() {
        let parsed = Parsed::parse("def f():\n    return 1\n").expect("parses");
        let spans = parsed.spans();
        assert!(spans.iter().any(|span| span.kind == SyntaxKind::Keyword));
        assert!(
            spans
                .iter()
                .any(|span| span.kind == SyntaxKind::FunctionName)
        );
        assert!(spans.iter().any(|span| span.kind == SyntaxKind::Number));
    }

    #[test]
    fn colours_the_comments() {
        let parsed = Parsed::parse("# a note\nx = 1\n").expect("parses");
        let spans = parsed.spans();
        assert!(spans.iter().any(|span| span.kind == SyntaxKind::Comment));
    }

    #[test]
    fn finds_the_todos() {
        let todos = todos("# TODO: fix this\nx = 1  # FIXME later\n");
        assert_eq!(todos.len(), 2, "{todos:?}");
        assert_eq!(todos[0].line, 1);
    }
}
