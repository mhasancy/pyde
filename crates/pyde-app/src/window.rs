//! Drawing the window.
//!
//! The whole layout lives here: the menu bar, the file tabs, the editor, the
//! output panel and the dock of views.

use egui::{Align2, Key, Modifiers, RichText, Sense, Stroke, Ui, Vec2};

use pyde_core::runner::DebugMode;

use crate::app::{self, Bottom, PyDeApp, RunState};
use crate::output::SegmentKind;
use crate::views::ViewId;
use crate::{clipboard, dialogs, editor, menus, style, views};

impl PyDeApp {
    /// Draw the whole window.
    pub fn draw(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        // The colours first, so nothing is painted in the wrong theme.
        let dark = self.palette.flavor.dark;
        style::apply(&ctx, ui, &self.palette, dark);
        let scale = style::ui_scale(self.settings.ui_scale);
        ctx.set_zoom_factor(scale);

        // In system mode the palette follows the computer's setting.
        if self.theme.mode == pyde_core::theme::Mode::System {
            let system = app::dark_by_default();
            if system != self.system_dark {
                self.system_dark = system;
                self.palette = app::build_palette(&self.theme, system);
            }
        }

        let any = self.drain_events();
        self.global_keys(&ctx);
        self.handle_answer_box(&ctx);
        // The live check, a moment after the last change.
        if self.last_check.elapsed() >= std::time::Duration::from_millis(700) {
            self.last_check = std::time::Instant::now();
            self.run_check();
        }

        let chrome = self.palette.chrome;
        egui::containers::Panel::top("menu")
            .frame(style::panel_frame(&self.palette, chrome))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    menus::menu_bar(ui, self);
                });
            });

        egui::containers::Panel::top("tabs")
            .frame(style::panel_frame(&self.palette, chrome))
            .show(ui, |ui| {
                self.tab_strip(ui);
            });

        // The bar with the step buttons, shown while the debugger waits.
        if self.script.pause.is_some() {
            egui::containers::Panel::top("debug")
                .frame(style::panel_frame(&self.palette, chrome))
                .show(ui, |ui| {
                    self.debug_bar(ui);
                });
        }

        egui::containers::Panel::bottom("status")
            .frame(style::panel_frame(&self.palette, chrome))
            .show(ui, |ui| {
                self.status_bar(ui);
            });

        if self.swapped {
            egui::containers::Panel::bottom("views")
                .resizable(true)
                .default_size(260.0)
                .min_size(120.0)
                .frame(style::panel_frame(&self.palette, self.palette.background))
                .show(ui, |ui| {
                    views::dock(ui, self);
                });
            egui::containers::Panel::right("output")
                .resizable(true)
                .default_size(420.0)
                .min_size(260.0)
                .frame(style::panel_frame(&self.palette, self.palette.background))
                .show(ui, |ui| {
                    self.output_panel(ui);
                });
        } else {
            egui::containers::Panel::bottom("output")
                .resizable(true)
                .default_size(260.0)
                .min_size(90.0)
                .frame(style::panel_frame(&self.palette, self.palette.background))
                .show(ui, |ui| {
                    self.output_panel(ui);
                });
            egui::containers::Panel::right("views")
                .resizable(true)
                .default_size(300.0)
                .min_size(200.0)
                .frame(style::panel_frame(&self.palette, self.palette.background))
                .show(ui, |ui| {
                    views::dock(ui, self);
                });
        }

        egui::containers::CentralPanel::default().show(ui, |ui| {
            self.editor_panel(ui);
        });

        dialogs::draw(&ctx, self);
        self.show_notice(&ctx);

        // The window only paints itself when something asks it to. A program
        // that is running keeps sending output, so the window has to keep
        // asking for a new picture.
        if self.script.state.busy() || self.shell.state.busy() || any {
            ctx.request_repaint();
        }

        if self.wants_close {
            self.wants_close = false;
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    /// The strip of open files.
    fn tab_strip(&mut self, ui: &mut Ui) {
        let palette = self.palette.clone();
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            let count = self.documents.len();
            for index in 0..count {
                let selected = index == self.active;
                let name = self.documents[index].name.clone();
                let dirty = self.documents[index].dirty();
                let (rect, response) = ui.allocate_exact_size(
                    Vec2::new((name.chars().count().max(6) as f32 * 7.2) + 34.0, 26.0),
                    Sense::click(),
                );
                let fill = if selected {
                    style::to_color32(palette.background)
                } else if response.hovered() {
                    style::to_color32(palette.muted)
                } else {
                    style::to_color32(palette.chrome)
                };
                ui.painter().rect_filled(rect, 6.0, fill);
                if selected {
                    ui.painter().rect_stroke(
                        rect,
                        6.0,
                        Stroke::new(1.0, style::to_color32(palette.border)),
                        egui::StrokeKind::Middle,
                    );
                }
                let painter = ui.painter();
                painter.text(
                    egui::Pos2::new(rect.left() + 8.0, rect.center().y),
                    Align2::LEFT_CENTER,
                    name,
                    egui::FontId::proportional(12.5),
                    style::to_color32(palette.foreground),
                );
                if dirty {
                    painter.circle_filled(
                        egui::Pos2::new(rect.right() - 20.0, rect.center().y),
                        2.5,
                        style::to_color32(palette.primary),
                    );
                }
                if selected {
                    let close = egui::Rect::from_center_size(
                        egui::Pos2::new(rect.right() - 10.0, rect.center().y),
                        Vec2::new(14.0, 14.0),
                    );
                    let close_response =
                        ui.interact(close, ui.scope_id().with(("close", index)), Sense::click());
                    painter.text(
                        close.center(),
                        Align2::CENTER_CENTER,
                        "×",
                        egui::FontId::proportional(14.0),
                        style::to_color32(palette.muted_foreground),
                    );
                    if close_response.clicked() {
                        self.close_document(index);
                    }
                }
                if response.clicked() {
                    if self.active != index {
                        self.active = index;
                    }
                    if let Some(document) = self.documents.get_mut(index) {
                        document.editor.want_focus = true;
                    }
                }
            }
        });
    }

    /// The area with the code.
    fn editor_panel(&mut self, ui: &mut Ui) {
        let palette = self.palette.clone();
        let theme = style::editor_theme(&palette);
        if self.documents.is_empty() {
            ui.vertical_centered(|ui| {
                ui.add_space(60.0);
                ui.label("No files are open");
                ui.horizontal(|ui| {
                    if ui.button("New file").clicked() {
                        self.new_file();
                    }
                    if ui.button("Open file…").clicked() {
                        self.open_file_dialog();
                    }
                });
            });
            return;
        }
        let index = self.active.min(self.documents.len() - 1);
        let mut editor =
            std::mem::replace(&mut self.documents[index].editor, editor::Editor::new(""));
        let result = editor.ui(ui, &theme, false);
        self.documents[index].editor = editor;
        self.editor_focus = self.documents[index].editor.active;
        self.cursor = (result.line, result.column);
        if result.changed {
            self.checked_text.clear();
            self.last_check = std::time::Instant::now();
        }
        if let Some(text) = result.copy {
            clipboard::set(&text);
        }
    }

    /// The bar with the step buttons, shown while the debugger waits.
    fn debug_bar(&mut self, ui: &mut Ui) {
        let Some(pause) = self.script.pause.clone() else {
            return;
        };
        let palette = self.palette.clone();
        let pyde_core::runner::DebugEvent::Paused { line, frames, .. } = &pause else {
            return;
        };
        let line = *line;
        let where_ = frames
            .first()
            .map(|frame| {
                format!(
                    "{}:{}",
                    crate::app::file_name(&std::path::PathBuf::from(&frame.file)),
                    frame.line
                )
            })
            .unwrap_or_default();
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!("Paused at line {line}"))
                    .size(12.0)
                    .color(style::to_color32(palette.primary)),
            );
            if !where_.is_empty() {
                ui.label(
                    RichText::new(where_)
                        .monospace()
                        .size(11.5)
                        .color(style::to_color32(palette.muted_foreground)),
                );
            }
            ui.separator();
            if ui.button("Step over").clicked() {
                self.debug_command("over", None);
            }
            if ui.button("Step into").clicked() {
                self.debug_command("into", None);
            }
            if ui.button("Step out").clicked() {
                self.debug_command("out", None);
            }
            if ui.button("Run to line").clicked() {
                let target = self.cursor.0 as u64;
                self.debug_command("run_to", Some(target));
            }
            if ui.button("Continue").clicked() {
                self.debug_command("resume", None);
            }
        });
    }

    /// The output and the shell.
    fn output_panel(&mut self, ui: &mut Ui) {
        let palette = self.palette.clone();
        ui.horizontal(|ui| {
            let shell = self.bottom == Bottom::Shell;
            if ui
                .selectable_label(!shell, "Output")
                .on_hover_text("The output of your program")
                .clicked()
            {
                self.bottom = Bottom::Output;
                // The answer box takes the keyboard from the code.
                if let Some(document) = self.document_mut() {
                    document.editor.active = false;
                }
            }
            if ui
                .selectable_label(shell, "Shell")
                .on_hover_text("A Python prompt")
                .clicked()
            {
                self.bottom = Bottom::Shell;
                if let Some(document) = self.document_mut() {
                    document.editor.active = false;
                }
                if self.shell.id.is_none() {
                    self.start_shell();
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("Clear").clicked() {
                    self.active_runner().output.clear();
                }
                if shell {
                    if self.shell.state.busy() {
                        if ui.button("Stop shell").clicked() {
                            self.stop_shell();
                        }
                    } else if ui.button("Restart shell").clicked() {
                        self.shell.id = None;
                        self.start_shell();
                    }
                }
            });
        });
        app::separator(ui, &palette);

        let busy = match self.bottom {
            Bottom::Shell => self.shell.state.busy(),
            Bottom::Output => self.script.state.busy(),
        };

        egui::ScrollArea::vertical()
            .id_salt("output")
            .auto_shrink([false, false])
            .stick_to_bottom(true)
            .show(ui, |ui| {
                let segments = self.active_runner().output.segments.clone();
                if segments.is_empty() && !busy {
                    let hint = if self.bottom == Bottom::Shell {
                        "Choose Restart shell to start Python and try a command."
                    } else {
                        "Press F5 or Run to start your program. Its output appears here, and you \
                         type your answers right in it."
                    };
                    let visuals = ui.visuals();
                    let colour = visuals
                        .weak_text_color
                        .or(visuals.override_text_color)
                        .unwrap_or(egui::Color32::GRAY);
                    ui.label(RichText::new(hint).color(colour).size(12.0));
                }
                for segment in &segments {
                    let colour = match segment.kind {
                        SegmentKind::Stdout => style::to_color32(palette.foreground),
                        SegmentKind::Stderr => style::to_color32(palette.destructive),
                        SegmentKind::System => style::to_color32(palette.warning),
                        SegmentKind::Input => style::to_color32(palette.success),
                    };
                    let text = RichText::new(segment.text.clone())
                        .monospace()
                        .size(self.settings.font_size as f32)
                        .color(colour);
                    ui.add(egui::Label::new(text).selectable(true));
                }
                if busy && self.bottom == Bottom::Output && self.script.pause.is_none() {
                    let text = self.script_input.text.clone();
                    self.draw_answer_box(ui, &palette, &text);
                }
                if busy && self.bottom == Bottom::Shell {
                    let text = self.shell_input.text.clone();
                    self.draw_answer_box(ui, &palette, &text);
                }
            });
    }

    /// The box where the learner types an answer for the program.
    fn draw_answer_box(&mut self, ui: &mut Ui, palette: &pyde_core::theme::Palette, text: &str) {
        let height = self.settings.font_size as f32 + 12.0;
        let (rect, _) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), height), Sense::hover());
        let background = style::to_color32(palette.control);
        ui.painter().rect_filled(rect, 5.0, background);
        let focused = !self.editor_focus;
        if focused {
            ui.painter().rect_stroke(
                rect,
                5.0,
                Stroke::new(1.0, style::to_color32(palette.primary)),
                egui::StrokeKind::Middle,
            );
        }
        let font = egui::FontId::monospace(self.settings.font_size as f32);
        let y = rect.center().y;
        let x = rect.left() + 6.0;
        if text.is_empty() {
            ui.painter().text(
                egui::Pos2::new(x, y),
                Align2::LEFT_CENTER,
                "type your answer, then press Enter",
                font.clone(),
                style::to_color32(palette.muted_foreground),
            );
        } else {
            ui.painter().text(
                egui::Pos2::new(x, y),
                Align2::LEFT_CENTER,
                text,
                font.clone(),
                style::to_color32(palette.success),
            );
        }
        if focused {
            let width = ui.ctx().fonts_mut(|fonts| fonts.glyph_width(&font, 'M'))
                * text.chars().count() as f32;
            ui.painter().rect_filled(
                egui::Rect::from_min_max(
                    egui::Pos2::new(x + width + 1.0, rect.top() + 4.0),
                    egui::Pos2::new(x + width + 2.5, rect.bottom() - 4.0),
                ),
                0.0,
                style::to_color32(palette.primary),
            );
        }
    }

    /// The bar at the bottom of the window.
    fn status_bar(&mut self, ui: &mut Ui) {
        let palette = self.palette.clone();
        let state = self.script.state;
        let dot = match state {
            RunState::Idle => palette.muted_foreground,
            RunState::Starting | RunState::Running => palette.success,
            RunState::Finished => palette.success,
            RunState::Failed => palette.destructive,
            RunState::Stopped => palette.warning,
        };
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(state.label())
                    .size(11.5)
                    .color(style::to_color32(dot)),
            );
            match &self.python {
                Some(info) => {
                    ui.label(
                        RichText::new(format!("Python {}", info.version))
                            .size(11.5)
                            .color(style::to_color32(palette.muted_foreground)),
                    );
                }
                None => {
                    ui.label(
                        RichText::new("Python not found")
                            .size(11.5)
                            .color(style::to_color32(palette.destructive)),
                    );
                }
            }
            if let Some(document) = self.document()
                && let Some(path) = &document.path
            {
                ui.label(
                    RichText::new(path.display().to_string())
                        .size(11.5)
                        .color(style::to_color32(palette.muted_foreground)),
                );
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    RichText::new(format!("{}px", self.settings.font_size))
                        .size(11.5)
                        .color(style::to_color32(palette.muted_foreground)),
                );
                ui.label(
                    RichText::new(format!("Spaces: {}", self.settings.tab_size))
                        .size(11.5)
                        .color(style::to_color32(palette.muted_foreground)),
                );
                ui.label(
                    RichText::new(format!("{}:{}", self.cursor.0, self.cursor.1))
                        .size(11.5)
                        .color(style::to_color32(palette.muted_foreground)),
                );
            });
        });
    }

    /// The answer box takes the keyboard while the program waits, unless the
    /// learner is typing in the code.
    fn handle_answer_box(&mut self, ctx: &egui::Context) {
        if self.editor_focus {
            return;
        }
        let events = ctx.input(|input| input.events.clone());
        if self.bottom == Bottom::Shell {
            if !self.shell.state.busy() {
                return;
            }
            match self.shell_input.handle(&events) {
                crate::output::InputAction::Send => {
                    let line = self.shell_input.take();
                    self.send_shell_line(&line);
                }
                crate::output::InputAction::Close => {
                    if let Some(id) = self.shell.id {
                        let _ = self.runs.close_input(id);
                    }
                }
                crate::output::InputAction::None => {}
            }
            return;
        }
        if !self.script.state.busy() {
            return;
        }
        match self.script_input.handle(&events) {
            crate::output::InputAction::Send => {
                let line = self.script_input.take();
                self.send_line(&line);
            }
            crate::output::InputAction::Close => {
                if let Some(id) = self.script.id {
                    let _ = self.runs.close_input(id);
                }
            }
            crate::output::InputAction::None => {}
        }
    }

    /// The keys that work anywhere in the window.
    fn global_keys(&mut self, ctx: &egui::Context) {
        let command = Modifiers::COMMAND;
        if ctx.input_mut(|input| input.consume_key(Modifiers::NONE, Key::F5)) {
            self.run(None);
        }
        if ctx.input_mut(|input| input.consume_key(command, Key::F5)) {
            self.run(Some(DebugMode::Nice));
        }
        if ctx.input_mut(|input| input.consume_key(Modifiers::SHIFT, Key::F5)) {
            self.run(Some(DebugMode::Fast));
        }
        if ctx.input_mut(|input| input.consume_key(command, Key::F2)) {
            match self.bottom {
                Bottom::Shell => self.stop_shell(),
                Bottom::Output => self.stop(),
            }
        }
        if ctx.input_mut(|input| input.consume_key(Modifiers::NONE, Key::F6)) {
            self.debug_command("over", None);
        }
        if ctx.input_mut(|input| input.consume_key(Modifiers::NONE, Key::F7)) {
            self.debug_command("into", None);
        }
        if ctx.input_mut(|input| input.consume_key(Modifiers::NONE, Key::F8)) {
            self.debug_command("out", None);
        }
        if ctx.input_mut(|input| input.consume_key(command, Key::F8)) {
            let line = self.cursor.0 as u64;
            self.debug_command("run_to", Some(line));
        }
        if ctx.input_mut(|input| input.consume_key(command, Key::F12)) {
            self.debug_command("resume", None);
        }
        if ctx.input_mut(|input| input.consume_key(command, Key::S)) {
            let index = self.active;
            self.save_document(index);
        }
        if ctx.input_mut(|input| input.consume_key(command, Key::N)) {
            self.new_file();
        }
        if ctx.input_mut(|input| input.consume_key(command, Key::O)) {
            self.open_file_dialog();
        }
        if ctx.input_mut(|input| input.consume_key(command, Key::L)) {
            self.active_runner().output.clear();
        }
        if ctx.input_mut(|input| input.consume_key(command, Key::G)) {
            self.dialog = dialogs::Dialog::GoToLine;
        }
        if ctx.input_mut(|input| input.consume_key(command, Key::Comma)) {
            self.dialog = dialogs::Dialog::Settings;
        }
        if ctx.input_mut(|input| input.consume_key(command, Key::Tab)) && !self.documents.is_empty()
        {
            self.active = (self.active + 1) % self.documents.len();
        }
        if ctx.input_mut(|input| input.consume_key(command, Key::Equals)) {
            self.settings.font_size = (self.settings.font_size + 1).min(28);
            for document in &mut self.documents {
                document.editor.font_size = self.settings.font_size as f32;
            }
        }
        if ctx.input_mut(|input| input.consume_key(command, Key::Minus)) {
            self.settings.font_size = self.settings.font_size.saturating_sub(1).max(11);
            for document in &mut self.documents {
                document.editor.font_size = self.settings.font_size as f32;
            }
        }
        if self.views.active.is_some_and(|id| id == ViewId::Variables) {
            let _ = ();
        }
    }

    /// The little message that appears for a moment.
    fn show_notice(&mut self, ctx: &egui::Context) {
        let Some(notice) = self.notice.clone() else {
            return;
        };
        let closed = std::cell::Cell::new(false);
        egui::Window::new("PyDE")
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.label(RichText::new(notice).size(13.0));
                ui.add_space(6.0);
                if ui.button("Close").clicked() {
                    closed.set(true);
                }
            });
        if closed.get() {
            self.notice = None;
        }
    }
}
