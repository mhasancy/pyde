//! What a program printed, kept line by line for the Output and Shell panels.
//!
//! Text arrives in pieces of any size, so a line can be split across pieces
//! and a piece can hold many lines. The log keeps whole lines, each made of
//! spans that remember where their text came from, so the panel can colour
//! an answer the learner typed differently from what the program printed.

use std::collections::VecDeque;

/// The most lines kept. Older lines are let go, so an endless loop of
/// `print` never slows the window down.
pub const MAX_LINES: usize = 5_000;

/// The longest line kept in one piece. A longer line is broken, because one
/// enormous line is slow to lay out and impossible to read anyway.
pub const MAX_LINE_BYTES: usize = 4_000;

/// Where a piece of text came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// What the program printed.
    Out,
    /// What the program wrote as an error.
    Err,
    /// What the learner typed as an answer.
    Answer,
    /// A note from PyDE itself, such as "Finished in 0.05 s".
    Note,
}

/// A run of text of one kind.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Span {
    pub kind: Kind,
    pub text: String,
}

/// One line, without its line break.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Line {
    pub spans: Vec<Span>,
}

impl Line {
    /// The text of the line, without its kinds.
    pub fn text(&self) -> String {
        self.spans.iter().map(|span| span.text.as_str()).collect()
    }

    fn len(&self) -> usize {
        self.spans.iter().map(|span| span.text.len()).sum()
    }

    fn push(&mut self, kind: Kind, text: &str) {
        if text.is_empty() {
            return;
        }
        match self.spans.last_mut() {
            Some(last) if last.kind == kind => last.text.push_str(text),
            _ => self.spans.push(Span {
                kind,
                text: text.to_string(),
            }),
        }
    }
}

/// The lines of one panel.
#[derive(Debug)]
pub struct OutputLog {
    lines: VecDeque<Line>,
    /// Whether the last line has ended, so new text starts a new line.
    ended: bool,
    /// A carriage return was the last thing seen. If a line feed follows, the
    /// two are one line break (Windows); otherwise the line starts over, the
    /// way a progress counter redraws itself.
    pending_return: bool,
    /// Lines let go from the front since the panel last caught up.
    dropped: usize,
    /// The first line that changed since the panel last caught up.
    changed_from: Option<usize>,
}

impl Default for OutputLog {
    fn default() -> Self {
        Self {
            lines: VecDeque::new(),
            ended: true,
            pending_return: false,
            dropped: 0,
            changed_from: None,
        }
    }
}

/// What changed since the panel last drew the log.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Changes {
    /// Lines let go from the front.
    pub dropped: usize,
    /// The first line that changed, counted after the dropped lines are gone.
    /// Every line from here to the end must be drawn again.
    pub from: Option<usize>,
}

impl OutputLog {
    pub fn len(&self) -> usize {
        self.lines.len()
    }

    pub fn is_empty(&self) -> bool {
        self.lines.is_empty()
    }

    pub fn line(&self, index: usize) -> Option<&Line> {
        self.lines.get(index)
    }

    /// Every line's text, joined with line breaks.
    pub fn text(&self) -> String {
        self.lines
            .iter()
            .map(Line::text)
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Whether the last line has not ended yet, so what comes next, an
    /// answer included, goes on the same line.
    pub fn has_open_line(&self) -> bool {
        !self.ended && !self.lines.is_empty()
    }

    /// Whether the program's last words are a line it has not ended, as
    /// `input("Your name? ")` leaves its question: the sign that it waits
    /// for an answer.
    pub fn ends_with_question(&self) -> bool {
        !self.ended
            && !self.pending_return
            && self.lines.back().is_some_and(|line| {
                line.spans
                    .last()
                    .is_some_and(|span| span.kind == Kind::Out && !span.text.trim().is_empty())
            })
    }

    /// Empties the log.
    pub fn clear(&mut self) {
        let had = self.lines.len();
        *self = Self {
            dropped: self.dropped + had,
            ..Self::default()
        };
    }

    /// Adds text of one kind.
    pub fn push(&mut self, kind: Kind, text: &str) {
        let mut rest = text;
        if self.pending_return && !rest.is_empty() {
            self.pending_return = false;
            if let Some(after) = rest.strip_prefix('\n') {
                self.end_line();
                rest = after;
            } else {
                self.restart_line();
            }
        }
        while !rest.is_empty() {
            let stop = rest.find(['\n', '\r']).unwrap_or(rest.len());
            self.append(kind, &rest[..stop]);
            match rest[stop..].chars().next() {
                Some('\n') => {
                    self.end_line();
                    rest = &rest[stop + 1..];
                }
                Some('\r') => {
                    let after = &rest[stop + 1..];
                    if let Some(after) = after.strip_prefix('\n') {
                        self.end_line();
                        rest = after;
                    } else if after.is_empty() {
                        self.pending_return = true;
                        rest = after;
                    } else {
                        self.restart_line();
                        rest = after;
                    }
                }
                _ => rest = "",
            }
        }
        self.trim();
    }

    /// Adds a note from PyDE on a line of its own.
    pub fn note(&mut self, text: &str) {
        self.pending_return = false;
        if !self.ended {
            self.end_line();
        }
        self.push(Kind::Note, text);
        self.end_line();
    }

    /// Takes what changed since the last call, for the panel to draw.
    pub fn take_changes(&mut self) -> Changes {
        Changes {
            dropped: std::mem::take(&mut self.dropped),
            from: self.changed_from.take(),
        }
    }

    fn mark_changed(&mut self, index: usize) {
        self.changed_from = Some(self.changed_from.map_or(index, |from| from.min(index)));
    }

    /// The line new text goes on, started if the last one has ended.
    fn open_line(&mut self) -> usize {
        if self.ended || self.lines.is_empty() {
            self.lines.push_back(Line::default());
            self.ended = false;
        }
        let index = self.lines.len() - 1;
        self.mark_changed(index);
        index
    }

    fn append(&mut self, kind: Kind, mut text: &str) {
        while !text.is_empty() {
            let index = self.open_line();
            let room = MAX_LINE_BYTES.saturating_sub(self.lines[index].len());
            if room == 0 {
                self.end_line();
                continue;
            }
            let mut cut = room.min(text.len());
            while !text.is_char_boundary(cut) {
                cut -= 1;
            }
            if cut == 0 {
                // Not even one character fits; it goes on the next line.
                self.end_line();
                continue;
            }
            self.lines[index].push(kind, &text[..cut]);
            text = &text[cut..];
        }
    }

    fn end_line(&mut self) {
        self.open_line();
        self.ended = true;
    }

    fn restart_line(&mut self) {
        let index = self.open_line();
        self.lines[index] = Line::default();
    }

    fn trim(&mut self) {
        let extra = self.lines.len().saturating_sub(MAX_LINES);
        if extra == 0 {
            return;
        }
        self.lines.drain(..extra);
        self.dropped += extra;
        self.changed_from = self.changed_from.map(|from| from.saturating_sub(extra));
    }
}

/// The past answers typed into one panel, for Up and Down.
#[derive(Debug, Default)]
pub struct History {
    entries: Vec<String>,
    /// Where Up and Down have got to; `None` is the line being typed.
    position: Option<usize>,
}

impl History {
    /// The most answers remembered.
    pub const MAX: usize = 200;

    /// Remembers an answer, unless it is empty or the same as the last one.
    pub fn add(&mut self, entry: &str) {
        self.position = None;
        if entry.trim().is_empty() || self.entries.last().is_some_and(|last| last == entry) {
            return;
        }
        self.entries.push(entry.to_string());
        if self.entries.len() > Self::MAX {
            self.entries.remove(0);
        }
    }

    /// The answer before the one shown, if there is one.
    pub fn older(&mut self) -> Option<&str> {
        let next = match self.position {
            None => self.entries.len().checked_sub(1)?,
            Some(0) => 0,
            Some(position) => position - 1,
        };
        self.position = Some(next);
        self.entries.get(next).map(String::as_str)
    }

    /// The answer after the one shown, or `Some("")` past the newest.
    pub fn newer(&mut self) -> Option<&str> {
        let position = self.position?;
        if position + 1 >= self.entries.len() {
            self.position = None;
            return Some("");
        }
        self.position = Some(position + 1);
        self.entries.get(position + 1).map(String::as_str)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(log: &OutputLog) -> Vec<String> {
        (0..log.len())
            .map(|index| log.line(index).unwrap().text())
            .collect()
    }

    #[test]
    fn pieces_join_into_lines() {
        let mut log = OutputLog::default();
        log.push(Kind::Out, "Hel");
        log.push(Kind::Out, "lo\nWor");
        log.push(Kind::Out, "ld\n");
        assert_eq!(texts(&log), ["Hello", "World"]);
    }

    #[test]
    fn an_unended_line_reads_as_a_question() {
        let mut log = OutputLog::default();
        assert!(!log.ends_with_question());
        log.push(Kind::Out, "Working...\n");
        assert!(!log.ends_with_question());
        log.push(Kind::Out, "Your name? ");
        assert!(log.ends_with_question());
        log.push(Kind::Answer, "Ada\n");
        assert!(!log.ends_with_question());
        // An error the program prints is not a question.
        log.push(Kind::Err, "Traceback");
        assert!(!log.ends_with_question());
    }

    /// The answer field goes after an open line, or on a line of its own.
    #[test]
    fn a_line_is_open_until_it_ends() {
        let mut log = OutputLog::default();
        assert!(!log.has_open_line(), "empty");
        log.push(Kind::Out, "Hello\n");
        assert!(!log.has_open_line(), "ended");
        log.push(Kind::Out, ">>> ");
        assert!(log.has_open_line(), "a prompt");
        log.push(Kind::Answer, "1 + 1\n");
        assert!(!log.has_open_line(), "answered");
        log.note("Finished.");
        assert!(!log.has_open_line(), "a note ends its line");
    }

    #[test]
    fn an_answer_sits_on_the_line_of_its_question() {
        let mut log = OutputLog::default();
        log.push(Kind::Out, "How old are you? ");
        log.push(Kind::Answer, "13\n");
        log.push(Kind::Out, "Next year you will be 14\n");
        assert_eq!(
            texts(&log),
            ["How old are you? 13", "Next year you will be 14"]
        );
        let spans = &log.line(0).unwrap().spans;
        assert_eq!(spans[1].kind, Kind::Answer);
    }

    #[test]
    fn windows_line_breaks_are_one_break_even_when_split() {
        let mut log = OutputLog::default();
        log.push(Kind::Out, "a\r");
        log.push(Kind::Out, "\nb\r\nc\r\n");
        assert_eq!(texts(&log), ["a", "b", "c"]);
    }

    #[test]
    fn a_carriage_return_redraws_the_line() {
        let mut log = OutputLog::default();
        log.push(Kind::Out, "10%\r20%\r");
        log.push(Kind::Out, "done\n");
        assert_eq!(texts(&log), ["done"]);
    }

    #[test]
    fn a_note_starts_its_own_line() {
        let mut log = OutputLog::default();
        log.push(Kind::Out, "no line break");
        log.note("Finished in 0.1 s");
        log.push(Kind::Out, "after");
        assert_eq!(texts(&log), ["no line break", "Finished in 0.1 s", "after"]);
    }

    #[test]
    fn old_lines_are_let_go_and_reported() {
        let mut log = OutputLog::default();
        log.take_changes();
        for n in 0..MAX_LINES + 10 {
            log.push(Kind::Out, &format!("{n}\n"));
        }
        assert_eq!(log.len(), MAX_LINES);
        assert_eq!(log.line(0).unwrap().text(), "10");
        let changes = log.take_changes();
        assert_eq!(changes.dropped, 10);
        assert_eq!(changes.from, Some(0));
        assert_eq!(log.take_changes(), Changes::default());
    }

    #[test]
    fn changes_start_at_the_open_line() {
        let mut log = OutputLog::default();
        log.push(Kind::Out, "one\ntw");
        log.take_changes();
        log.push(Kind::Out, "o\nthree\n");
        assert_eq!(log.take_changes().from, Some(1));
    }

    #[test]
    fn a_very_long_line_is_broken() {
        let mut log = OutputLog::default();
        log.push(Kind::Out, &"é".repeat(MAX_LINE_BYTES));
        assert_eq!(log.len(), 2);
        assert!(log.line(0).unwrap().text().len() <= MAX_LINE_BYTES);
    }

    #[test]
    fn clearing_reports_every_line_gone() {
        let mut log = OutputLog::default();
        log.push(Kind::Out, "a\nb\n");
        log.take_changes();
        log.clear();
        assert!(log.is_empty());
        assert_eq!(log.take_changes().dropped, 2);
    }

    #[test]
    fn history_walks_back_and_forth() {
        let mut history = History::default();
        history.add("first");
        history.add("second");
        history.add("second");
        history.add("  ");
        assert_eq!(history.older(), Some("second"));
        assert_eq!(history.older(), Some("first"));
        assert_eq!(history.older(), Some("first"));
        assert_eq!(history.newer(), Some("second"));
        assert_eq!(history.newer(), Some(""));
        assert_eq!(history.newer(), None);
    }
}
