//! The menu bar.

use egui::{RichText, Ui};

use pyde_core::theme::{ACCENTS, Mode};

use crate::app::{PyDeApp, file_name};
use crate::style;
use crate::views::ViewId;

/// Draw the menu bar and the toolbar.
pub fn menu_bar(ui: &mut Ui, app: &mut PyDeApp) {
    let palette = app.palette.clone();
    egui::MenuBar::new().ui(ui, |ui| {
        ui.menu_button("File", |ui| file_menu(ui, app));
        ui.menu_button("Edit", |ui| edit_menu(ui, app));
        ui.menu_button("View", |ui| view_menu(ui, app));
        ui.menu_button("Run", |ui| run_menu(ui, app));
        ui.menu_button("Tools", |ui| tools_menu(ui, app));
        ui.menu_button("Help", |ui| help_menu(ui, app));
        ui.separator();
        run_button(ui, app);
        ui.separator();
        theme_button(ui, app);
    });
    let _ = palette;
}

/// The Run and Stop button.
fn run_button(ui: &mut Ui, app: &mut PyDeApp) {
    let palette = app.palette.clone();
    let busy = app.busy();
    let label = if busy { "■ Stop" } else { "▶ Run" };
    let response = ui.add(
        egui::Button::new(RichText::new(label).size(12.5))
            .fill(style::to_color32(if busy {
                palette.destructive
            } else {
                palette.primary
            }))
            .stroke(egui::Stroke::NONE)
            .corner_radius(egui::CornerRadius::same(12))
            .min_size(egui::vec2(72.0, 26.0)),
    );
    if response.clicked() {
        if busy {
            app.stop();
        } else {
            app.run(None);
        }
    }
}

/// The button that opens the theme menu.
fn theme_button(ui: &mut Ui, app: &mut PyDeApp) {
    let response =
        ui.add(egui::Button::new(RichText::new("◐").size(15.0)).min_size(egui::vec2(28.0, 26.0)));
    egui::containers::Popup::menu(&response).show(|ui| {
        theme_menu(ui, app);
    });
}

/// The theme menu.
fn theme_menu(ui: &mut Ui, app: &mut PyDeApp) {
    let palette = app.palette.clone();
    ui.label(RichText::new("Mode").size(12.0));
    ui.horizontal(|ui| {
        for mode in [Mode::Light, Mode::Dark, Mode::System] {
            let selected = app.theme.mode == mode;
            if ui.selectable_label(selected, mode.label()).clicked() {
                app.theme.mode = mode;
                app.settings.theme = app.theme.clone();
                let _ = pyde_core::settings::save(&app.settings);
            }
        }
    });
    ui.add_space(4.0);
    let dark = app.palette.flavor.dark;
    let flavors: Vec<(&str, &str)> = pyde_core::theme::FLAVORS
        .iter()
        .filter(|flavor| flavor.dark == dark)
        .map(|flavor| (flavor.id, flavor.label))
        .collect();
    ui.label(RichText::new(if dark { "Dark theme" } else { "Light theme" }).size(12.0));
    for (id, label) in flavors {
        let selected = if dark {
            app.theme.dark == id
        } else {
            app.theme.light == id
        };
        if ui.selectable_label(selected, label).clicked() {
            if dark {
                app.theme.dark = id.to_string();
            } else {
                app.theme.light = id.to_string();
            }
            app.settings.theme = app.theme.clone();
            let _ = pyde_core::settings::save(&app.settings);
        }
    }
    ui.add_space(4.0);
    ui.label(
        RichText::new(format!(
            "Accent — {}",
            pyde_core::theme::accent_label(&app.theme.accent)
        ))
        .size(12.0),
    );
    egui::Grid::new("accents")
        .num_columns(5)
        .spacing([6.0, 6.0])
        .show(ui, |ui| {
            for accent in ACCENTS {
                let colour =
                    style::to_color32(pyde_core::theme::accent_of(app.palette.flavor, accent));
                let selected = app.theme.accent == accent;
                let (rect, response) =
                    ui.allocate_exact_size(egui::emath::vec2(22.0, 22.0), egui::Sense::click());
                ui.painter().circle_filled(rect.center(), 10.0, colour);
                if selected {
                    ui.painter().circle_stroke(
                        rect.center(),
                        11.0,
                        egui::Stroke::new(2.0, style::to_color32(palette.foreground)),
                    );
                }
                if response.clicked() {
                    app.theme.accent = accent.to_string();
                    app.settings.theme = app.theme.clone();
                    let _ = pyde_core::settings::save(&app.settings);
                }
                response.on_hover_text(pyde_core::theme::accent_label(accent));
            }
        });
}

/// The File menu.
fn file_menu(ui: &mut Ui, app: &mut PyDeApp) {
    if ui.button("New File").clicked() {
        app.new_file();
        ui.close();
    }
    if ui.button("Open…").clicked() {
        app.open_file_dialog();
        ui.close();
    }
    ui.add_enabled_ui(!app.recents.is_empty(), |ui| {
        ui.menu_button("Recent Files", |ui| {
            let recents = app.recents.clone();
            for path in recents {
                let name = file_name(&path);
                if ui.button(name).clicked() {
                    app.open_file(path);
                    ui.close();
                }
            }
        });
    });
    ui.separator();
    if ui.button("Close File").clicked() {
        let index = app.active;
        app.close_document(index);
        ui.close();
    }
    if ui.button("Close All Files").clicked() {
        let count = app.documents.len();
        for index in (0..count).rev() {
            app.close_document(index);
        }
        ui.close();
    }
    ui.separator();
    if ui.button("Save").clicked() {
        let index = app.active;
        app.save_document(index);
        ui.close();
    }
    if ui.button("Save As…").clicked() {
        let index = app.active;
        app.save_document_as(index);
        ui.close();
    }
    ui.separator();
    if ui.button("Print…").clicked() {
        crate::dialogs::print_source(app);
        ui.close();
    }
    ui.separator();
    if ui.button("Exit").clicked() {
        app.wants_close = true;
        ui.close();
    }
}

/// The Edit menu.
fn edit_menu(ui: &mut Ui, app: &mut PyDeApp) {
    let palette = app.palette.clone();
    let _ = palette;
    if ui.button("Undo").clicked() {
        if let Some(document) = app.document_mut() {
            document.editor.undo();
        }
        ui.close();
    }
    if ui.button("Redo").clicked() {
        if let Some(document) = app.document_mut() {
            document.editor.redo();
        }
        ui.close();
    }
    ui.separator();
    if ui.button("Select All").clicked() {
        if let Some(document) = app.document_mut() {
            document.editor.select_all();
        }
        ui.close();
    }
    if ui.button("Copy").clicked() {
        if let Some(document) = app.document()
            && let Some(text) = document.editor.selected_text()
        {
            crate::clipboard::set(&text);
        }
        ui.close();
    }
    if ui.button("Paste").clicked() {
        if let Some(text) = crate::clipboard::get()
            && let Some(document) = app.document_mut()
        {
            document.editor.insert(&text);
        }
        ui.close();
    }
    ui.separator();
    if ui.button("Indent Selected Lines").clicked() {
        if let Some(document) = app.document_mut() {
            document.editor.indent();
        }
        ui.close();
    }
    if ui.button("Dedent Selected Lines").clicked() {
        if let Some(document) = app.document_mut() {
            document.editor.dedent();
        }
        ui.close();
    }
    if ui.button("Replace Tabs with Spaces").clicked() {
        if let Some(document) = app.document_mut() {
            let text = document.editor.text().replace('\t', "    ");
            document.editor.set_text(&text);
        }
        ui.close();
    }
    ui.separator();
    if ui.button("Toggle Comment").clicked() {
        if let Some(document) = app.document_mut() {
            document.editor.toggle_comment();
        }
        ui.close();
    }
    ui.separator();
    if ui.button("Go to Line…").clicked() {
        app.dialog = crate::dialogs::Dialog::GoToLine;
        ui.close();
    }
    if ui.button("Find and Replace…").clicked() {
        app.dialog = crate::dialogs::Dialog::Find;
        ui.close();
    }
    ui.separator();
    if ui.button("Clear Shell").clicked() {
        app.active_runner().output.clear();
        ui.close();
    }
}

/// The View menu.
fn view_menu(ui: &mut Ui, app: &mut PyDeApp) {
    for id in ViewId::all() {
        let mut open = app.views.is_open(id);
        if ui.checkbox(&mut open, id.label()).changed() {
            app.views.toggle(id);
        }
    }
    ui.separator();
    let mut output_open = app.output_open;
    if ui.checkbox(&mut output_open, "Output and Shell").changed() {
        app.output_open = output_open;
    }
    let mut swapped = app.swapped;
    if ui
        .checkbox(&mut swapped, "Output on the Right, Views at the Bottom")
        .changed()
    {
        app.swapped = swapped;
    }
    ui.separator();
    if ui.button("Increase Text Size").clicked() {
        app.settings.font_size = (app.settings.font_size + 1).min(28);
        apply_font(app);
        ui.close();
    }
    if ui.button("Decrease Text Size").clicked() {
        app.settings.font_size = app.settings.font_size.saturating_sub(1).max(11);
        apply_font(app);
        ui.close();
    }
    ui.separator();
    if ui.button("Focus Editor").clicked() {
        app.dialog = crate::dialogs::Dialog::None;
        ui.close();
    }
    if ui.button("Focus Shell").clicked() {
        app.output_open = true;
        app.bottom = crate::app::Bottom::Shell;
        ui.close();
    }
}

/// The Run menu.
fn run_menu(ui: &mut Ui, app: &mut PyDeApp) {
    let busy = app.busy();
    ui.add_enabled_ui(!busy, |ui| {
        if ui.button("Run Current Script").clicked() {
            app.run(None);
            ui.close();
        }
        if ui.button("Debug Slowly").clicked() {
            app.run(Some(pyde_core::runner::DebugMode::Nice));
            ui.close();
        }
        if ui.button("Debug Faster").clicked() {
            app.run(Some(pyde_core::runner::DebugMode::Fast));
            ui.close();
        }
        if ui.button("Record Values on Every Line").clicked() {
            app.run(Some(pyde_core::runner::DebugMode::Trace));
            ui.close();
        }
    });
    ui.separator();
    let paused = app.script.pause.is_some();
    ui.add_enabled_ui(paused, |ui| {
        if ui.button("Step Over").clicked() {
            app.debug_command("over", None);
            ui.close();
        }
        if ui.button("Step Into").clicked() {
            app.debug_command("into", None);
            ui.close();
        }
        if ui.button("Step Out").clicked() {
            app.debug_command("out", None);
            ui.close();
        }
        if ui.button("Run to Line").clicked() {
            app.debug_command("run_to", Some(app.cursor.0 as u64));
            ui.close();
        }
        if ui.button("Continue").clicked() {
            app.debug_command("resume", None);
            ui.close();
        }
    });
    ui.separator();
    if ui.button("Send End-of-file").clicked() {
        let id = app.active_runner().id;
        if let Some(id) = id {
            let _ = app.runs.close_input(id);
        }
        ui.close();
    }
    if ui.button("Stop the Program").clicked() {
        app.stop();
        ui.close();
    }
    ui.separator();
    if ui.button("Configure Interpreter…").clicked() {
        app.dialog = crate::dialogs::Dialog::Interpreter;
        ui.close();
    }
}

/// The Tools menu.
fn tools_menu(ui: &mut Ui, app: &mut PyDeApp) {
    if ui.button("Manage Packages…").clicked() {
        app.dialog = crate::dialogs::Dialog::Packages;
        ui.close();
    }
    if ui.button("Open System Shell…").clicked() {
        let home = std::env::var_os("HOME")
            .or_else(|| std::env::var_os("USERPROFILE"))
            .map(std::path::PathBuf::from)
            .unwrap_or_default();
        if let Err(error) = pyde_core::terminal::open_system_terminal(&home) {
            app.notice = Some(error);
        }
        ui.close();
    }
    ui.separator();
    if ui.button("Settings…").clicked() {
        app.dialog = crate::dialogs::Dialog::Settings;
        ui.close();
    }
}

/// The Help menu.
fn help_menu(ui: &mut Ui, app: &mut PyDeApp) {
    if ui.button("PyDE Help").clicked() {
        app.dialog = crate::dialogs::Dialog::Help;
        ui.close();
    }
    ui.separator();
    if ui.button("About PyDE").clicked() {
        app.dialog = crate::dialogs::Dialog::About;
        ui.close();
    }
}

/// Give every open file the new text size.
fn apply_font(app: &mut PyDeApp) {
    let size = app.settings.font_size as f32;
    for document in &mut app.documents {
        document.editor.font_size = size;
    }
    let _ = pyde_core::settings::save(&app.settings);
}
