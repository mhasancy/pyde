//! The dialogs.

use egui::{RichText, Ui};

use pyde_core::theme::Mode;

use crate::app::PyDeApp;
use crate::style;

/// The dialog that is open.
#[derive(Clone, Debug)]
pub enum Dialog {
    None,
    Settings,
    Packages,
    Interpreter,
    Help,
    About,
    Unsaved { index: usize },
    GoToLine,
    Find,
}

/// Draw the dialog that is open.
pub fn draw(ctx: &egui::Context, app: &mut PyDeApp) {
    match app.dialog.clone() {
        Dialog::None => {}
        Dialog::Settings => settings(ctx, app),
        Dialog::Packages => packages(ctx, app),
        Dialog::Interpreter => interpreter(ctx, app),
        Dialog::Help => help(ctx, app),
        Dialog::About => about(ctx, app),
        Dialog::Unsaved { index } => unsaved(ctx, app, index),
        Dialog::GoToLine => go_to_line(ctx, app),
        Dialog::Find => find(ctx, app),
    }
}

/// A window with a title and a close button.
///
/// It answers whether the window is still open, so the caller can close the
/// dialog afterwards.
fn window(ctx: &egui::Context, title: &str, size: egui::Vec2, add: impl FnOnce(&mut Ui)) -> bool {
    let mut open = true;
    egui::Window::new(title)
        .collapsible(false)
        .resizable(true)
        .default_width(size.x)
        .default_height(size.y)
        .open(&mut open)
        .show(ctx, |ui| {
            add(ui);
        });
    open
}

/// The settings.
fn settings(ctx: &egui::Context, app: &mut PyDeApp) {
    let open = window(ctx, "Settings", egui::emath::vec2(520.0, 460.0), |ui| {
        let palette = app.palette.clone();

        ui.label(RichText::new("Appearance").size(14.0));
        ui.separator();
        ui.horizontal(|ui| {
            ui.label("Mode");
            for mode in [Mode::Light, Mode::Dark, Mode::System] {
                let selected = app.theme.mode == mode;
                if ui.selectable_label(selected, mode.label()).clicked() {
                    app.theme.mode = mode;
                    app.settings.theme = app.theme.clone();
                }
            }
        });
        ui.horizontal(|ui| {
            ui.label("Interface size");
            for scale in pyde_core::settings::UI_SCALES {
                let selected = app.settings.ui_scale == scale;
                if ui.selectable_label(selected, format!("{scale}%")).clicked() {
                    app.settings.ui_scale = scale;
                }
            }
        });

        ui.add_space(8.0);
        ui.label(RichText::new("Editor").size(14.0));
        ui.separator();
        ui.horizontal(|ui| {
            ui.label("Text size");
            if ui.button("−").clicked() {
                app.settings.font_size = app.settings.font_size.saturating_sub(1).max(11);
            }
            ui.label(format!("{}px", app.settings.font_size));
            if ui.button("+").clicked() {
                app.settings.font_size = (app.settings.font_size + 1).min(28);
            }
        });
        ui.horizontal(|ui| {
            ui.label("Spaces per indent");
            for size in pyde_core::settings::TAB_SIZES {
                let selected = app.settings.tab_size == size;
                if ui.selectable_label(selected, size.to_string()).clicked() {
                    app.settings.tab_size = size;
                }
            }
        });
        let mut live = app.settings.live_check;
        if ui
            .checkbox(&mut live, "Underline mistakes while I type")
            .changed()
        {
            app.settings.live_check = live;
        }

        ui.add_space(8.0);
        ui.label(RichText::new("Python").size(14.0));
        ui.separator();
        ui.horizontal(|ui| {
            ui.label("Path to Python");
            ui.text_edit_singleline(&mut app.settings.python_path);
        });
        ui.label(
            RichText::new(
                "Leave empty to let PyDE find Python. Choose Test and save to apply this change.",
            )
            .size(11.5)
            .color(style::to_color32(palette.muted_foreground)),
        );
        if ui.button("Test and save").clicked() {
            app.python_cache.clear();
            app.find_python();
            match &app.python {
                Some(info) => {
                    app.notice = Some(format!("Works: Python {}. Saved.", info.version));
                    let _ = pyde_core::settings::save(&app.settings);
                }
                None => {
                    app.notice =
                        Some("This path did not work. Check the folder and file name.".to_string());
                }
            }
        }

        ui.add_space(8.0);
        ui.label(RichText::new("Tutor").size(14.0));
        ui.separator();
        ui.label(
            RichText::new(
                "The tutor runs on this computer with Ollama. Your code never leaves the computer.",
            )
            .size(12.0)
            .color(style::to_color32(palette.muted_foreground)),
        );
        if ui.button("Look for local models").clicked() {
            let status = pyde_core::ai::status();
            if status.available && !status.models.is_empty() {
                app.tools = None;
                let models = status.models.clone();
                egui::ComboBox::from_label("Local model")
                    .selected_text(if app.settings.local_model.is_empty() {
                        "Off".to_string()
                    } else {
                        app.settings.local_model.clone()
                    })
                    .show_ui(ui, |ui| {
                        if ui
                            .selectable_label(app.settings.local_model.is_empty(), "Off")
                            .clicked()
                        {
                            app.settings.local_model.clear();
                        }
                        for model in models {
                            if ui
                                .selectable_label(app.settings.local_model == model, &model)
                                .clicked()
                            {
                                app.settings.local_model = model.clone();
                            }
                        }
                    });
            } else {
                app.notice = Some(
                    "No local models found. Install Ollama and download a model, then try again."
                        .to_string(),
                );
            }
        }

        ui.add_space(10.0);
        ui.separator();
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Settings save automatically.")
                    .size(11.5)
                    .color(style::to_color32(palette.muted_foreground)),
            );
            if ui.button("Done").clicked() {
                app.dialog = crate::dialogs::Dialog::None;
            }
        });
    });
    if !open {
        app.dialog = Dialog::None;
    }

    let _ = pyde_core::settings::save(&app.settings);
}

/// The packages that are installed.
fn packages(ctx: &egui::Context, app: &mut PyDeApp) {
    let open = window(
        ctx,
        "Manage Packages",
        egui::emath::vec2(520.0, 440.0),
        |ui| {
            let palette = app.palette.clone();
            ui.label(
                RichText::new("The packages of the interpreter PyDE uses.")
                    .size(12.0)
                    .color(style::to_color32(palette.muted_foreground)),
            );
            ui.horizontal(|ui| {
                ui.label("Install");
                let mut name = String::new();
                ui.text_edit_singleline(&mut name);
                if ui.button("Install").clicked() {
                    let home = std::env::var_os("HOME")
                        .or_else(|| std::env::var_os("USERPROFILE"))
                        .map(std::path::PathBuf::from)
                        .unwrap_or_default();
                    match pyde_core::terminal::pip_change(
                        &app.python_cache,
                        Some(app.settings.python_path.as_str()),
                        "install",
                        &name,
                        &home,
                    ) {
                        Ok(()) => {
                            app.notice = Some(format!("Installing {name} in a terminal window."))
                        }
                        Err(error) => app.notice = Some(error),
                    }
                }
            });
            ui.separator();
            if ui.button("Reload the list").clicked() {
                match pyde_core::python::pip_list(app.python.as_ref().unwrap_or(
                    &pyde_core::python::PythonInfo {
                        executable: String::new(),
                        version: String::new(),
                    },
                )) {
                    Ok(packages) => {
                        app.dialog = crate::dialogs::Dialog::Packages;
                        app.notice = Some(format!("{} packages are installed.", packages.len()));
                    }
                    Err(error) => app.notice = Some(error),
                }
            }
            ui.add_space(6.0);
            if let Some(info) = app.python.clone() {
                match pyde_core::python::pip_list(&info) {
                    Ok(packages) => {
                        if packages.is_empty() {
                            ui.label("No packages are installed.");
                        }
                        egui::ScrollArea::vertical().show(ui, |ui| {
                            for package in packages {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(package.name.clone()).monospace().size(12.5),
                                    );
                                    ui.label(
                                        RichText::new(package.version.clone())
                                            .size(11.5)
                                            .color(style::to_color32(palette.muted_foreground)),
                                    );
                                });
                            }
                        });
                    }
                    Err(error) => {
                        ui.label(RichText::new(error).size(12.0));
                    }
                }
            } else {
                ui.label("No Python was found yet.");
            }
        },
    );
    if !open {
        app.dialog = Dialog::None;
    }
}

/// Choosing the interpreter.
fn interpreter(ctx: &egui::Context, app: &mut PyDeApp) {
    let open = window(
        ctx,
        "Configure Interpreter",
        egui::emath::vec2(520.0, 240.0),
        |ui| {
            let palette = app.palette.clone();
            ui.label(
                RichText::new("PyDE runs your program with this Python.")
                    .size(12.0)
                    .color(style::to_color32(palette.muted_foreground)),
            );
            ui.horizontal(|ui| {
                ui.label("Path");
                ui.text_edit_singleline(&mut app.settings.python_path);
            });
            match &app.python {
                Some(info) => {
                    ui.label(format!("Using Python {}.", info.version));
                }
                None => {
                    ui.label(
                        RichText::new("PyDE will find a Python by itself.")
                            .color(style::to_color32(palette.muted_foreground)),
                    );
                }
            };
            ui.horizontal(|ui| {
                if ui.button("Test and save").clicked() {
                    app.python_cache.clear();
                    app.find_python();
                    match &app.python {
                        Some(info) => {
                            app.notice = Some(format!("Works: Python {}. Saved.", info.version));
                            let _ = pyde_core::settings::save(&app.settings);
                        }
                        None => {
                            app.notice = Some(
                                "This path did not work. Check the folder and file name.".into(),
                            );
                        }
                    }
                }
                if ui.button("Done").clicked() {
                    app.dialog = crate::dialogs::Dialog::None;
                }
            });
        },
    );
    if !open {
        app.dialog = Dialog::None;
    }
}

/// The help.
fn help(ctx: &egui::Context, app: &mut PyDeApp) {
    let open = window(ctx, "PyDE Help", egui::emath::vec2(540.0, 460.0), |ui| {
        let palette = app.palette.clone();
        let heading = |ui: &mut Ui, text: &str| {
            ui.add_space(6.0);
            ui.label(RichText::new(text).size(14.0));
        };
        ui.label(
            RichText::new("PyDE is a friendly Python IDE for beginners and students.").size(13.0),
        );
        heading(ui, "Running a program");
        ui.label(
            RichText::new(
                "Press F5, or use the Run button. If the program asks a question, type the \
                           answer in the Output panel and press Enter.",
            )
            .size(12.5),
        );
        heading(ui, "When something goes wrong");
        ui.label(
            RichText::new(
                "The Assistant explains the mistake in plain English and points at the line. It \
                 covers the mistakes beginners make most often.",
            )
            .size(12.5),
        );
        heading(ui, "Stepping through the program");
        ui.label(
            RichText::new(
                "Use Run > Debug Slowly to stop on every line. Then Step Over (F6), Step Into (F7), \
                 Step Out (F8), Run to Line (Ctrl+F8) and Continue (Ctrl+F12).",
            )
            .size(12.5),
        );
        heading(ui, "The Shell");
        ui.label(
            RichText::new(
                "The Shell tab is a Python prompt. It is a separate program from your Run, so it \
                 does not share names with it.",
            )
            .size(12.5),
        );
        heading(ui, "Keyboard shortcuts");
        let shortcuts = [
            ("Run", "F5"),
            ("Debug (nicer / faster)", "Ctrl+F5 / Shift+F5"),
            ("Step over / into / out", "F6 / F7 / F8"),
            ("Run to line / Continue", "Ctrl+F8 / Ctrl+F12"),
            ("Stop", "Ctrl+F2"),
            (
                "New / Open / Save / Save as",
                "Ctrl+N / Ctrl+O / Ctrl+S / Ctrl+Shift+S",
            ),
            ("Go to line", "Ctrl+G"),
            ("Clear the output", "Ctrl+L"),
            ("Bigger / smaller text", "Ctrl+= / Ctrl+-"),
            ("Settings", "Ctrl+,"),
        ];
        egui::Grid::new("shortcuts").num_columns(2).show(ui, |ui| {
            for (name, keys) in shortcuts {
                ui.label(
                    RichText::new(name)
                        .size(12.0)
                        .color(style::to_color32(palette.muted_foreground)),
                );
                ui.label(RichText::new(keys).monospace().size(12.0));
                ui.end_row();
            }
        });
        ui.add_space(8.0);
        if ui.button("Close").clicked() {
            app.dialog = crate::dialogs::Dialog::None;
        }
    });
    if !open {
        app.dialog = Dialog::None;
    }
}

/// The about box.
fn about(ctx: &egui::Context, app: &mut PyDeApp) {
    let open = window(ctx, "About PyDE", egui::emath::vec2(420.0, 240.0), |ui| {
        let palette = app.palette.clone();
        ui.label(RichText::new("PyDE").size(18.0));
        ui.label(
            RichText::new("A fast, friendly Python IDE for beginners and students.").size(12.5),
        );
        ui.add_space(6.0);
        ui.label(
            RichText::new(format!(
                "Version {} — written in Rust.",
                env!("CARGO_PKG_VERSION")
            ))
            .size(12.0)
            .color(style::to_color32(palette.muted_foreground)),
        );
        ui.label(
            RichText::new("Works offline. Your code never leaves the computer.")
                .size(12.0)
                .color(style::to_color32(palette.muted_foreground)),
        );
        ui.add_space(10.0);
        if ui.button("Close").clicked() {
            app.dialog = crate::dialogs::Dialog::None;
        }
    });
    if !open {
        app.dialog = Dialog::None;
    }
}

/// The question shown when a file has unsaved changes.
fn unsaved(ctx: &egui::Context, app: &mut PyDeApp, index: usize) {
    let palette = app.palette.clone();
    let name = app
        .documents
        .get(index)
        .map(|document| document.name.clone())
        .unwrap_or_default();
    let mut open = true;
    egui::Window::new("Unsaved changes")
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .open(&mut open)
        .show(ctx, |ui| {
            ui.label(format!("{name} has changes that are not saved."));
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.button("Save and close").clicked() {
                    if app.save_document(index) {
                        app.documents.remove(index);
                        if app.active >= app.documents.len() {
                            app.active = app.documents.len().saturating_sub(1);
                        }
                        app.save_session();
                    }
                    app.dialog = crate::dialogs::Dialog::None;
                }
                if ui.button("Don't save").clicked() {
                    if let Some(document) = app.documents.get_mut(index) {
                        document.editor.set_text(&document.saved_text.clone());
                    }
                    app.documents.remove(index);
                    if app.active >= app.documents.len() {
                        app.active = app.documents.len().saturating_sub(1);
                    }
                    app.save_session();
                    app.dialog = crate::dialogs::Dialog::None;
                }
                if ui.button("Cancel").clicked() {
                    app.dialog = crate::dialogs::Dialog::None;
                }
            });
        });
    if !open {
        app.dialog = crate::dialogs::Dialog::None;
    }
    let _ = palette;
}

/// Go to a line.
fn go_to_line(ctx: &egui::Context, app: &mut PyDeApp) {
    let mut line = app.cursor.0.to_string();
    let mut open = true;
    egui::Window::new("Go to Line")
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .open(&mut open)
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label("Line");
                ui.text_edit_singleline(&mut line);
                if ui.button("Go").clicked() {
                    let number: u32 = line.trim().parse().unwrap_or(1);
                    if let Some(document) = app.document_mut() {
                        document.editor.wanted_line = Some(number);
                    }
                    app.dialog = crate::dialogs::Dialog::None;
                }
            });
        });
    if !open {
        app.dialog = crate::dialogs::Dialog::None;
    }
}

/// Find and replace.
fn find(ctx: &egui::Context, app: &mut PyDeApp) {
    let mut needle = String::new();
    let mut replacement = String::new();
    let mut open = true;
    egui::Window::new("Find and Replace")
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .open(&mut open)
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label("Find");
                ui.text_edit_singleline(&mut needle);
            });
            ui.horizontal(|ui| {
                ui.label("Replace with");
                ui.text_edit_singleline(&mut replacement);
            });
            ui.horizontal(|ui| {
                if ui.button("Replace all").clicked() {
                    if let Some(document) = app.document_mut() {
                        let text = document.editor.text();
                        if !needle.is_empty() {
                            let replaced = text.replace(&needle, &replacement);
                            document.editor.set_text(&replaced);
                        }
                    }
                    app.dialog = crate::dialogs::Dialog::None;
                }
                if ui.button("Close").clicked() {
                    app.dialog = crate::dialogs::Dialog::None;
                }
            });
        });
    if !open {
        app.dialog = crate::dialogs::Dialog::None;
    }
}

/// Send the source to the printer.
pub fn print_source(app: &mut PyDeApp) {
    let Some(document) = app.document() else {
        return;
    };
    let text = document.editor.text();
    let temp = std::env::temp_dir().join(format!("pyde-print-{}.txt", std::process::id()));
    if let Err(error) = std::fs::write(&temp, &text) {
        app.notice = Some(format!(
            "The file could not be prepared for printing: {error}"
        ));
        return;
    }
    #[cfg(windows)]
    let result = std::process::Command::new("cmd")
        .args(["/C", "notepad", "/p", &temp.display().to_string()])
        .spawn();
    #[cfg(not(windows))]
    let result = std::process::Command::new("lp").arg(&temp).spawn();
    if result.is_err() {
        app.notice = Some("No printer program was found on this computer.".into());
    }
}
