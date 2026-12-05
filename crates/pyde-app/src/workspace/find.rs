//! Find and replace in the file on show, with whole words and regular
//! expressions. The matching itself is `pyde_core::search`.

use std::ops::Range;

use gpui_kit::assets::IconName;
use gpui_kit::component::button::Button;
use gpui_kit::component::input::{
    Input, InputEvent, InputState, RangeDecoration, RangeDecorationStyle,
};
use gpui_kit::component::notification::Notification;
use gpui_kit::component::{ActiveTheme as _, Icon, Sizable as _, WindowExt as _, h_flex, v_flex};
use gpui_kit::*;
use pyde_core::search::{self, Search, SearchOptions};

use super::Workspace;
use crate::actions::*;
use crate::components::{LABEL, SMALL, icon_button, u};
use crate::focus::focus_after_command;

/// The find bar's state. Its matches belong to the file on show.
pub(super) struct Find {
    pub open: bool,
    query: Entity<InputState>,
    replacement: Entity<InputState>,
    options: SearchOptions,
    matches: Vec<Range<usize>>,
    current: Option<usize>,
    error: Option<String>,
}

impl Find {
    pub fn new(window: &mut Window, cx: &mut Context<Workspace>) -> (Self, Vec<Subscription>) {
        let query = cx.new(|cx| InputState::new(window, cx).placeholder("Find"));
        let replacement = cx.new(|cx| InputState::new(window, cx).placeholder("Replace with"));
        let events = vec![
            cx.subscribe_in(
                &query,
                window,
                |this, _, event: &InputEvent, window, cx| match event {
                    InputEvent::Change => this.search(true, window, cx),
                    InputEvent::PressEnter { shift: false, .. } => this.find_next(window, cx),
                    InputEvent::PressEnter { shift: true, .. } => this.find_previous(window, cx),
                    _ => {}
                },
            ),
            cx.subscribe_in(
                &replacement,
                window,
                |this, _, event: &InputEvent, window, cx| {
                    if let InputEvent::PressEnter { .. } = event {
                        this.replace_one(window, cx);
                    }
                },
            ),
        ];
        let find = Self {
            open: false,
            query,
            replacement,
            options: SearchOptions::default(),
            matches: Vec::new(),
            current: None,
            error: None,
        };
        (find, events)
    }
}

impl Workspace {
    pub(super) fn find_actions(&self, root: Stateful<Div>, cx: &Context<Self>) -> Stateful<Div> {
        root.on_action(cx.listener(|this, _: &FindReplace, window, cx| this.open_find(window, cx)))
            .on_action(cx.listener(|this, _: &FindNext, window, cx| this.find_next(window, cx)))
            .on_action(
                cx.listener(|this, _: &FindPrevious, window, cx| this.find_previous(window, cx)),
            )
            .on_action(cx.listener(|this, _: &CloseFind, window, cx| this.close_find(window, cx)))
    }

    /// Opens the find bar with the selected text, if it is on one line.
    fn open_find(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let editor = self.active().editor.read(cx);
        let selected = editor.selected_range();
        let text = editor.value();
        let picked = text
            .get(selected)
            .filter(|picked| !picked.is_empty() && !picked.contains('\n'))
            .map(str::to_string);
        self.find.open = true;
        self.page = super::Page::Code;
        self.find.query.update(cx, |query, cx| {
            if let Some(picked) = picked {
                query.set_value(picked, window, cx);
            }
            query.select_all(window, cx);
        });
        let field = self.find.query.read(cx).focus_handle(cx);
        focus_after_command(&field, window, cx);
        self.search(true, window, cx);
        cx.notify();
    }

    fn close_find(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.find.open = false;
        self.find.matches.clear();
        self.find.current = None;
        self.active().highlights.clear(cx);
        self.focus_active(window, cx);
        cx.notify();
    }

    /// Finds every match in the file on show and paints them. With `jump`,
    /// the first match from the cursor is selected.
    pub(super) fn search(&mut self, jump: bool, _: &mut Window, cx: &mut Context<Self>) {
        let query = self.find.query.read(cx).value();
        let editor = self.active().editor.clone();
        let text = editor.read(cx).value();
        self.find.error = None;
        self.find.matches = match Search::new(&query, self.find.options) {
            Ok(Some(search)) => search.find_all(&text),
            Ok(None) => Vec::new(),
            Err(error) => {
                self.find.error = Some(error);
                Vec::new()
            }
        };
        let colour = cx.theme().warning.opacity(0.3);
        let painted = self
            .find
            .matches
            .iter()
            .map(|range| {
                RangeDecoration::new(range.clone())
                    .with_style(RangeDecorationStyle::Fill)
                    .with_color(colour)
            })
            .collect();
        self.active().highlights.set(painted, cx);

        let selected = editor.read(cx).selected_range();
        if jump {
            let found = search::next_match(&self.find.matches, selected.start);
            self.select_match(found, cx);
        } else {
            self.find.current = self.find.matches.iter().position(|m| *m == selected);
        }
        cx.notify();
    }

    fn select_match(&mut self, index: Option<usize>, cx: &mut Context<Self>) {
        self.find.current = index;
        if let Some(range) = index
            .and_then(|index| self.find.matches.get(index))
            .cloned()
        {
            self.active()
                .editor
                .update(cx, |state, cx| state.set_selected_range(range, cx));
        }
        cx.notify();
    }

    fn find_next(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.find.open {
            self.open_find(window, cx);
            return;
        }
        let selected = self.active().editor.read(cx).selected_range();
        // From just after the start of the selection, so a selected match
        // moves on to the next one.
        let from = if selected.is_empty() {
            selected.start
        } else {
            selected.start + 1
        };
        let found = search::next_match(&self.find.matches, from);
        self.select_match(found, cx);
    }

    fn find_previous(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.find.open {
            self.open_find(window, cx);
            return;
        }
        let selected = self.active().editor.read(cx).selected_range();
        let found = search::previous_match(&self.find.matches, selected.start);
        self.select_match(found, cx);
    }

    /// Replaces the selected match and moves on to the next one.
    fn replace_one(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let editor = self.active().editor.clone();
        let selected = editor.read(cx).selected_range();
        let on_match = self.find.matches.contains(&selected);
        if !on_match {
            self.find_next(window, cx);
            return;
        }
        let query = self.find.query.read(cx).value();
        let Ok(Some(search)) = Search::new(&query, self.find.options) else {
            return;
        };
        let with = self.find.replacement.read(cx).value();
        let text = editor.read(cx).value();
        let new_text = search.replacement(&text, selected, &with);
        editor.update(cx, |state, cx| state.replace(new_text, window, cx));
        self.search(true, window, cx);
    }

    /// Fills the "Replace with" field, as typing there would.
    pub fn set_replacement(&mut self, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        let text = text.to_string();
        self.find
            .replacement
            .update(cx, |field, cx| field.set_value(text, window, cx));
    }

    /// Replaces every match in the file on show as one step the learner can
    /// undo.
    pub fn replace_all(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let query = self.find.query.read(cx).value();
        let Ok(Some(search)) = Search::new(&query, self.find.options) else {
            return;
        };
        let with = self.find.replacement.read(cx).value();
        let editor = self.active().editor.clone();
        let text = editor.read(cx).value();
        let (new_text, count) = search.replace_all(&text, &with);
        if count == 0 {
            return;
        }
        editor.update(cx, |state, cx| state.replace_all(new_text, window, cx));
        self.search(false, window, cx);
        let message = match count {
            1 => "Replaced 1 match.".to_string(),
            n => format!("Replaced {n} matches."),
        };
        window.push_notification(Notification::success(message), cx);
    }

    fn toggle_option(
        &mut self,
        change: fn(&mut SearchOptions),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        change(&mut self.find.options);
        self.search(true, window, cx);
    }

    /// What the bar says about the matches.
    fn find_status(&self) -> String {
        if let Some(error) = &self.find.error {
            return error.clone();
        }
        match (self.find.matches.len(), self.find.current) {
            (0, _) => "No results".to_string(),
            (count, Some(current)) => format!("{} of {count}", current + 1),
            (1, None) => "1 match".to_string(),
            (count, None) => format!("{count} matches"),
        }
    }

    pub(super) fn find_bar(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let options = self.find.options;
        let toggle = |id: &'static str,
                      icon: IconName,
                      tip: &'static str,
                      on: bool,
                      change: fn(&mut SearchOptions),
                      cx: &mut Context<Self>| {
            icon_button(id, icon, tip)
                .size(u(24.))
                .toggled(on)
                .on_click(
                    cx.listener(move |this, _, window, cx| this.toggle_option(change, window, cx)),
                )
        };
        let toggles = h_flex()
            .gap(u(2.))
            .child(toggle(
                "find-case",
                IconName::CaseSensitive,
                "Match Case",
                options.case_sensitive,
                |o| o.case_sensitive = !o.case_sensitive,
                cx,
            ))
            .child(toggle(
                "find-word",
                IconName::WholeWord,
                "Match Whole Word",
                options.whole_word,
                |o| o.whole_word = !o.whole_word,
                cx,
            ))
            .child(toggle(
                "find-regex",
                IconName::Regex,
                "Use Regular Expression",
                options.regex,
                |o| o.regex = !o.regex,
                cx,
            ));
        let previous = icon_button("find-previous", IconName::ChevronUp, "Previous Match")
            .on_click(cx.listener(|this, _, window, cx| this.find_previous(window, cx)));
        let next = icon_button("find-next", IconName::ChevronDown, "Next Match")
            .on_click(cx.listener(|this, _, window, cx| this.find_next(window, cx)));
        let close = icon_button("find-close", IconName::X, "Close")
            .on_click(cx.listener(|this, _, window, cx| this.close_find(window, cx)));
        let replace = Button::new("replace-one")
            .small()
            .label("Replace")
            .on_click(cx.listener(|this, _, window, cx| this.replace_one(window, cx)));
        let replace_all = Button::new("replace-all")
            .small()
            .label("Replace All")
            .on_click(cx.listener(|this, _, window, cx| this.replace_all(window, cx)));

        let theme = cx.theme();
        let status_colour = if self.find.error.is_some() {
            theme.danger
        } else {
            theme.muted_foreground
        };
        let field = |input: &Entity<InputState>, icon: IconName, suffix: Option<Div>| {
            let mut field = Input::new(input)
                .aria_label(if suffix.is_some() {
                    "Find"
                } else {
                    "Replace with"
                })
                .small()
                .prefix(
                    Icon::new(icon)
                        .size(u(14.))
                        .text_color(theme.muted_foreground),
                );
            if let Some(suffix) = suffix {
                field = field.suffix(suffix);
            }
            // Both fields share one width that gives way in a narrow window,
            // so the buttons and the close button always stay in reach.
            div()
                .flex_grow(1.)
                .flex_basis(u(210.))
                .min_w_0()
                .max_w(u(360.))
                .child(field)
        };
        v_flex()
            .key_context("FindBar")
            .flex_shrink_0()
            .px(u(8.))
            .py(u(6.))
            .gap(u(6.))
            .bg(theme.tab_bar)
            .border_b_1()
            .border_color(theme.border)
            .child(
                h_flex()
                    .gap(u(6.))
                    .flex_wrap()
                    .items_center()
                    .child(field(&self.find.query, IconName::Search, Some(toggles)))
                    .child(previous.flex_shrink_0())
                    .child(next.flex_shrink_0())
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_size(u(SMALL))
                            .text_color(status_colour)
                            .child(self.find_status()),
                    )
                    .child(close.flex_shrink_0()),
            )
            .child(
                h_flex()
                    .gap(u(6.))
                    .flex_wrap()
                    .items_center()
                    .text_size(u(LABEL))
                    .child(field(&self.find.replacement, IconName::Replace, None))
                    .child(replace.flex_shrink_0())
                    .child(replace_all.flex_shrink_0()),
            )
    }
}
