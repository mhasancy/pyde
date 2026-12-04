//! The code editor.
//!
//! A small editor of its own, so the look and the behaviour match the rest of
//! the app exactly: the gutter, the current line, the error line and the
//! debugger's line all sit where a learner expects them.

use egui::{Align2, Color32, FontId, Key, Pos2, Rect, Sense, Stroke, Ui};
use ropey::Rope;

use pyde_core::analysis::CodeProblem;
use pyde_core::syntax::{Span, SyntaxKind};

/// One change, so it can be undone.
#[derive(Clone, Debug)]
struct Edit {
    /// Where the change starts, in bytes.
    start: usize,
    /// What was there before.
    removed: String,
    /// What is there now.
    inserted: String,
    /// Where the caret was before.
    cursor_before: usize,
    /// Where the caret is now.
    cursor_after: usize,
}

/// The colours the editor paints with.
#[derive(Clone, Debug)]
pub struct EditorTheme {
    pub background: Color32,
    pub gutter: Color32,
    pub gutter_text: Color32,
    pub gutter_text_current: Color32,
    pub current_line: Color32,
    pub selection: Color32,
    pub caret: Color32,
    pub text: Color32,
    pub comment: Color32,
    pub string: Color32,
    pub number: Color32,
    pub keyword: Color32,
    pub function: Color32,
    pub class: Color32,
    pub attribute: Color32,
    pub parameter: Color32,
    pub builtin: Color32,
    pub decorator: Color32,
    pub type_name: Color32,
    pub operator: Color32,
    pub punctuation: Color32,
    pub error: Color32,
    pub warning: Color32,
    pub error_line: Color32,
    pub debug_line: Color32,
}

impl Default for EditorTheme {
    fn default() -> Self {
        Self {
            background: Color32::from_rgb(30, 30, 46),
            gutter: Color32::from_rgb(30, 30, 46),
            gutter_text: Color32::from_rgb(110, 110, 130),
            gutter_text_current: Color32::from_rgb(180, 175, 255),
            current_line: Color32::from_rgba_unmultiplied(255, 255, 255, 20),
            selection: Color32::from_rgba_unmultiplied(120, 160, 255, 70),
            caret: Color32::from_rgb(255, 215, 215),
            text: Color32::from_rgb(205, 214, 244),
            comment: Color32::from_rgb(127, 132, 156),
            string: Color32::from_rgb(166, 227, 161),
            number: Color32::from_rgb(250, 179, 135),
            keyword: Color32::from_rgb(203, 166, 247),
            function: Color32::from_rgb(137, 180, 250),
            class: Color32::from_rgb(249, 226, 175),
            attribute: Color32::from_rgb(137, 180, 250),
            parameter: Color32::from_rgb(180, 142, 173),
            builtin: Color32::from_rgb(243, 139, 168),
            decorator: Color32::from_rgb(249, 226, 175),
            type_name: Color32::from_rgb(249, 226, 175),
            operator: Color32::from_rgb(137, 202, 240),
            punctuation: Color32::from_rgb(166, 173, 200),
            error: Color32::from_rgb(243, 139, 168),
            warning: Color32::from_rgb(249, 226, 175),
            error_line: Color32::from_rgba_unmultiplied(243, 139, 168, 38),
            debug_line: Color32::from_rgba_unmultiplied(137, 180, 250, 38),
        }
    }
}

/// What the editor did in one frame.
#[derive(Clone, Debug, Default)]
pub struct EditorOutput {
    /// The text changed.
    pub changed: bool,
    /// The caret moved.
    pub cursor_moved: bool,
    /// The caret is on this line (one-based) and column (one-based).
    pub line: u32,
    pub column: u32,
    /// The learner asked for the clipboard.
    pub copy: Option<String>,
}

/// The editor.
pub struct Editor {
    rope: Rope,
    undo: Vec<Edit>,
    redo: Vec<Edit>,
    /// Where the caret is, in bytes.
    cursor: usize,
    /// Where the selection starts, in bytes.
    anchor: Option<usize>,
    scroll_y: f32,
    scroll_x: f32,
    /// The coloured parts of the text.
    pub spans: Vec<Span>,
    /// The problems the live check found.
    pub problems: Vec<CodeProblem>,
    /// The line the error is on.
    pub error_line: Option<u32>,
    /// The line the debugger stopped on.
    pub debug_line: Option<u32>,
    /// How many spaces one indent is.
    pub tab_size: usize,
    /// The size of the text.
    pub font_size: f32,
    /// The line the editor should scroll to.
    pub wanted_line: Option<u32>,
    /// Set when the editor should take the keyboard focus.
    pub want_focus: bool,
    /// True when the editor owns the keyboard.
    pub active: bool,
    /// Set when the learner pressed the tab key.
    pub wants_tab: bool,
}

impl Default for Editor {
    fn default() -> Self {
        Self::new("")
    }
}

impl Editor {
    /// A new editor holding this text.
    pub fn new(text: &str) -> Self {
        let rope = Rope::from_str(text);
        let cursor = rope.len_bytes();
        Self {
            rope,
            undo: Vec::new(),
            redo: Vec::new(),
            cursor,
            anchor: None,
            scroll_y: 0.0,
            scroll_x: 0.0,
            spans: Vec::new(),
            problems: Vec::new(),
            error_line: None,
            debug_line: None,
            tab_size: 4,
            font_size: 15.0,
            wanted_line: None,
            want_focus: true,
            active: true,
            wants_tab: false,
        }
    }

    /// The text of the file.
    pub fn text(&self) -> String {
        self.rope.to_string()
    }

    /// Replace the whole text, without an undo step. Used when a file is
    /// reloaded from disk.
    pub fn set_text(&mut self, text: &str) {
        self.rope = Rope::from_str(text);
        self.undo.clear();
        self.redo.clear();
        self.cursor = 0;
        self.anchor = None;
    }

    /// How many lines the file has.
    pub fn line_count(&self) -> usize {
        self.rope.len_lines().max(1)
    }

    /// The text of one line, without its line break.
    pub fn line_text(&self, line: usize) -> String {
        self.rope
            .line(line)
            .chars()
            .filter(|c| *c != '\n' && *c != '\r')
            .collect()
    }

    /// The line and column of a place in the text.
    pub fn position(&self, byte: usize) -> (u32, u32) {
        let byte = byte.min(self.rope.len_bytes());
        let char_index = self.rope.byte_to_char(byte);
        let line = self.rope.char_to_line(char_index);
        let line_start = self.rope.line_to_char(line);
        let column = char_index - line_start;
        (line as u32 + 1, column as u32 + 1)
    }

    /// The place in the text of a line and column. Both are one-based.
    pub fn offset(&self, line: u32, column: u32) -> usize {
        let line = (line as usize)
            .saturating_sub(1)
            .min(self.line_count().saturating_sub(1));
        let line_start = self.rope.line_to_char(line);
        let line_len = self.rope.line(line).len_chars();
        let column = (column as usize).saturating_sub(1).min(line_len);
        self.rope.char_to_byte(line_start + column)
    }

    /// The caret's place in the text.
    pub fn cursor(&self) -> usize {
        self.cursor
    }

    /// Put the caret somewhere, without a selection.
    pub fn set_cursor(&mut self, byte: usize) {
        self.cursor = byte.min(self.rope.len_bytes());
        self.anchor = None;
    }

    /// The selected text, if there is a selection.
    pub fn selected_text(&self) -> Option<String> {
        let (start, end) = self.selection()?;
        Some(self.rope.slice(start..end).to_string())
    }

    /// The start and end of the selection.
    pub fn selection(&self) -> Option<(usize, usize)> {
        let anchor = self.anchor?;
        if anchor == self.cursor {
            return None;
        }
        Some(if anchor < self.cursor {
            (anchor, self.cursor)
        } else {
            (self.cursor, anchor)
        })
    }

    /// The word around a place in the text.
    pub fn word_at(&self, byte: usize) -> (usize, usize) {
        let text = self.text();
        let bytes = text.as_bytes();
        let mut start = byte.min(bytes.len());
        let mut end = start;
        while start > 0 && is_word_byte(bytes[start - 1]) {
            start -= 1;
        }
        while end < bytes.len() && is_word_byte(bytes[end]) {
            end += 1;
        }
        (start, end)
    }

    /// Put text in the file, replacing the selection.
    pub fn insert(&mut self, text: &str) {
        let cursor_before = self.cursor;
        let (start, end) = self.selection().unwrap_or((self.cursor, self.cursor));
        let removed = self.rope.slice(start..end).to_string();
        if !removed.is_empty() {
            self.rope.remove(start..end);
        }
        if !text.is_empty() {
            self.rope.insert(start, text);
        }
        let cursor_after = start + text.len();
        self.undo.push(Edit {
            start,
            removed,
            inserted: text.to_string(),
            cursor_before,
            cursor_after,
        });
        self.redo.clear();
        self.cursor = cursor_after;
        self.anchor = None;
    }

    /// Delete the selection, or the character before the caret.
    pub fn backspace(&mut self) {
        if self.selection().is_some() {
            self.insert("");
            return;
        }
        if self.cursor == 0 {
            return;
        }
        let start = previous_boundary(&self.text(), self.cursor);
        let removed = self.rope.slice(start..self.cursor).to_string();
        let cursor_before = self.cursor;
        self.rope.remove(start..self.cursor);
        self.undo.push(Edit {
            start,
            removed,
            inserted: String::new(),
            cursor_before,
            cursor_after: start,
        });
        self.redo.clear();
        self.cursor = start;
    }

    /// Delete the selection, or the character after the caret.
    pub fn delete(&mut self) {
        if self.selection().is_some() {
            self.insert("");
            return;
        }
        let len = self.rope.len_bytes();
        if self.cursor >= len {
            return;
        }
        let text = self.text();
        let end = next_boundary(&text, self.cursor);
        let removed = self.rope.slice(self.cursor..end).to_string();
        let cursor_before = self.cursor;
        self.rope.remove(self.cursor..end);
        self.undo.push(Edit {
            start: self.cursor,
            removed,
            inserted: String::new(),
            cursor_before,
            cursor_after: self.cursor,
        });
        self.redo.clear();
    }

    /// Start a new line, keeping the indent of the current one.
    pub fn newline(&mut self) {
        let (line, _column) = self.position(self.cursor);
        let text = self.line_text(line as usize - 1);
        let indent: String = text.chars().take_while(|c| *c == ' ').collect();
        let trimmed = text.trim();
        // A line that opens a block gets one more level of indent.
        let extra = if trimmed.ends_with(':') {
            " ".repeat(self.tab_size)
        } else {
            String::new()
        };
        self.insert(&format!("\n{indent}{extra}"));
    }

    /// Insert one indent, or indent the selected lines.
    pub fn indent(&mut self) {
        if self.selection().is_some() {
            self.indent_lines(true);
            return;
        }
        self.insert(&" ".repeat(self.tab_size));
    }

    /// Remove one indent from the selected lines.
    pub fn dedent(&mut self) {
        self.indent_lines(false);
    }

    /// Add or remove an indent on every line the selection touches.
    fn indent_lines(&mut self, add: bool) {
        let (start, end) = self.selection().unwrap_or((self.cursor, self.cursor));
        let first = self.position(start).0 as usize - 1;
        let last = self.position(end).0 as usize - 1;
        let width = self.tab_size;
        self.map_lines(first, last, &mut |line| {
            if add {
                format!("{}{}", " ".repeat(width), line)
            } else {
                let spaces = line.len() - line.trim_start_matches(' ').len();
                let remove = spaces.min(width);
                line[remove..].to_string()
            }
        });
    }

    /// Change every line the selection touches.
    fn map_lines(&mut self, first: usize, last: usize, change: &mut dyn FnMut(&str) -> String) {
        let text = self.text();
        let lines: Vec<&str> = text.split('\n').collect();
        let mut out = String::new();
        for (index, line) in lines.iter().enumerate() {
            let body = line.strip_suffix('\r').unwrap_or(line);
            let ending = if line.len() != body.len() { "\r" } else { "" };
            if index >= first && index <= last {
                out.push_str(&change(body));
            } else {
                out.push_str(body);
            }
            out.push_str(ending);
            if index + 1 < lines.len() {
                out.push('\n');
            }
        }
        if out == text {
            return;
        }
        let cursor_before = self.cursor;
        self.rope = Rope::from_str(&out);
        self.undo.push(Edit {
            start: 0,
            removed: text,
            inserted: out,
            cursor_before,
            cursor_after: self.cursor.min(self.rope.len_bytes()),
        });
        self.redo.clear();
    }

    /// Turn the selected lines into comments, or back.
    pub fn toggle_comment(&mut self) {
        let (start, end) = self.selection().unwrap_or((self.cursor, self.cursor));
        let first = self.position(start).0 as usize - 1;
        let last = self.position(end).0 as usize - 1;
        let mut all_commented = true;
        let text = self.text();
        for (index, line) in text.split('\n').enumerate() {
            if index < first || index > last {
                continue;
            }
            let body = line.strip_suffix('\r').unwrap_or(line);
            if !body.trim().is_empty() && !body.trim_start().starts_with('#') {
                all_commented = false;
            }
        }
        self.map_lines(first, last, &mut |line| {
            if line.trim().is_empty() {
                return line.to_string();
            }
            let indent = line.len() - line.trim_start().len();
            let body = &line[indent..];
            if all_commented {
                let without = body.trim_start().trim_start_matches('#');
                format!("{}{}", &line[..indent], without.trim_start())
            } else {
                format!("{}# {}", &line[..indent], body)
            }
        });
    }

    /// Undo the last change.
    pub fn undo(&mut self) {
        let Some(edit) = self.undo.pop() else {
            return;
        };
        let end = edit.start + edit.inserted.len();
        if end <= self.rope.len_bytes() {
            self.rope.remove(edit.start..end);
        }
        if !edit.removed.is_empty() {
            self.rope.insert(edit.start, &edit.removed);
        }
        self.cursor = edit.cursor_before.min(self.rope.len_bytes());
        self.anchor = None;
        self.redo.push(edit);
    }

    /// Redo the last undone change.
    pub fn redo(&mut self) {
        let Some(edit) = self.redo.pop() else {
            return;
        };
        let end = edit.start + edit.removed.len();
        if end <= self.rope.len_bytes() {
            self.rope.remove(edit.start..end);
        }
        if !edit.inserted.is_empty() {
            self.rope.insert(edit.start, &edit.inserted);
        }
        self.cursor = edit.cursor_after.min(self.rope.len_bytes());
        self.anchor = None;
        self.undo.push(edit);
    }

    /// Move the caret by whole characters.
    pub fn move_by(&mut self, delta: i64, extend: bool) {
        let text = self.text();
        let mut cursor = self.cursor;
        let mut left = delta;
        while left > 0 {
            if cursor >= text.len() {
                break;
            }
            let next = next_boundary(&text, cursor);
            cursor = next;
            left -= 1;
        }
        while left < 0 {
            if cursor == 0 {
                break;
            }
            cursor = previous_boundary(&text, cursor);
            left += 1;
        }
        self.set_caret(cursor, extend);
    }

    /// Move the caret to the start or end of the line.
    pub fn move_to_line_edge(&mut self, end: bool, extend: bool) {
        let (line, _) = self.position(self.cursor);
        let line = line as usize - 1;
        let start = self.rope.line_to_byte(line);
        let text = self.line_text(line);
        let target = if end { start + text.len() } else { start };
        self.set_caret(target, extend);
    }

    /// Move the caret to the start or end of the file.
    pub fn move_to_file_edge(&mut self, end: bool, extend: bool) {
        let target = if end { self.rope.len_bytes() } else { 0 };
        self.set_caret(target, extend);
    }

    /// Move the caret one word to the left or right.
    pub fn move_by_word(&mut self, forward: bool, extend: bool) {
        let text = self.text();
        let mut cursor = self.cursor;
        if forward {
            while cursor < text.len() && !is_word_byte(text.as_bytes()[cursor]) {
                cursor = next_boundary(&text, cursor);
            }
            while cursor < text.len() && is_word_byte(text.as_bytes()[cursor]) {
                cursor = next_boundary(&text, cursor);
            }
        } else {
            while cursor > 0 && !is_word_byte(text.as_bytes()[cursor - 1]) {
                cursor = previous_boundary(&text, cursor);
            }
            while cursor > 0 && is_word_byte(text.as_bytes()[cursor - 1]) {
                cursor = previous_boundary(&text, cursor);
            }
        }
        self.set_caret(cursor, extend);
    }

    /// Put the caret somewhere, keeping or dropping the selection.
    pub fn set_caret(&mut self, byte: usize, extend: bool) {
        let byte = byte.min(self.rope.len_bytes());
        if extend {
            if self.anchor.is_none() {
                self.anchor = Some(self.cursor);
            }
        } else {
            self.anchor = None;
        }
        self.cursor = byte;
    }

    /// Select everything.
    pub fn select_all(&mut self) {
        self.anchor = Some(0);
        self.cursor = self.rope.len_bytes();
    }

    /// The place of the beginning of a line, in bytes.
    fn line_start_byte(&self, line: usize) -> usize {
        self.rope
            .line_to_byte(line.min(self.line_count().saturating_sub(1)))
    }
}

/// Is this byte part of a name?
fn is_word_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_' || byte >= 0x80
}

/// The boundary before a place in the text.
fn previous_boundary(text: &str, byte: usize) -> usize {
    let bytes = text.as_bytes();
    let mut index = byte.min(bytes.len());
    if index == 0 {
        return 0;
    }
    index -= 1;
    while index > 0 && (bytes[index] & 0xC0) == 0x80 {
        index -= 1;
    }
    index
}

/// The boundary after a place in the text.
fn next_boundary(text: &str, byte: usize) -> usize {
    let bytes = text.as_bytes();
    let mut index = byte.min(bytes.len());
    if index >= bytes.len() {
        return bytes.len();
    }
    index += 1;
    while index < bytes.len() && (bytes[index] & 0xC0) == 0x80 {
        index += 1;
    }
    index
}

impl Editor {
    /// Draw the editor and handle what the learner does.
    pub fn ui(&mut self, ui: &mut Ui, theme: &EditorTheme, read_only: bool) -> EditorOutput {
        let mut output = EditorOutput::default();
        let font = FontId::monospace(self.font_size);
        let char_width = ui
            .ctx()
            .fonts_mut(|fonts| fonts.glyph_width(&font, 'M'))
            .max(1.0);
        let row_height = self.font_size * 1.6;

        let available = ui.available_size();
        let gutter_width = self.gutter_width(ui, char_width);
        let rect = Rect::from_min_size(ui.min_rect().min, available);
        let id = ui.make_persistent_id("editor");
        let response = ui.interact(rect, id, Sense::click_and_drag());
        let painter = ui.painter().clone();

        // The editor only takes keys when it owns the keyboard, so the
        // answer box in the output panel keeps its own.
        if self.want_focus {
            self.active = true;
            self.want_focus = false;
        }
        if response.clicked() {
            self.active = true;
        }

        // The text area, without the gutter.
        let code_rect = Rect::from_min_max(
            Pos2::new(rect.left() + gutter_width, rect.top()),
            rect.right_bottom(),
        );

        // Scroll.
        let lines = self.line_count();
        let total_height = lines as f32 * row_height;
        let max_scroll = (total_height - code_rect.height()).max(0.0);
        if let Some(wanted) = self.wanted_line.take() {
            let line = wanted.saturating_sub(1) as f32;
            let target = (line * row_height) - code_rect.height() / 2.0;
            self.scroll_y = target.clamp(0.0, max_scroll);
        }
        self.scroll_y = self.scroll_y.clamp(0.0, max_scroll);
        if response.hovered() {
            let scroll = ui.input(|input| input.smooth_scroll_delta.y);
            if scroll.abs() > 0.1 {
                self.scroll_y = (self.scroll_y - scroll).clamp(0.0, max_scroll);
            }
            let horizontal = ui.input(|input| input.smooth_scroll_delta.x);
            if horizontal.abs() > 0.1 {
                self.scroll_x = (self.scroll_x - horizontal).max(0.0);
            }
        }

        let first_line = (self.scroll_y / row_height).floor().max(0.0) as usize;
        let visible = (code_rect.height() / row_height).ceil() as usize + 1;

        // The line the caret is on.
        let (cursor_line, cursor_column) = self.position(self.cursor);
        let error_line = self.error_line;
        let debug_line = self.debug_line;

        // Paint the background.
        painter.rect_filled(code_rect, 0.0, theme.background);
        painter.rect_filled(
            Rect::from_min_max(
                Pos2::new(rect.left(), rect.top()),
                Pos2::new(rect.left() + gutter_width, rect.bottom()),
            ),
            0.0,
            theme.gutter,
        );

        // The current line.
        if cursor_line >= 1 {
            let line = cursor_line as usize - 1;
            let y = code_rect.top() + line as f32 * row_height - self.scroll_y;
            if y + row_height >= code_rect.top() && y <= code_rect.bottom() {
                painter.rect_filled(
                    Rect::from_min_max(
                        Pos2::new(code_rect.left(), y),
                        Pos2::new(code_rect.right(), y + row_height),
                    ),
                    0.0,
                    theme.current_line,
                );
            }
        }
        // The error line.
        if let Some(line) = error_line
            && line >= 1
        {
            let y = code_rect.top() + (line as f32 - 1.0) * row_height - self.scroll_y;
            if y + row_height >= code_rect.top() && y <= code_rect.bottom() {
                painter.rect_filled(
                    Rect::from_min_max(
                        Pos2::new(code_rect.left(), y),
                        Pos2::new(code_rect.right(), y + row_height),
                    ),
                    0.0,
                    theme.error_line,
                );
                painter.rect_filled(
                    Rect::from_min_max(
                        Pos2::new(code_rect.left(), y),
                        Pos2::new(code_rect.left() + 3.0, y + row_height),
                    ),
                    0.0,
                    theme.error,
                );
            }
        }
        // The debugger's line.
        if let Some(line) = debug_line
            && line >= 1
        {
            let y = code_rect.top() + (line as f32 - 1.0) * row_height - self.scroll_y;
            if y + row_height >= code_rect.top() && y <= code_rect.bottom() {
                painter.rect_filled(
                    Rect::from_min_max(
                        Pos2::new(code_rect.left(), y),
                        Pos2::new(code_rect.right(), y + row_height),
                    ),
                    0.0,
                    theme.debug_line,
                );
                painter.rect_filled(
                    Rect::from_min_max(
                        Pos2::new(code_rect.left(), y),
                        Pos2::new(code_rect.left() + 3.0, y + row_height),
                    ),
                    0.0,
                    theme.function,
                );
            }
        }

        // The selection.
        if let Some((start, end)) = self.selection() {
            let (start_line, start_column) = self.position(start);
            let (end_line, end_column) = self.position(end);
            for line in start_line..=end_line {
                let from = if line == start_line {
                    start_column as f32 - 1.0
                } else {
                    0.0
                };
                let to = if line == end_line {
                    end_column as f32 - 1.0
                } else {
                    self.line_text(line as usize - 1).chars().count() as f32
                };
                let y = code_rect.top() + (line as f32 - 1.0) * row_height - self.scroll_y;
                if y + row_height < code_rect.top() || y > code_rect.bottom() {
                    continue;
                }
                painter.rect_filled(
                    Rect::from_min_max(
                        Pos2::new(code_rect.left() + from * char_width - self.scroll_x, y),
                        Pos2::new(
                            code_rect.left() + to * char_width - self.scroll_x,
                            y + row_height,
                        ),
                    ),
                    0.0,
                    theme.selection,
                );
            }
        }

        // The problems, underlined.
        for problem in &self.problems {
            let line = problem.line as usize - 1;
            let y = code_rect.top() + line as f32 * row_height - self.scroll_y;
            if y + row_height < code_rect.top() || y > code_rect.bottom() {
                continue;
            }
            let from = (problem.column as f32 - 1.0) * char_width;
            let to = (problem.end_column as f32 - 1.0).max(problem.column as f32) * char_width;
            let colour = if problem.severity == "error" {
                theme.error
            } else {
                theme.warning
            };
            painter.line_segment(
                [
                    Pos2::new(
                        code_rect.left() + from - self.scroll_x,
                        y + row_height - 2.0,
                    ),
                    Pos2::new(code_rect.left() + to - self.scroll_x, y + row_height - 2.0),
                ],
                Stroke::new(1.5, colour),
            );
        }

        // The text.
        for index in 0..visible {
            let line = first_line + index;
            if line >= lines {
                break;
            }
            let y = code_rect.top() + line as f32 * row_height - self.scroll_y;
            if y + row_height < code_rect.top() || y > code_rect.bottom() {
                continue;
            }
            // The line number.
            let number = (line + 1).to_string();
            painter.text(
                Pos2::new(rect.left() + gutter_width - 8.0, y + row_height * 0.5),
                Align2::RIGHT_CENTER,
                number,
                font.clone(),
                if (cursor_line as usize - 1) == line {
                    theme.gutter_text_current
                } else {
                    theme.gutter_text
                },
            );
            // The code.
            let text = self.line_text(line);
            if text.is_empty() {
                continue;
            }
            let line_start = self.line_start_byte(line);
            let runs = self.runs_for_line(line_start, &text, theme);
            let mut x = code_rect.left() - self.scroll_x;
            for (part, colour) in runs {
                let width = char_width * part.chars().count() as f32;
                painter.text(
                    Pos2::new(x, y + row_height * 0.5),
                    Align2::LEFT_CENTER,
                    part,
                    font.clone(),
                    colour,
                );
                x += width;
            }
        }

        // The caret.
        {
            let x = code_rect.left() + (cursor_column as f32 - 1.0) * char_width - self.scroll_x;
            let y = code_rect.top() + (cursor_line as f32 - 1.0) * row_height - self.scroll_y;
            if y >= code_rect.top() - row_height && y <= code_rect.bottom() {
                painter.rect_filled(
                    Rect::from_min_max(
                        Pos2::new(x, y + 2.0),
                        Pos2::new(x + 1.5, y + row_height - 2.0),
                    ),
                    0.0,
                    theme.caret,
                );
            }
        }

        // What the learner does.
        if response.clicked() {
            if let Some(pos) = response.interact_pointer_pos() {
                if pos.x < code_rect.left() {
                    // The gutter: put the caret on that line.
                    let line = ((pos.y - code_rect.top() + self.scroll_y) / row_height).floor();
                    let line = (line as usize).min(lines.saturating_sub(1));
                    let target = self.line_start_byte(line);
                    self.set_caret(target, false);
                    output.cursor_moved = true;
                } else {
                    let column = ((pos.x - code_rect.left() + self.scroll_x) / char_width).floor();
                    let column = column.max(0.0) as u32;
                    let line = ((pos.y - code_rect.top() + self.scroll_y) / row_height).floor();
                    let line = (line.max(0.0) as u32).min(lines as u32);
                    let target = self.offset(line, column + 1);
                    self.set_caret(target, response.dragged());
                    output.cursor_moved = true;
                }
            }
        } else if response.dragged()
            && let Some(pos) = response.interact_pointer_pos()
        {
            let column = ((pos.x - code_rect.left() + self.scroll_x) / char_width).floor();
            let column = column.max(0.0) as u32;
            let line = ((pos.y - code_rect.top() + self.scroll_y) / row_height).floor();
            let line = (line.max(0.0) as u32).min(lines as u32);
            let target = self.offset(line, column + 1);
            self.set_caret(target, true);
            output.cursor_moved = true;
        }

        if response.double_clicked() {
            let (start, end) = self.word_at(self.cursor);
            self.anchor = Some(start);
            self.cursor = end;
            output.cursor_moved = true;
        }

        if !read_only && self.active {
            self.handle_keys(ui, &mut output);
        }

        output.line = cursor_line;
        output.column = cursor_column;
        output
    }

    /// The width of the gutter.
    fn gutter_width(&self, _ui: &Ui, char_width: f32) -> f32 {
        let digits = (self.line_count() as f64).log10().floor() as u32 + 1;
        (digits as f32 * char_width) + 18.0
    }

    /// The coloured parts of one line.
    fn runs_for_line(
        &self,
        line_start: usize,
        text: &str,
        theme: &EditorTheme,
    ) -> Vec<(String, Color32)> {
        let mut runs: Vec<(String, Color32)> = Vec::new();
        let mut index = 0usize;
        while index < text.len() {
            let byte = line_start + index;
            let span = self
                .spans
                .iter()
                .find(|span| span.start <= byte && span.end > byte);
            let colour = match span {
                Some(span) => self.colour(theme, span.kind),
                None => theme.text,
            };
            // How far does this run go?
            let mut stop = index + 1;
            while stop < text.len() {
                let candidate = line_start + stop;
                let next = self
                    .spans
                    .iter()
                    .find(|span| span.start <= candidate && span.end > candidate)
                    .map(|span| self.colour(theme, span.kind))
                    .unwrap_or(theme.text);
                if next != colour {
                    break;
                }
                stop += 1;
            }
            // Do not cut a character in half.
            while stop > index + 1 && !text.is_char_boundary(stop) {
                stop -= 1;
            }
            let part = &text[index..stop];
            let part = part.to_string();
            match runs.last_mut() {
                Some((last, last_colour)) if *last_colour == colour => {
                    last.push_str(&part);
                }
                _ => runs.push((part, colour)),
            }
            index = stop;
        }
        runs
    }

    /// The colour of a kind of text.
    fn colour(&self, theme: &EditorTheme, kind: SyntaxKind) -> Color32 {
        match kind {
            SyntaxKind::Keyword => theme.keyword,
            SyntaxKind::Comment => theme.comment,
            SyntaxKind::String | SyntaxKind::Escape => theme.string,
            SyntaxKind::Number | SyntaxKind::Constant => theme.number,
            SyntaxKind::FunctionName | SyntaxKind::FunctionCall | SyntaxKind::MethodCall => {
                theme.function
            }
            SyntaxKind::ClassName => theme.class,
            SyntaxKind::Attribute => theme.attribute,
            SyntaxKind::Parameter => theme.parameter,
            SyntaxKind::Builtin => theme.builtin,
            SyntaxKind::Decorator => theme.decorator,
            SyntaxKind::Type => theme.type_name,
            SyntaxKind::Operator => theme.operator,
            SyntaxKind::Punctuation => theme.punctuation,
            SyntaxKind::ModuleName => theme.class,
            SyntaxKind::Variable => theme.text,
            SyntaxKind::Error => theme.error,
        }
    }

    /// Handle the keys.
    fn handle_keys(&mut self, ui: &Ui, output: &mut EditorOutput) {
        let mut changed = false;
        let events = ui.ctx().input(|input| input.events.clone());
        for event in events {
            match event {
                egui::Event::Text(text) => {
                    if !text.is_empty() {
                        self.insert(&text);
                        changed = true;
                    }
                }
                egui::Event::Paste(text) => {
                    self.insert(&text);
                    changed = true;
                }
                egui::Event::Copy => {
                    if let Some(text) = self.selected_text() {
                        output.copy = Some(text);
                    }
                }
                egui::Event::Cut => {
                    if let Some(text) = self.selected_text() {
                        output.copy = Some(text);
                        self.insert("");
                        changed = true;
                    }
                }
                egui::Event::Key {
                    key,
                    physical_key: _,
                    pressed: true,
                    repeat: false,
                    modifiers,
                } => {
                    let command = modifiers.command;
                    let shift = modifiers.shift;
                    match key {
                        Key::ArrowLeft => {
                            if command {
                                self.move_by_word(false, shift);
                            } else {
                                self.move_by(-1, shift);
                            }
                        }
                        Key::ArrowRight => {
                            if command {
                                self.move_by_word(true, shift);
                            } else {
                                self.move_by(1, shift);
                            }
                        }
                        Key::ArrowUp => {
                            self.move_line(-1, shift);
                        }
                        Key::ArrowDown => {
                            self.move_line(1, shift);
                        }
                        Key::Home => {
                            if command {
                                self.move_to_file_edge(false, shift);
                            } else {
                                self.move_to_line_edge(false, shift);
                            }
                        }
                        Key::End => {
                            if command {
                                self.move_to_file_edge(true, shift);
                            } else {
                                self.move_to_line_edge(true, shift);
                            }
                        }
                        Key::PageUp => self.move_line(-10, shift),
                        Key::PageDown => self.move_line(10, shift),
                        Key::Backspace => {
                            self.backspace();
                            changed = true;
                        }
                        Key::Delete => {
                            self.delete();
                            changed = true;
                        }
                        Key::Enter => {
                            self.newline();
                            changed = true;
                        }
                        Key::Tab => {
                            if shift {
                                self.dedent();
                            } else {
                                self.indent();
                            }
                            changed = true;
                            self.wants_tab = true;
                        }
                        Key::A if command => self.select_all(),
                        Key::Z if command && shift => self.redo(),
                        Key::Z if command => self.undo(),
                        Key::Y if command => self.redo(),
                        _ => {}
                    }
                }
                _ => {}
            }
        }
        output.changed = changed;
    }

    /// Move the caret up or down a line.
    fn move_line(&mut self, delta: i64, extend: bool) {
        let (line, column) = self.position(self.cursor);
        let lines = self.line_count() as i64;
        let target = (line as i64 - 1 + delta).clamp(0, lines - 1) as u32;
        let byte = self.offset(target + 1, column);
        self.set_caret(byte, extend);
    }
}
