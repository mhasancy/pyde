//! The output of a running program.
//!
//! The buffer keeps the newest text and forgets the rest, so a program that
//! prints forever cannot slow the window down. A carriage return rewrites the
//! line, the way a terminal does, so a progress bar still works.

/// The biggest text the buffer keeps.
pub const MAX_OUTPUT_CHARS: usize = 400_000;

/// The most line breaks the buffer keeps.
const MAX_OUTPUT_LINES: usize = 2_000;

/// The biggest text in one piece.
const MAX_SEGMENT_CHARS: usize = 16_000;

/// Where a piece of text came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SegmentKind {
    Stdout,
    Stderr,
    /// A message from PyDE itself.
    System,
    /// Something the learner typed.
    Input,
}

/// One piece of text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Segment {
    pub kind: SegmentKind,
    pub text: String,
}

/// The output of one run.
#[derive(Clone, Debug, Default)]
pub struct OutputBuffer {
    pub segments: Vec<Segment>,
    /// How many characters the buffer holds, so appending never counts twice.
    pub total: usize,
    /// Set once something has been dropped. It stays until the buffer is
    /// cleared, so the notice does not flicker.
    pub truncated: bool,
    /// The last text ended with a carriage return.
    pub carriage: bool,
}

impl OutputBuffer {
    /// An empty buffer.
    pub fn new() -> Self {
        Self::default()
    }

    /// Forget everything.
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    /// Add text.
    pub fn push(&mut self, kind: SegmentKind, text: &str) {
        if text.is_empty() {
            return;
        }
        if kind == SegmentKind::Stdout || kind == SegmentKind::Stderr {
            self.push_program_text(kind, text);
            return;
        }
        self.push_plain(kind, text);
    }

    /// Add text that is never rewritten by a carriage return.
    fn push_plain(&mut self, kind: SegmentKind, text: &str) {
        let mut rest = text;
        while !rest.is_empty() {
            let room = MAX_SEGMENT_CHARS;
            let take = rest
                .char_indices()
                .take_while(|(index, _)| *index < room)
                .last()
                .map(|(index, character)| index + character.len_utf8())
                .unwrap_or(0);
            let take = take
                .min(rest.len())
                .max(rest.chars().next().map_or(0, |c| c.len_utf8()));
            let (part, tail) = rest.split_at(take);
            self.merge(kind, part);
            rest = tail;
        }
    }

    /// Add text the program printed, and let a carriage return rewrite it.
    fn push_program_text(&mut self, kind: SegmentKind, text: &str) {
        let mut rest = text;
        if self.carriage && !rest.starts_with('\n') {
            self.erase_line();
            self.carriage = false;
        }
        while !rest.is_empty() {
            match rest.find(['\r', '\n']) {
                Some(index) => {
                    let (part, tail) = rest.split_at(index);
                    if !part.is_empty() {
                        self.merge(kind, part);
                    }
                    if let Some(stripped) = tail.strip_prefix("\r\n") {
                        self.merge(kind, "\n");
                        rest = stripped;
                    } else if let Some(stripped) = tail.strip_prefix('\r') {
                        self.carriage = true;
                        rest = stripped;
                    } else {
                        self.merge(kind, "\n");
                        rest = &tail[1..];
                    }
                }
                None => {
                    self.merge(kind, rest);
                    rest = "";
                }
            }
        }
    }

    /// Add text to the last piece when it has the same kind.
    fn merge(&mut self, kind: SegmentKind, text: &str) {
        if text.is_empty() {
            return;
        }
        self.total += text.len();
        match self.segments.last_mut() {
            Some(last)
                if last.kind == kind && last.text.len() + text.len() <= MAX_SEGMENT_CHARS =>
            {
                last.text.push_str(text);
            }
            _ => {
                let mut piece = text.to_string();
                while piece.len() > MAX_SEGMENT_CHARS {
                    let cut = piece
                        .char_indices()
                        .take_while(|(index, _)| *index < MAX_SEGMENT_CHARS)
                        .last()
                        .map(|(index, character)| index + character.len_utf8())
                        .unwrap_or(MAX_SEGMENT_CHARS);
                    self.segments.push(Segment {
                        kind,
                        text: piece[..cut].to_string(),
                    });
                    piece = piece[cut..].to_string();
                }
                if !piece.is_empty() {
                    self.segments.push(Segment { kind, text: piece });
                }
            }
        }
        self.trim();
    }

    /// Remove the text after the last line break.
    fn erase_line(&mut self) {
        while let Some(last) = self.segments.last_mut() {
            let line_start = last.text.rfind('\n').map(|index| index + 1).unwrap_or(0);
            let removed = last.text.len() - line_start;
            self.total -= removed;
            if line_start > 0 {
                last.text.truncate(line_start);
                break;
            }
            self.segments.pop();
        }
    }

    /// Drop the oldest text when the buffer is too big.
    fn trim(&mut self) {
        let before = self.total;
        let mut total = self.total;
        let mut first = 0;
        while total > MAX_OUTPUT_CHARS && first < self.segments.len() {
            let head = &self.segments[first];
            let excess = total - MAX_OUTPUT_CHARS;
            if head.text.len() <= excess {
                total -= head.text.len();
                first += 1;
            } else {
                let cut = head
                    .text
                    .char_indices()
                    .take_while(|(index, _)| *index <= excess)
                    .last()
                    .map(|(index, character)| index + character.len_utf8())
                    .unwrap_or(excess);
                total -= cut;
                self.segments[first].text = head.text[cut..].to_string();
                first += 1;
            }
        }
        if first > 0 {
            self.segments.drain(..first);
        }
        self.total = total;

        // Short lines can overwhelm the layout long before the character
        // limit, so the number of line breaks is limited too.
        let mut breaks = 0;
        for segment in self.segments.iter().rev() {
            breaks += segment.text.matches('\n').count();
            if breaks > MAX_OUTPUT_LINES {
                break;
            }
        }
        if breaks > MAX_OUTPUT_LINES {
            let mut count = 0;
            let mut cut = 0;
            for (index, segment) in self.segments.iter().enumerate().rev() {
                count += segment.text.matches('\n').count();
                if count > MAX_OUTPUT_LINES {
                    cut = index + 1;
                    break;
                }
            }
            if cut > 0 && cut < self.segments.len() {
                let removed: usize = self.segments[..cut]
                    .iter()
                    .map(|segment| segment.text.len())
                    .sum();
                self.segments.drain(..cut);
                self.total = self.total.saturating_sub(removed);
                self.truncated = true;
            }
        }
        if self.total < before {
            self.truncated = true;
        }
        if self.total > MAX_OUTPUT_CHARS {
            self.truncated = true;
        }
    }

    /// The whole text, for the terminal-like view.
    #[allow(dead_code)]
    pub fn plain_text(&self) -> String {
        self.segments
            .iter()
            .map(|segment| segment.text.as_str())
            .collect()
    }
}

/// The box where the learner types an answer for the program.
///
/// The keyboard is handled by the app, not by a text widget, so the code
/// editor and this box can take turns without fighting over the focus.
#[derive(Clone, Debug, Default)]
pub struct InputLine {
    /// What has been typed so far.
    pub text: String,
    /// The answers that were given before.
    pub history: Vec<String>,
    /// How far back in the history the learner is.
    pub back: usize,
}

/// What the learner asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputAction {
    /// Send the line to the program.
    Send,
    /// Close the program's input.
    Close,
    /// Nothing happened.
    None,
}

impl InputLine {
    /// A new, empty box.
    pub fn new() -> Self {
        Self::default()
    }

    /// Handle the keys.
    pub fn handle(&mut self, events: &[egui::Event]) -> InputAction {
        let mut action = InputAction::None;
        for event in events {
            match event {
                egui::Event::Text(text) => {
                    if !text.is_empty() && !text.contains('\n') {
                        self.text.push_str(text);
                    }
                }
                egui::Event::Key {
                    key,
                    physical_key: _,
                    pressed: true,
                    repeat: false,
                    modifiers,
                } => match key {
                    egui::Key::Enter => {
                        if !self.text.trim().is_empty() {
                            self.history.push(self.text.clone());
                            if self.history.len() > 100 {
                                self.history.remove(0);
                            }
                        }
                        action = InputAction::Send;
                    }
                    egui::Key::Backspace => {
                        self.text.pop();
                    }
                    egui::Key::ArrowUp => {
                        self.recall(1);
                    }
                    egui::Key::ArrowDown => {
                        self.recall(-1);
                    }
                    egui::Key::D if modifiers.command && self.text.is_empty() => {
                        action = InputAction::Close;
                    }
                    _ => {}
                },
                _ => {}
            }
        }
        action
    }

    /// Take a line from the history.
    fn recall(&mut self, step: i64) {
        if self.history.is_empty() {
            return;
        }
        let size = self.history.len() as i64;
        self.back = (self.back as i64 + step).clamp(0, size) as usize;
        self.text = if self.back == 0 {
            String::new()
        } else {
            self.history[size as usize - self.back].clone()
        };
    }

    /// The line that was typed, and clear the box.
    pub fn take(&mut self) -> String {
        self.back = 0;
        std::mem::take(&mut self.text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_is_typed() {
        let mut line = InputLine::new();
        line.handle(&[egui::Event::Text("Ada".into())]);
        assert_eq!(line.text, "Ada");
    }

    #[test]
    fn enter_sends_the_line() {
        let mut line = InputLine::new();
        line.handle(&[egui::Event::Text("Ada".into())]);
        let action = line.handle(&[egui::Event::Key {
            key: egui::Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::default(),
        }]);
        assert_eq!(action, InputAction::Send);
        assert_eq!(line.take(), "Ada");
    }

    #[test]
    fn the_history_can_be_recalled() {
        let mut line = InputLine::new();
        line.history = vec!["one".into(), "two".into()];
        line.handle(&[egui::Event::Key {
            key: egui::Key::ArrowUp,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::default(),
        }]);
        assert_eq!(line.text, "two");
    }

    #[test]
    fn backspace_removes_a_letter() {
        let mut line = InputLine::new();
        line.handle(&[egui::Event::Text("Ad".into())]);
        line.handle(&[egui::Event::Key {
            key: egui::Key::Backspace,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::default(),
        }]);
        assert_eq!(line.text, "A");
    }
}

#[cfg(test)]
mod buffer_tests {
    use super::*;

    #[test]
    fn text_is_kept_in_order() {
        let mut buffer = OutputBuffer::new();
        buffer.push(SegmentKind::Stdout, "hello\n");
        buffer.push(SegmentKind::Stderr, "oops\n");
        assert_eq!(buffer.plain_text(), "hello\noops\n");
        assert_eq!(buffer.segments.len(), 2);
    }

    #[test]
    fn the_same_stream_is_merged() {
        let mut buffer = OutputBuffer::new();
        buffer.push(SegmentKind::Stdout, "a");
        buffer.push(SegmentKind::Stdout, "b");
        assert_eq!(buffer.segments.len(), 1);
        assert_eq!(buffer.plain_text(), "ab");
    }

    #[test]
    fn a_carriage_return_rewrites_the_line() {
        let mut buffer = OutputBuffer::new();
        buffer.push(SegmentKind::Stdout, "10%\r");
        buffer.push(SegmentKind::Stdout, "50%\r");
        buffer.push(SegmentKind::Stdout, "done\n");
        assert_eq!(buffer.plain_text(), "done\n");
    }

    #[test]
    fn a_newline_after_a_carriage_return_is_one_break() {
        let mut buffer = OutputBuffer::new();
        buffer.push(SegmentKind::Stdout, "a\r");
        buffer.push(SegmentKind::Stdout, "\nb");
        assert_eq!(buffer.plain_text(), "a\nb");
    }

    #[test]
    fn the_oldest_text_is_dropped() {
        let mut buffer = OutputBuffer::new();
        let block = "x".repeat(100_000);
        for _ in 0..10 {
            buffer.push(SegmentKind::Stdout, &block);
        }
        assert!(buffer.total <= MAX_OUTPUT_CHARS + 100_000);
        assert!(buffer.truncated);
    }

    #[test]
    fn typed_text_is_never_rewritten() {
        let mut buffer = OutputBuffer::new();
        buffer.push(SegmentKind::Stdout, "a\r");
        buffer.push(SegmentKind::Input, "typed");
        assert!(buffer.plain_text().contains("typed"));
    }

    #[test]
    fn clearing_empties_the_buffer() {
        let mut buffer = OutputBuffer::new();
        buffer.push(SegmentKind::Stdout, "hello");
        buffer.clear();
        assert_eq!(buffer.plain_text(), "");
        assert!(!buffer.truncated);
    }
}
