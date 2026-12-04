//! One text panel below the editor: Output or Shell.
//!
//! A panel is the log of what was printed, drawn as a list that only lays out
//! the lines on screen and follows new lines as they arrive, and a line where
//! the learner types an answer, with the answers typed before a key press away.

use std::cell::RefCell;
use std::rc::Rc;

use gpui_kit::component::ActiveTheme as _;
use gpui_kit::component::input::{InputState, MoveDown, MoveUp};
use gpui_kit::*;

use crate::output::{History, Kind, Line, OutputLog};

/// How many pixels of lines are laid out beyond the visible ones, so
/// scrolling stays smooth.
const OVERDRAW: f32 = 200.;

/// The code font the lines are drawn in. Each line sets it itself: a list
/// lays its lines out apart from the panel, so they do not inherit the
/// panel's text style, and a traceback's `^^^` must sit under the right
/// characters.
#[derive(Clone, Debug, PartialEq)]
pub struct LogFont {
    pub family: SharedString,
    pub size: Pixels,
    pub line_height: Pixels,
}

pub struct Console {
    pub log: Rc<RefCell<OutputLog>>,
    list: ListState,
    /// The font the lines were last measured in.
    measured: RefCell<Option<LogFont>>,
    /// How many lines the list knows about.
    shown: usize,
    pub input: Entity<InputState>,
    pub history: History,
}

impl Console {
    pub fn new(placeholder: &'static str, window: &mut Window, cx: &mut App) -> Self {
        let list = ListState::new(0, ListAlignment::Top, px(OVERDRAW));
        list.set_follow_mode(FollowMode::Tail);
        Self {
            log: Rc::default(),
            list,
            measured: RefCell::new(None),
            shown: 0,
            input: cx.new(|cx| InputState::new(window, cx).placeholder(placeholder)),
            history: History::default(),
        }
    }

    /// Adds text, and tells the list which lines to draw again.
    pub fn push(&mut self, kind: Kind, text: &str) {
        self.log.borrow_mut().push(kind, text);
        self.sync();
    }

    /// Adds a note from PyDE on a line of its own.
    pub fn note(&mut self, text: &str) {
        self.log.borrow_mut().note(text);
        self.sync();
    }

    pub fn clear(&mut self) {
        self.log.borrow_mut().clear();
        self.sync();
        self.list.scroll_to_end();
    }

    pub fn text(&self) -> String {
        self.log.borrow().text()
    }

    /// Brings the list up to date with the log.
    fn sync(&mut self) {
        let (changes, len) = {
            let mut log = self.log.borrow_mut();
            (log.take_changes(), log.len())
        };
        if changes.dropped > 0 {
            let gone = changes.dropped.min(self.shown);
            self.list.splice(0..gone, 0);
            self.shown -= gone;
        }
        let from = changes.from.unwrap_or(len).min(self.shown);
        if from < self.shown || len != self.shown {
            self.list.splice(from..self.shown, len - from);
            self.shown = len;
        }
    }

    /// Shows the answer typed before the one in the input, or after it.
    pub fn recall(&mut self, older: bool, window: &mut Window, cx: &mut App) {
        let entry = if older {
            self.history.older()
        } else {
            self.history.newer()
        };
        if let Some(entry) = entry.map(str::to_string) {
            // A one-line input puts the caret after the recalled text.
            self.input
                .update(cx, |input, cx| input.set_value(entry, window, cx));
        }
    }

    /// Takes the typed answer out of the input and remembers it.
    pub fn take_answer(&mut self, window: &mut Window, cx: &mut App) -> String {
        let answer = self.input.read(cx).value().to_string();
        self.history.add(&answer);
        self.input
            .update(cx, |input, cx| input.set_value("", window, cx));
        answer
    }

    /// Whether the program seems to wait for an answer.
    pub fn asks(&self) -> bool {
        self.log.borrow().ends_with_question()
    }

    /// The lines, drawn in the code font in their colours.
    pub fn log_view(&self, font: LogFont) -> List {
        if needs_remeasure(&mut self.measured.borrow_mut(), &font) {
            self.list.remeasure();
        }
        let log = self.log.clone();
        list(self.list.clone(), move |index, _, cx| {
            let log = log.borrow();
            let line = match log.line(index) {
                Some(line) => line_element(line, cx),
                None => div().into_any_element(),
            };
            div()
                .font_family(font.family.clone())
                .text_size(font.size)
                .line_height(font.line_height)
                .child(line)
                .into_any_element()
        })
    }

    /// Up and Down in the input walk through the answers typed before.
    pub fn history_keys<E: InteractiveElement>(
        element: E,
        on_recall: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> E {
        let on_recall = Rc::new(on_recall);
        let down = on_recall.clone();
        element
            .capture_action(move |_: &MoveUp, window, cx| {
                cx.stop_propagation();
                on_recall(true, window, cx);
            })
            .capture_action(move |_: &MoveDown, window, cx| {
                cx.stop_propagation();
                down(false, window, cx);
            })
    }
}

/// A tab moves the text on to the next multiple of four, as a terminal does.
fn expand_tabs(text: &str, column: &mut usize) -> String {
    let mut out = String::with_capacity(text.len());
    for character in text.chars() {
        if character == '\t' {
            let spaces = 4 - *column % 4;
            out.extend(std::iter::repeat_n(' ', spaces));
            *column += spaces;
        } else {
            out.push(character);
            *column += 1;
        }
    }
    out
}

fn line_element(line: &Line, cx: &App) -> AnyElement {
    let theme = cx.theme();
    let mut text = String::new();
    let mut highlights = Vec::new();
    let mut column = 0;
    for span in &line.spans {
        let start = text.len();
        text.push_str(&expand_tabs(&span.text, &mut column));
        let color = match span.kind {
            Kind::Out => theme.foreground,
            Kind::Err => theme.danger,
            Kind::Answer => theme.success,
            Kind::Note => theme.muted_foreground,
        };
        highlights.push((
            start..text.len(),
            HighlightStyle {
                color: Some(color),
                ..HighlightStyle::default()
            },
        ));
    }
    if text.is_empty() {
        // An empty line still takes up a line.
        text.push(' ');
    }
    div()
        .w_full()
        .child(StyledText::new(text).with_highlights(highlights))
        .into_any_element()
}

/// Remembers `font` and says whether the lines already laid out must be
/// measured again: a new text size changes every line's height. The first
/// font needs nothing, as no line has been measured yet.
fn needs_remeasure(measured: &mut Option<LogFont>, font: &LogFont) -> bool {
    if measured.as_ref() == Some(font) {
        return false;
    }
    let before = measured.replace(font.clone());
    before.is_some()
}

#[cfg(test)]
mod tests {
    use super::*;
    // `gpui_kit::*` brings GPUI's own `test` macro; these are plain tests.
    use core::prelude::v1::test;

    fn font(size: f32) -> LogFont {
        LogFont {
            family: "JetBrains Mono".into(),
            size: px(size),
            line_height: px((size * 1.55).round()),
        }
    }

    #[test]
    fn a_new_text_size_measures_the_lines_again() {
        let mut measured = None;
        assert!(!needs_remeasure(&mut measured, &font(15.)), "first font");
        assert!(!needs_remeasure(&mut measured, &font(15.)), "same font");
        assert!(needs_remeasure(&mut measured, &font(18.)), "bigger text");
        assert_eq!(measured, Some(font(18.)));
    }
}
