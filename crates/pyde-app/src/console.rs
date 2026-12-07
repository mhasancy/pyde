//! One text panel below the editor: Output or Shell.
//!
//! A panel is the log of what was printed, drawn as a list that only lays out
//! the lines on screen and follows new lines as they arrive. The learner
//! types an answer right where the program asked for it, after the question
//! on the same line, as in PyDE 0.3.3 and in a terminal. The answers typed
//! before are a key press away.

use std::cell::RefCell;
use std::rc::Rc;

use gpui_kit::component::input::{Input, InputState, MoveDown, MoveUp};
use gpui_kit::component::{ActiveTheme as _, h_flex};
use gpui_kit::prelude::FluentBuilder as _;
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
    /// Whether the learner can type into this panel now.
    typing: bool,
    /// Whether the list ends with a line of its own for the answer, because
    /// the log's last line has ended. Otherwise the answer goes after it.
    tail: bool,
    /// What a screen reader calls the answer field.
    label: &'static str,
    pub input: Entity<InputState>,
    pub history: History,
}

impl Console {
    pub fn new(label: &'static str, window: &mut Window, cx: &mut App) -> Self {
        let list = ListState::new(0, ListAlignment::Top, px(OVERDRAW));
        list.set_follow_mode(FollowMode::Tail);
        Self {
            log: Rc::default(),
            list,
            measured: RefCell::new(None),
            shown: 0,
            typing: false,
            tail: false,
            label,
            input: cx.new(|cx| InputState::new(window, cx)),
            history: History::default(),
        }
    }

    /// Lets the learner type into the panel, or stops them. The answer
    /// field appears after the last line, or on a line of its own.
    pub fn set_typing(&mut self, typing: bool) {
        if self.typing == typing {
            return;
        }
        self.typing = typing;
        if self.shown > 0 {
            // The last line gains or loses the field, so it is measured again.
            self.list.splice(self.shown - 1..self.shown, 1);
        }
        self.sync();
    }

    /// Whether the learner can type into the panel now.
    pub fn typing(&self) -> bool {
        self.typing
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
        let (changes, len, open) = {
            let mut log = self.log.borrow_mut();
            (log.take_changes(), log.len(), log.has_open_line())
        };
        if changes.dropped > 0 {
            let gone = changes.dropped.min(self.shown);
            self.list.splice(0..gone, 0);
            self.shown -= gone;
        }
        // The answer's own line, when there is one, stays after the lines.
        let from = changes.from.unwrap_or(len).min(self.shown);
        if from < self.shown || len != self.shown {
            self.list.splice(from..self.shown, len - from);
            self.shown = len;
        }
        let tail = self.typing && !open;
        match (self.tail, tail) {
            (false, true) => self.list.splice(self.shown..self.shown, 1),
            (true, false) => self.list.splice(self.shown..self.shown + 1, 0),
            _ => {}
        }
        self.tail = tail;
    }

    /// How many rows the list draws: the lines, and the answer's own line.
    pub fn rows(&self) -> usize {
        self.shown + usize::from(self.tail)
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

    /// The lines, drawn in the code font in their colours, with the answer
    /// field after the last one while the learner can type.
    pub fn log_view(&self, font: LogFont) -> List {
        if needs_remeasure(&mut self.measured.borrow_mut(), &font) {
            self.list.remeasure();
        }
        let log = self.log.clone();
        let field = self.typing.then(|| (self.input.clone(), self.label));
        list(self.list.clone(), move |index, _, cx| {
            let log = log.borrow();
            let last = log.has_open_line().then(|| log.len() - 1);
            let field = field
                .as_ref()
                .filter(|_| last == Some(index) || index >= log.len())
                .map(|(input, label)| answer_field(input, label, &font, cx));
            // Each line is read out on its own, so a screen reader can walk
            // the Shell line by line.
            let spoken = log.line(index).and_then(spoken);
            let row = match (log.line(index), field) {
                (Some(line), Some(field)) => h_flex()
                    .w_full()
                    .items_start()
                    .child(div().min_w_0().child(line_text(line, cx)))
                    .child(field)
                    .into_any_element(),
                (Some(line), None) => line_element(line, cx),
                (None, Some(field)) => field.into_any_element(),
                (None, None) => div().into_any_element(),
            };
            div()
                .id(("shell-line", index))
                .when_some(spoken, |this, text| {
                    this.role(Role::Label)
                        .aria_label(text.clone())
                        .aria_value(text)
                })
                .font_family(font.family.clone())
                .text_size(font.size)
                .line_height(font.line_height)
                .child(row)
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

/// The smallest room left for the answer after a long question, in
/// characters, so the caret never ends up squeezed out of sight.
const ANSWER_MIN_CHARS: f32 = 8.;

/// Where the learner types, right after the question. It has no box, like
/// the rest of the line, and draws the answer as the log will keep it.
fn answer_field(input: &Entity<InputState>, label: &'static str, font: &LogFont, cx: &App) -> Div {
    let theme = cx.theme();
    let field = Input::new(input)
        .appearance(false)
        .aria_label(label)
        .px_0()
        .py_0()
        .font_family(font.family.clone())
        .text_size(font.size)
        .line_height(font.line_height)
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme.success);
    // `Input::h` sizes a many-line field; the style's height sizes this one.
    let field = Styled::h(field, font.line_height);
    div()
        .flex_1()
        .min_w(font.size * ANSWER_MIN_CHARS * 0.6)
        .child(field)
}

fn line_element(line: &Line, cx: &App) -> AnyElement {
    div().w_full().child(line_text(line, cx)).into_any_element()
}

/// What a screen reader says for a line: its words, or nothing for a blank
/// one, which would only be read out as "blank".
fn spoken(line: &Line) -> Option<String> {
    let text: String = line.spans.iter().map(|span| span.text.as_str()).collect();
    (!text.trim().is_empty()).then_some(text)
}

fn line_text(line: &Line, cx: &App) -> StyledText {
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
        // An answer stays as the learner typed it: green and semibold.
        let font_weight = (span.kind == Kind::Answer).then_some(FontWeight::SEMIBOLD);
        highlights.push((
            start..text.len(),
            HighlightStyle {
                color: Some(color),
                font_weight,
                ..HighlightStyle::default()
            },
        ));
    }
    if text.is_empty() {
        // An empty line still takes up a line.
        text.push(' ');
    }
    StyledText::new(text).with_highlights(highlights)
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

    #[test]
    fn a_line_is_read_out_whole_and_a_blank_one_not_at_all() {
        use crate::output::Span;
        let line = Line {
            spans: vec![
                Span {
                    kind: Kind::Out,
                    text: "Your name? ".into(),
                },
                Span {
                    kind: Kind::Answer,
                    text: "Ada".into(),
                },
            ],
        };
        assert_eq!(spoken(&line).as_deref(), Some("Your name? Ada"));
        let blank = Line {
            spans: vec![Span {
                kind: Kind::Out,
                text: "   ".into(),
            }],
        };
        assert_eq!(spoken(&blank), None);
    }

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
