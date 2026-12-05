//! One open file: its editor, where it lives, and the text last saved.

use std::ops::Range;
use std::path::{Path, PathBuf};

use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::component::input::{
    EditorState, LineDecoration, LineDecorationCollection, LineDecorationProvider,
    RangeDecorationCollection, TabSize,
};
use gpui_kit::*;
use pyde_core::analysis::{Check, CodeProblem};
use pyde_core::session::StoredDocument;
use pyde_core::syntax::{OutlineItem, TodoItem, TreeNode};

use crate::{appearance, code_help};

/// The line a run points at: where the debugger waits, or where the program
/// stopped with an error.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RunMarker {
    /// Zero-based.
    pub row: usize,
    /// The debugger waits here; otherwise an error happened here.
    pub paused: bool,
}

impl LineDecorationProvider for RunMarker {
    fn line_decorations(&self, rows: Range<usize>, cx: &App) -> Vec<LineDecoration> {
        if !rows.contains(&self.row) {
            return Vec::new();
        }
        let theme = cx.theme();
        let colour = if self.paused {
            theme.primary
        } else {
            theme.danger
        };
        let mut marker = LineDecoration::new(self.row).with_background(colour.opacity(0.14));
        if self.paused {
            marker = marker.with_gutter_icon(IconName::ArrowRight.path(), colour);
        }
        vec![marker]
    }

    fn has_gutter_icons(&self) -> bool {
        self.paused
    }
}

/// One line of the program tree, flattened for a list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeRow {
    /// Zero for the top level.
    pub depth: u32,
    pub code: String,
    /// One-based.
    pub line: u32,
}

/// What the Outline, Program tree and TODO views list.
#[derive(Clone, Debug, Default)]
pub struct Structure {
    pub outline: Vec<OutlineItem>,
    pub tree: Vec<TreeRow>,
    pub todos: Vec<TodoItem>,
}

impl Structure {
    pub fn from_check(check: Check) -> (Self, Vec<CodeProblem>) {
        let mut tree = Vec::new();
        flatten(check.tree, 0, &mut tree);
        (
            Self {
                outline: check.outline,
                todos: check.todos,
                tree,
            },
            check.problems,
        )
    }
}

fn flatten(nodes: Vec<TreeNode>, depth: u32, rows: &mut Vec<TreeRow>) {
    for node in nodes {
        rows.push(TreeRow {
            depth,
            code: node.code,
            line: node.line,
        });
        flatten(node.children, depth + 1, rows);
    }
}

pub struct Document {
    /// Stays the same while the file is open, so its tab keeps its identity.
    pub id: u64,
    pub editor: Entity<EditorState>,
    pub path: Option<PathBuf>,
    /// The name on the tab: the file name, or `untitled.py` before a save.
    pub name: String,
    pub saved_text: String,
    /// Whether the text differs from the text last saved. The check keeps it
    /// exact; typing sets it at once.
    pub dirty: bool,
    /// The find matches, painted behind the text.
    pub highlights: RangeDecorationCollection,
    /// The line a run points at, if any.
    marker: LineDecorationCollection,
    pub marked: Option<RunMarker>,
    /// The defs, statements and TODOs, as of the last check.
    pub structure: Structure,
    /// The pending live check, dropped when a newer one starts.
    pub check: Task<()>,
    /// The workspace's view of the editor; dropped with the document.
    pub events: Vec<Subscription>,
}

impl Document {
    pub fn new(
        id: u64,
        text: &str,
        path: Option<PathBuf>,
        name: String,
        saved_text: String,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        let tab_size = appearance::settings(cx).tab_size as usize;
        let text = text.to_string();
        let editor = cx.new(|cx| {
            let mut state = EditorState::new(window, cx)
                .language("python")
                .line_number(true)
                .indent_guides(false)
                .tab_size(TabSize {
                    tab_size,
                    hard_tabs: false,
                })
                .default_value(text);
            code_help::attach(&mut state);
            state
        });
        let (highlights, marker) = editor.update(cx, |state, cx| {
            let highlights = state.create_range_decorations_collection(vec![], cx);
            let marker = state.create_line_decorations_collection(
                Rc::new(RunMarker {
                    row: 0,
                    paused: false,
                }),
                cx,
            );
            (highlights, marker)
        });
        marker.clear(cx);
        let dirty = editor.read(cx).value().as_ref() != saved_text;
        Self {
            id,
            editor,
            path,
            name,
            saved_text,
            dirty,
            highlights,
            marker,
            marked: None,
            structure: Structure::default(),
            check: Task::ready(()),
            events: Vec::new(),
        }
    }

    /// The document as the session stores it.
    pub fn stored(&self, cx: &App) -> StoredDocument {
        StoredDocument {
            path: self.path.as_ref().map(|path| path.display().to_string()),
            name: self.name.clone(),
            text: self.text(cx),
            saved_text: self.saved_text.clone(),
        }
    }

    pub fn text(&self, cx: &App) -> String {
        self.editor.read(cx).value().to_string()
    }

    /// Whether this is the file at `path`.
    pub fn is_at(&self, path: &Path) -> bool {
        self.path.as_deref().is_some_and(|own| same_file(own, path))
    }

    /// A new, empty file has nothing in it and no place on disk.
    pub fn is_blank(&self, cx: &App) -> bool {
        self.path.is_none() && !self.dirty && self.text(cx).is_empty()
    }

    /// Marks a line for a run, or takes the mark away.
    pub fn set_marker(&mut self, marker: Option<RunMarker>, cx: &mut App) {
        if self.marked == marker {
            return;
        }
        self.marked = marker;
        match marker {
            Some(marker) => self.marker.set_provider(Rc::new(marker), cx),
            None => self.marker.clear(cx),
        }
    }

    /// Records that the text on screen is now the text on disk.
    pub fn mark_saved(&mut self, path: PathBuf, text: String) {
        self.name = file_name(&path);
        self.path = Some(path);
        self.saved_text = text;
        self.dirty = false;
    }
}

/// The name shown for a path.
pub fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.display().to_string())
}

/// The byte offset of a one-based line and byte column, kept inside the line.
fn byte_at(text: &str, line: u32, column: u32) -> usize {
    let mut start = 0;
    for _ in 1..line.max(1) {
        match text[start..].find('\n') {
            Some(index) => start += index + 1,
            None => return text.len(),
        }
    }
    let line_end = text[start..]
        .find('\n')
        .map_or(text.len(), |index| start + index);
    let mut offset = (start + column.max(1) as usize - 1).min(line_end);
    while !text.is_char_boundary(offset) {
        offset -= 1;
    }
    offset
}

/// The bytes a problem of the live check underlines. An empty span cannot be
/// seen, so it takes in the character there, or the one before at a line end.
pub fn problem_span(text: &str, problem: &CodeProblem) -> Range<usize> {
    let mut start = byte_at(text, problem.line, problem.column);
    let mut end = byte_at(text, problem.end_line, problem.end_column).max(start);
    if end == start {
        match text[start..].chars().next() {
            Some(next) if next != '\n' => end = start + next.len_utf8(),
            _ => {
                if let Some(before) = text[..start].chars().next_back().filter(|c| *c != '\n') {
                    start -= before.len_utf8();
                }
            }
        }
    }
    start..end
}

/// Two paths name the same file when they resolve to the same place; a path
/// that cannot be resolved (not on disk yet) is compared as written.
pub fn same_file(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => a == b,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    // `gpui_kit::*` brings GPUI's own `test` macro; these are plain tests.
    use core::prelude::v1::test;

    #[test]
    fn a_path_shows_its_file_name() {
        assert_eq!(
            file_name(&PathBuf::from("lessons").join("loops.py")),
            "loops.py"
        );
    }

    #[test]
    fn one_check_supplies_the_views_and_the_editor() {
        let source = "# TODO: add a greeting\ndef greet():\n    print(missing)\n";
        let (structure, problems) = Structure::from_check(pyde_core::analysis::check(source));
        assert_eq!(structure.outline[0].name, "greet");
        assert_eq!(structure.todos.len(), 1);
        assert_eq!(
            structure
                .tree
                .iter()
                .map(|row| (row.line, row.depth))
                .collect::<Vec<_>>(),
            [(1, 0), (2, 0), (3, 1)]
        );
        assert!(
            problems
                .iter()
                .any(|problem| problem.line == 3 && problem.kind == "undefined")
        );
    }

    fn problem(line: u32, column: u32, end_line: u32, end_column: u32) -> CodeProblem {
        CodeProblem {
            line,
            column,
            end_line,
            end_column,
            severity: "error".into(),
            message: String::new(),
            kind: String::new(),
            name: None,
            suggestion: None,
        }
    }

    #[test]
    fn a_problem_underlines_the_right_bytes() {
        let text = "x = 1\nprint(nme)\n";
        assert_eq!(&text[problem_span(text, &problem(2, 7, 2, 10))], "nme");
        // An empty span at the end of a line takes the character before it.
        assert_eq!(&text[problem_span(text, &problem(1, 6, 1, 6))], "1");
        // A span past the end of the text stays inside it.
        let span = problem_span(text, &problem(9, 1, 9, 4));
        assert!(span.end <= text.len());
    }

    #[test]
    fn the_same_file_written_two_ways_is_one_file() {
        let dir = std::env::temp_dir();
        let a = dir.join("pyde-same-file.py");
        std::fs::write(&a, "x = 1\n").unwrap();
        let b = dir.join(".").join("pyde-same-file.py");
        assert!(same_file(&a, &b));
        assert!(!same_file(&a, &dir.join("pyde-other-file.py")));
        std::fs::remove_file(&a).ok();
    }
}
