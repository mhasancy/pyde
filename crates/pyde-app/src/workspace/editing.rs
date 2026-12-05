//! The Edit menu's line commands, and Go to Line.

use gpui_kit::component::button::Button;
use gpui_kit::component::input::{Input, InputEvent, InputState, Position, RopeExt as _};
use gpui_kit::component::{ActiveTheme as _, WindowExt as _, v_flex};
use gpui_kit::*;
use pyde_core::edit;

use super::Workspace;
use crate::actions::*;
use crate::components::{BODY, u};
use crate::dialogs;
use crate::focus::after_command;

impl Workspace {
    pub(super) fn edit_actions(&self, root: Stateful<Div>, cx: &Context<Self>) -> Stateful<Div> {
        root.on_action(cx.listener(|this, _: &ToggleComment, window, cx| {
            this.change_lines(edit::toggle_comment, window, cx)
        }))
        .on_action(cx.listener(|this, _: &CommentOut, window, cx| {
            this.change_lines(edit::comment_out, window, cx)
        }))
        .on_action(cx.listener(|this, _: &Uncomment, window, cx| {
            this.change_lines(edit::uncomment, window, cx)
        }))
        .on_action(cx.listener(|this, _: &ReplaceTabs, window, cx| this.replace_tabs(window, cx)))
        .on_action(cx.listener(|_, _: &GoToLine, window, cx| {
            let this = cx.entity().downgrade();
            after_command(window, cx, move |window, cx| {
                this.update(cx, |this, cx| this.go_to_line(window, cx)).ok();
            });
        }))
    }

    /// Changes the whole lines the selection touches as one step the learner
    /// can undo, and keeps them selected.
    fn change_lines(
        &mut self,
        change: fn(&str) -> String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let editor = self.active().editor.clone();
        editor.update(cx, |state, cx| {
            let text = state.value().to_string();
            let span = edit::line_span(&text, state.selected_range());
            let lines = change(&text[span.clone()]);
            if lines == text[span.clone()] {
                return;
            }
            state.set_selected_range(span.clone(), cx);
            state.replace(lines.clone(), window, cx);
            state.set_selected_range(span.start..span.start + lines.len(), cx);
        });
        self.focus_active(window, cx);
    }

    fn replace_tabs(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let tab_size = crate::appearance::settings(cx).tab_size as usize;
        let editor = self.active().editor.clone();
        editor.update(cx, |state, cx| {
            let text = state.value().to_string();
            let spaced = edit::tabs_to_spaces(&text, tab_size);
            if spaced != text {
                let cursor = state.cursor_position();
                state.replace_all(spaced, window, cx);
                state.set_cursor_position(cursor, window, cx);
            }
        });
    }

    /// Asks for a line number and moves the cursor to the start of that line.
    fn go_to_line(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let editor = self.active().editor.clone();
        let lines = editor.read(cx).text().lines_len().max(1);
        let current = editor.read(cx).cursor_position().line + 1;
        let input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(format!("1 to {lines}"))
                .default_value(current.to_string())
        });

        // Moves the cursor when the number is good; says what is wrong when
        // it is not. Returns whether the dialog can close.
        let go = {
            let input = input.clone();
            let editor = editor.clone();
            move |window: &mut Window, cx: &mut App| -> bool {
                let typed = input.read(cx).value();
                match typed.trim().parse::<usize>() {
                    Ok(line) if (1..=lines).contains(&line) => {
                        window.close_dialog(cx);
                        editor.update(cx, |state, cx| {
                            let position = Position::new(line as u32 - 1, 0);
                            state.set_cursor_position(position, window, cx);
                        });
                        true
                    }
                    _ => {
                        let message = format!("Type a line number from 1 to {lines}.");
                        input.update(cx, |state, cx| state.set_placeholder(message, window, cx));
                        input.update(cx, |state, cx| state.set_value("", window, cx));
                        false
                    }
                }
            }
        };

        let go_on_enter = go.clone();
        self.dialog_events = Some(cx.subscribe_in(
            &input,
            window,
            move |_, _, event: &InputEvent, window, cx| {
                if let InputEvent::PressEnter { .. } = event {
                    go_on_enter(window, cx);
                }
            },
        ));

        let shown = input.clone();
        window.open_dialog(cx, move |dialog, window, cx| {
            let go = go.clone();
            dialog
                .title("Go to Line")
                .w(dialogs::width(window, 360.))
                .child(
                    v_flex()
                        .gap(u(8.))
                        .child(
                            div()
                                .text_size(u(BODY))
                                .text_color(cx.theme().muted_foreground)
                                .child(format!("Line number, from 1 to {lines}:")),
                        )
                        .child(Input::new(&shown).aria_label("Line number")),
                )
                .footer(dialogs::button_row(
                    Button::new("go-to-line-ok")
                        .label("Go")
                        .on_click(move |_, window, cx| {
                            go(window, cx);
                        }),
                    Some(
                        Button::new("go-to-line-cancel")
                            .label("Cancel")
                            .on_click(|_, window, cx| window.close_dialog(cx)),
                    ),
                ))
        });
        input.update(cx, |state, cx| {
            state.focus(window, cx);
            state.select_all(window, cx);
        });
    }
}
