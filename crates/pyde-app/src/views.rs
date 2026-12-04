//! The dock of views.
//!
//! The same views the original had, plus the TODO list, which was written but
//! never reachable.

use std::path::PathBuf;

use egui::{RichText, Sense, Stroke, Ui};

use pyde_core::analysis::Check;
use pyde_core::files;
use pyde_core::report::ValueInfo;

use crate::app::{PyDeApp, file_name};
use crate::style;

/// The views the dock can show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewId {
    Assistant,
    Birdseye,
    Files,
    Heap,
    Inspector,
    Notes,
    Outline,
    Tree,
    Stack,
    Exception,
    Variables,
    Arguments,
    Plotter,
    Todo,
}

impl ViewId {
    /// Every view, in the order the rail shows them.
    pub fn all() -> [ViewId; 14] {
        [
            ViewId::Assistant,
            ViewId::Birdseye,
            ViewId::Files,
            ViewId::Heap,
            ViewId::Inspector,
            ViewId::Notes,
            ViewId::Outline,
            ViewId::Tree,
            ViewId::Stack,
            ViewId::Exception,
            ViewId::Variables,
            ViewId::Arguments,
            ViewId::Plotter,
            ViewId::Todo,
        ]
    }

    /// The name of the view.
    pub fn label(self) -> &'static str {
        match self {
            ViewId::Assistant => "Assistant",
            ViewId::Birdseye => "Bird's eye trace",
            ViewId::Files => "Files",
            ViewId::Heap => "Heap",
            ViewId::Inspector => "Object inspector",
            ViewId::Notes => "Notes",
            ViewId::Outline => "Outline",
            ViewId::Tree => "Program tree",
            ViewId::Stack => "Stack",
            ViewId::Exception => "Exception",
            ViewId::Variables => "Variables",
            ViewId::Arguments => "Program arguments",
            ViewId::Plotter => "Plotter",
            ViewId::Todo => "TODO",
        }
    }

    /// The letter shown on the button.
    pub fn mark(self) -> &'static str {
        match self {
            ViewId::Assistant => "A",
            ViewId::Birdseye => "B",
            ViewId::Files => "F",
            ViewId::Heap => "H",
            ViewId::Inspector => "I",
            ViewId::Notes => "N",
            ViewId::Outline => "O",
            ViewId::Tree => "T",
            ViewId::Stack => "S",
            ViewId::Exception => "E",
            ViewId::Variables => "V",
            ViewId::Arguments => "G",
            ViewId::Plotter => "P",
            ViewId::Todo => "D",
        }
    }
}

/// The dock of views.
pub struct Views {
    /// The views that are open.
    pub open: Vec<ViewId>,
    /// The one that is showing.
    pub active: Option<ViewId>,
    /// The folder the Files view is showing.
    pub folder: Option<PathBuf>,
    /// The value the Object inspector is showing.
    pub inspected: Option<ValueInfo>,
    /// The note for the program.
    pub note: String,
}

impl Default for Views {
    fn default() -> Self {
        Self::new()
    }
}

impl Views {
    /// A new dock with the Assistant showing.
    pub fn new() -> Self {
        Self {
            open: vec![ViewId::Assistant],
            active: Some(ViewId::Assistant),
            folder: None,
            inspected: None,
            note: String::new(),
        }
    }

    /// Show a view, and open it if it was closed.
    pub fn activate(&mut self, id: ViewId) {
        if !self.open.contains(&id) {
            self.open.push(id);
        }
        self.active = Some(id);
    }

    /// Open or close a view.
    pub fn toggle(&mut self, id: ViewId) {
        if self.open.contains(&id) {
            self.open.retain(|open| *open != id);
            if self.active == Some(id) {
                self.active = self.open.first().copied();
            }
        } else {
            self.open.push(id);
            self.active = Some(id);
        }
    }

    /// Is this view open?
    pub fn is_open(&self, id: ViewId) -> bool {
        self.open.contains(&id)
    }
}

/// Draw the dock: a rail of buttons and the view that is showing.
pub fn dock(ui: &mut Ui, app: &mut PyDeApp) {
    ui.horizontal(|ui| {
        ui.allocate_ui_with_layout(
            egui::vec2(34.0, ui.available_height()),
            egui::Layout::top_down(egui::Align::Center),
            |ui| rail_content(ui, app),
        );
        ui.allocate_ui_with_layout(
            egui::vec2(ui.available_width(), ui.available_height()),
            egui::Layout::top_down(egui::Align::Min),
            |ui| view_content(ui, app),
        );
    });
}

/// The rail of view buttons.
fn rail_content(ui: &mut Ui, app: &mut PyDeApp) {
    let palette = app.palette.clone();
    for id in ViewId::all() {
        if !app.views.is_open(id) {
            continue;
        }
        let active = app.views.active == Some(id);
        let response = crate::app::round_button(ui, id.mark(), active, &palette);
        if response.clicked() {
            app.views.active = Some(id);
        }
        response.on_hover_text(id.label());
    }
}

/// The view that is showing.
fn view_content(ui: &mut Ui, app: &mut PyDeApp) {
    let Some(id) = app.views.active else {
        hint(ui, "Open a view from the View menu.");
        return;
    };
    let palette = app.palette.clone();
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(id.label())
                .color(style::to_color32(palette.primary))
                .size(14.0),
        );
    });
    crate::app::separator(ui, &palette);
    match id {
        ViewId::Assistant => assistant(ui, app),
        ViewId::Birdseye => birdseye(ui, app),
        ViewId::Files => files_view(ui, app),
        ViewId::Heap => values(ui, app, true),
        ViewId::Inspector => inspector(ui, app),
        ViewId::Notes => notes(ui, app),
        ViewId::Outline => outline(ui, app),
        ViewId::Tree => tree(ui, app),
        ViewId::Stack => stack(ui, app),
        ViewId::Exception => exception(ui, app),
        ViewId::Variables => values(ui, app, false),
        ViewId::Arguments => arguments(ui, app),
        ViewId::Plotter => plotter(ui, app),
        ViewId::Todo => todo(ui, app),
    }
}

/// The quiet note shown when there is nothing yet.
pub fn hint(ui: &mut Ui, text: &str) {
    let visuals = ui.visuals();
    let colour = visuals
        .weak_text_color
        .or(visuals.override_text_color)
        .unwrap_or(egui::Color32::GRAY);
    ui.label(RichText::new(text).color(colour));
}

/// The explanation of the last crash.
fn assistant(ui: &mut Ui, app: &mut PyDeApp) {
    let palette = app.palette.clone();
    if app.python_problem.is_some() {
        ui.label(
            RichText::new("Python was not found.")
                .color(style::to_color32(palette.destructive))
                .size(13.0),
        );
        ui.label("Install Python 3.10 or newer, then choose it in Run > Configure interpreter.");
        return;
    }
    let Some(explanation) = app.explanation() else {
        match app.script.state {
            crate::app::RunState::Idle => {
                hint(
                    ui,
                    "Run a program. If it stops with an error, the explanation appears here.",
                );
            }
            crate::app::RunState::Running => {
                hint(ui, "The program is running.");
            }
            crate::app::RunState::Starting => hint(ui, "The program is starting."),
            crate::app::RunState::Finished => {
                hint(ui, "The program finished without any problem.");
            }
            crate::app::RunState::Failed => {
                hint(
                    ui,
                    "The program stopped, but there is no report to explain.",
                );
            }
            crate::app::RunState::Stopped => hint(ui, "The program was stopped."),
        }
        return;
    };
    ui.label(
        RichText::new(explanation.error_type.clone())
            .color(style::to_color32(palette.destructive))
            .size(13.0),
    );
    if let Some(line) = explanation.line {
        ui.label(RichText::new(format!("Line {line}")).size(12.0));
    }
    ui.add_space(4.0);
    ui.add(
        egui::Label::new(
            RichText::new(explanation.title.clone())
                .color(style::to_color32(palette.foreground))
                .size(15.0),
        )
        .wrap(),
    );
    ui.add(egui::Label::new(RichText::new(explanation.summary.clone()).size(12.5)).wrap());
    if !explanation.steps.is_empty() {
        ui.add_space(6.0);
        ui.label(RichText::new("How to fix it").size(13.0));
        for (index, step) in explanation.steps.iter().enumerate() {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!("{}.", index + 1))
                        .color(style::to_color32(palette.primary)),
                );
                ui.add(egui::Label::new(RichText::new(step.clone()).size(12.5)).wrap());
            });
        }
    }
    if let Some(example) = &explanation.example {
        ui.add_space(6.0);
        ui.label(RichText::new("Example").size(13.0));
        ui.label(
            RichText::new("Instead of")
                .size(11.5)
                .color(style::to_color32(palette.muted_foreground)),
        );
        ui.add(
            egui::Label::new(
                RichText::new(example.wrong.clone())
                    .monospace()
                    .size(12.0)
                    .color(style::to_color32(palette.destructive)),
            )
            .wrap(),
        );
        ui.label(
            RichText::new("Write")
                .size(11.5)
                .color(style::to_color32(palette.muted_foreground)),
        );
        ui.add(
            egui::Label::new(
                RichText::new(example.right.clone())
                    .monospace()
                    .size(12.0)
                    .color(style::to_color32(palette.success)),
            )
            .wrap(),
        );
    }
    let values: Vec<ValueInfo> = app
        .script
        .report
        .as_ref()
        .map(|report| report.values.clone())
        .unwrap_or_default();
    if !values.is_empty() {
        ui.add_space(6.0);
        ui.label(RichText::new("Values on that line").size(13.0));
        egui::Grid::new("assistant_values")
            .num_columns(3)
            .striped(true)
            .show(ui, |ui| {
                ui.label(RichText::new("name").size(11.5));
                ui.label(RichText::new("value").size(11.5));
                ui.label(RichText::new("type").size(11.5));
                ui.end_row();
                for value in &values {
                    ui.label(RichText::new(value.name.clone()).monospace().size(12.0));
                    ui.label(RichText::new(value.repr.clone()).monospace().size(12.0));
                    ui.label(RichText::new(value.type_name.clone()).size(12.0));
                    ui.end_row();
                }
            });
    }
    if let Some(link) = &explanation.learn_more {
        ui.add_space(6.0);
        ui.label(
            RichText::new(format!("{} ↗", link.label))
                .color(style::to_color32(palette.primary))
                .size(12.5),
        );
    }
}

/// The bird's-eye trace.
fn birdseye(ui: &mut Ui, app: &mut PyDeApp) {
    let palette = app.palette.clone();
    let Some(trace) = app.script.trace.clone() else {
        hint(
            ui,
            "Run the program with \"Record values on every line\" to see this.",
        );
        return;
    };
    if trace.skipped {
        ui.label(
            RichText::new(
                "The trace stopped recording after 500 lines; the rest of the program ran normally.",
            )
            .size(12.0),
        );
    }
    let source = app.ran_code.clone().unwrap_or_default();
    let lines: Vec<&str> = source.lines().collect();
    for record in &trace.lines {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(record.line.to_string())
                    .monospace()
                    .size(11.5)
                    .color(style::to_color32(palette.muted_foreground)),
            );
            let text = lines
                .get(record.line as usize - 1)
                .copied()
                .unwrap_or("")
                .trim();
            ui.label(RichText::new(text.to_string()).monospace().size(12.0));
            for value in &record.values {
                ui.label(
                    RichText::new(format!("{} = {}", value.name, value.repr))
                        .monospace()
                        .size(11.0)
                        .color(style::to_color32(palette.primary)),
                );
            }
        });
    }
}

/// The folder browser.
fn files_view(ui: &mut Ui, app: &mut PyDeApp) {
    let start = app
        .document()
        .and_then(|document| document.path.clone())
        .map(|path| files::parent_of(&path))
        .or_else(|| app.views.folder.clone())
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_default());
    let folder = app.views.folder.clone().unwrap_or(start);
    ui.horizontal(|ui| {
        if ui.button("↑ Up one folder").clicked()
            && let Some(parent) = folder.parent()
        {
            app.views.folder = Some(parent.to_path_buf());
        }
        let name = folder
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| folder.display().to_string());
        ui.label(RichText::new(format!("…/{name}")).size(12.0));
    });
    ui.add_space(4.0);
    let entries = match files::list_dir(&folder) {
        Ok(entries) => entries,
        Err(error) => {
            ui.label(RichText::new(error).size(12.0));
            return;
        }
    };
    if entries.is_empty() {
        hint(ui, "The folder is empty.");
        return;
    }
    let mut shown = 0;
    for entry in entries.iter().take(500) {
        shown += 1;
        let label = if entry.is_dir {
            format!("📁 {}", entry.name)
        } else {
            format!("📄 {}", entry.name)
        };
        let response =
            ui.add(egui::Label::new(RichText::new(label).size(12.5)).sense(Sense::click()));
        if response.clicked() {
            if entry.is_dir {
                app.views.folder = Some(folder.join(&entry.name));
            } else if entry.name.ends_with(".py") || entry.name.ends_with(".pyw") {
                app.open_file(folder.join(&entry.name));
            } else {
                app.notice = Some(format!("`{}` is not a Python file.", entry.name));
            }
        }
    }
    if entries.len() > shown {
        ui.label(
            RichText::new(format!(
                "… and {} more not shown. Open a folder inside it to keep browsing.",
                entries.len() - shown
            ))
            .size(11.5),
        );
    }
}

/// The variables, with or without the details of the heap.
fn values(ui: &mut Ui, app: &mut PyDeApp, detailed: bool) {
    let palette = app.palette.clone();
    let values = match &app.script.pause {
        Some(pyde_core::runner::DebugEvent::Paused { locals, .. }) => locals.clone(),
        _ => app
            .script
            .variables
            .as_ref()
            .map(|snapshot| snapshot.variables.clone())
            .unwrap_or_default(),
    };
    if values.is_empty() {
        hint(
            ui,
            "Run a program and its top-level names appear here when it ends. Stop breaks before \
             the values are gathered.",
        );
        return;
    }
    for value in &values {
        ui.horizontal(|ui| {
            let response = ui.add(
                egui::Label::new(
                    RichText::new(value.name.clone())
                        .monospace()
                        .size(12.5)
                        .color(style::to_color32(palette.primary)),
                )
                .sense(Sense::click()),
            );
            if response.clicked() {
                app.views.inspected = Some(value.clone());
                app.views.activate(ViewId::Inspector);
            }
            ui.label(RichText::new(value.repr.clone()).monospace().size(12.5));
            if detailed {
                ui.label(
                    RichText::new(value.type_name.clone())
                        .size(11.0)
                        .color(style::to_color32(palette.muted_foreground)),
                );
                if let Some(length) = value.length {
                    ui.label(
                        RichText::new(format!("length {length}"))
                            .size(11.0)
                            .color(style::to_color32(palette.muted_foreground)),
                    );
                }
                if let Some(keys) = &value.keys {
                    ui.label(
                        RichText::new(keys.join(", "))
                            .monospace()
                            .size(11.0)
                            .color(style::to_color32(palette.muted_foreground)),
                    );
                }
            }
        });
    }
}

/// The object inspector.
fn inspector(ui: &mut Ui, app: &mut PyDeApp) {
    let palette = app.palette.clone();
    let Some(value) = app.views.inspected.clone() else {
        hint(
            ui,
            "Click a value in the Variables or Heap view to see it here.",
        );
        return;
    };
    ui.label(
        RichText::new(value.name.clone())
            .monospace()
            .size(13.0)
            .color(style::to_color32(palette.primary)),
    );
    ui.label(
        RichText::new(value.type_name.clone())
            .size(12.0)
            .color(style::to_color32(palette.muted_foreground)),
    );
    ui.label(RichText::new(value.repr.clone()).monospace().size(12.5));
    if let Some(length) = value.length {
        ui.label(format!(
            "Holds {length} item{}.",
            if length == 1 { "" } else { "s" }
        ));
    }
    if let Some(keys) = &value.keys
        && !keys.is_empty()
    {
        ui.label(format!("First {} keys:", keys.len()));
        for key in keys {
            ui.label(RichText::new(key.clone()).monospace().size(12.0));
        }
    }
    if ui.button("Close").clicked() {
        app.views.inspected = None;
    }
}

/// The note about the program.
fn notes(ui: &mut Ui, app: &mut PyDeApp) {
    let palette = app.palette.clone();
    let path = app
        .document()
        .and_then(|document| document.path.clone())
        .map(|path| {
            let mut name = path.display().to_string();
            name.push_str(".pyde-notes");
            PathBuf::from(name)
        });
    let mut text = app.views.note.clone();
    let response = ui.add(
        egui::TextEdit::multiline(&mut text)
            .hint_text("What should future-you remember about this program?")
            .desired_width(f32::INFINITY),
    );
    if response.changed() {
        app.views.note = text;
    }
    ui.horizontal(|ui| match &path {
        Some(path) => {
            ui.label(
                RichText::new(path.display().to_string())
                    .size(11.0)
                    .color(style::to_color32(palette.muted_foreground)),
            );
            if ui.button("Save note").clicked() {
                match std::fs::write(path, &app.views.note) {
                    Ok(()) => app.notice = Some("The note is saved.".into()),
                    Err(error) => app.notice = Some(error.to_string()),
                }
            }
        }
        None => {
            ui.label(
                RichText::new("Save the file first to keep a note with it.")
                    .size(11.0)
                    .color(style::to_color32(palette.muted_foreground)),
            );
        }
    });
}

/// The definitions in the file.
fn outline(ui: &mut Ui, app: &mut PyDeApp) {
    let palette = app.palette.clone();
    let check = current_check(app);
    if check.outline.is_empty() {
        hint(
            ui,
            "No def or class in this file yet. Add one and it appears here.",
        );
        return;
    }
    for item in &check.outline {
        ui.horizontal(|ui| {
            ui.add_space(item.depth as f32 * 14.0);
            ui.label(
                RichText::new(if item.is_class { "class" } else { "def" })
                    .size(10.5)
                    .color(style::to_color32(palette.muted_foreground)),
            );
            ui.label(
                RichText::new(item.name.clone())
                    .monospace()
                    .size(12.5)
                    .color(style::to_color32(if item.is_class {
                        palette.color("yellow")
                    } else {
                        palette.color("blue")
                    })),
            );
            ui.label(
                RichText::new(item.line.to_string())
                    .monospace()
                    .size(11.0)
                    .color(style::to_color32(palette.muted_foreground)),
            );
        });
    }
}

/// The statements of the file, as a tree.
fn tree(ui: &mut Ui, app: &mut PyDeApp) {
    let palette = app.palette.clone();
    let check = current_check(app);
    if check.tree.is_empty() {
        hint(ui, "Write a line of code and the tree grows here.");
        return;
    }
    tree_rows(ui, &check.tree, 0, &palette);
}

/// The rows of the program tree.
fn tree_rows(
    ui: &mut Ui,
    nodes: &[pyde_core::syntax::TreeNode],
    depth: u32,
    palette: &pyde_core::theme::Palette,
) {
    for node in nodes {
        ui.horizontal(|ui| {
            ui.add_space(depth as f32 * 14.0);
            ui.label(
                RichText::new(node.label.clone())
                    .size(10.5)
                    .color(style::to_color32(palette.muted_foreground)),
            );
            ui.label(RichText::new(node.code.clone()).monospace().size(12.0));
        });
        tree_rows(ui, &node.children, depth + 1, palette);
    }
}

/// The call stack.
fn stack(ui: &mut Ui, app: &mut PyDeApp) {
    let palette = app.palette.clone();
    let frames = match &app.script.pause {
        Some(pyde_core::runner::DebugEvent::Paused { frames, .. }) => frames.clone(),
        _ => app
            .script
            .report
            .as_ref()
            .map(|report| report.frames.clone())
            .unwrap_or_default(),
    };
    if frames.is_empty() {
        hint(
            ui,
            "When a program crashes, this shows the calls it was inside.",
        );
        return;
    }
    for frame in &frames {
        let colour = if frame.is_user {
            style::to_color32(palette.foreground)
        } else {
            style::to_color32(palette.muted_foreground)
        };
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!(
                    "{}:{}",
                    file_name(&PathBuf::from(&frame.file)),
                    frame.line
                ))
                .monospace()
                .size(11.5)
                .color(colour),
            );
            ui.label(
                RichText::new(frame.function.clone())
                    .monospace()
                    .size(11.5)
                    .color(colour),
            );
            if let Some(code) = &frame.code {
                ui.label(
                    RichText::new(code.clone())
                        .monospace()
                        .size(11.5)
                        .color(colour),
                );
            }
        });
    }
    ui.label(
        RichText::new("Faded rows are inside Python itself, not your file.")
            .size(11.0)
            .color(style::to_color32(palette.muted_foreground)),
    );
}

/// The exception that stopped the program.
fn exception(ui: &mut Ui, app: &mut PyDeApp) {
    let palette = app.palette.clone();
    let Some(report) = app.script.report.clone() else {
        hint(
            ui,
            "No error yet. When a program crashes, the problem lands here.",
        );
        return;
    };
    ui.label(
        RichText::new(report.error_type.clone())
            .monospace()
            .size(13.0)
            .color(style::to_color32(palette.destructive)),
    );
    ui.label(RichText::new(report.message.clone()).monospace().size(12.0));
    if let Some(line) = report.line {
        ui.label(format!("Line {line} of {}", report.file));
    }
}

/// The words the program receives.
fn arguments(ui: &mut Ui, app: &mut PyDeApp) {
    let palette = app.palette.clone();
    ui.label(
        RichText::new("The words arrive in the program as sys.argv.")
            .size(12.0)
            .color(style::to_color32(palette.muted_foreground)),
    );
    let mut text = app.args_line.clone();
    let response = ui.add(
        egui::TextEdit::singleline(&mut text)
            .hint_text("5 --fast \"my file.txt\"")
            .desired_width(f32::INFINITY),
    );
    if response.changed() {
        app.args_line = text;
    }
    if ui.button("Run with these words").clicked() {
        app.run(None);
    }
}

/// The plot of the numbers the program left behind.
fn plotter(ui: &mut Ui, app: &mut PyDeApp) {
    let palette = app.palette.clone();
    if app.history_values.is_empty() {
        hint(
            ui,
            "Run a program whose top-level numbers change, and each run adds a point.",
        );
        return;
    }
    let names: Vec<String> = app
        .history_values
        .last()
        .map(|values| {
            values
                .iter()
                .filter(|value| is_number(value))
                .map(|value| value.name.clone())
                .collect()
        })
        .unwrap_or_default();
    for name in names {
        let points: Vec<f32> = app
            .history_values
            .iter()
            .map(|values| {
                values
                    .iter()
                    .find(|value| value.name == name)
                    .and_then(|value| value.repr.trim().parse::<f32>().ok())
                    .unwrap_or(f32::NAN)
            })
            .filter(|value| value.is_finite())
            .collect();
        if points.len() < 2 {
            continue;
        }
        ui.label(
            RichText::new(format!("{name} — runs 1–{}", points.len()))
                .monospace()
                .size(12.0),
        );
        let (rect, _) =
            ui.allocate_exact_size(egui::vec2(ui.available_width(), 44.0), Sense::hover());
        let painter = ui.painter();
        let lowest = points.iter().cloned().fold(f32::INFINITY, f32::min);
        let highest = points.iter().cloned().fold(f32::NEG_INFINITY, f32::max);
        let span = (highest - lowest).max(1.0);
        let step = if points.len() > 1 {
            rect.width() / (points.len() - 1) as f32
        } else {
            0.0
        };
        let path: Vec<egui::Pos2> = points
            .iter()
            .enumerate()
            .map(|(index, value)| {
                egui::Pos2::new(
                    rect.left() + index as f32 * step,
                    rect.bottom() - (value - lowest) / span * (rect.height() - 6.0) - 3.0,
                )
            })
            .collect();
        if path.len() > 1 {
            painter.line_segment(
                [path[0], path[path.len() - 1]],
                Stroke::new(1.5, style::to_color32(palette.primary)),
            );
            for (index, point) in path.iter().enumerate() {
                if index + 1 < path.len() {
                    painter.line_segment(
                        [*point, path[index + 1]],
                        Stroke::new(1.5, style::to_color32(palette.primary)),
                    );
                }
            }
        }
    }
}

/// The TODO notes in the file.
fn todo(ui: &mut Ui, app: &mut PyDeApp) {
    let palette = app.palette.clone();
    let check = current_check(app);
    if check.todos.is_empty() {
        hint(ui, "Write TODO or FIXME in a comment and it appears here.");
        return;
    }
    for item in &check.todos {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(item.line.to_string())
                    .monospace()
                    .size(11.5)
                    .color(style::to_color32(palette.muted_foreground)),
            );
            ui.label(RichText::new(item.text.clone()).size(12.5));
        });
    }
}

/// Is this value a plain number?
fn is_number(value: &ValueInfo) -> bool {
    value.type_name == "int" || value.type_name == "float"
}

/// The check of the file that is showing.
fn current_check(app: &PyDeApp) -> Check {
    let Some(document) = app.document() else {
        return Check::default();
    };
    pyde_core::analysis::check(&document.editor.text())
}
