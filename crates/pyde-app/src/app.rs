//! The application.
//!
//! The layout follows the original: a menu bar, the file tabs, the editor, the
//! output panel and the dock of views. Everything that can be done is done
//! here, and everything that needs a Python is asked of the Rust core.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use egui::{Sense, Stroke, Ui};

use pyde_core::analysis::{self, CodeProblem};
use pyde_core::files;
use pyde_core::python::{PythonCache, PythonInfo};
use pyde_core::report::{ErrorReport, GlobalsSnapshot, TraceSnapshot};
use pyde_core::runner::{DebugCommand, DebugEvent, DebugMode, RunEvent, RunId, RunRequest, Runs};
use pyde_core::settings::Settings;
use pyde_core::theme::{self, Mode, Palette};

use crate::dialogs::Dialog;
use crate::editor::Editor;
use crate::output::{OutputBuffer, SegmentKind};
use crate::style;
use crate::views::{ViewId, Views};

/// One open file.
pub struct Document {
    pub name: String,
    pub path: Option<PathBuf>,
    /// The text as it was last saved.
    pub saved_text: String,
    pub editor: Editor,
}

impl Document {
    /// Is the file changed since it was saved?
    pub fn dirty(&self) -> bool {
        self.editor.text() != self.saved_text
    }
}

/// What a run is doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunState {
    Idle,
    Starting,
    Running,
    Finished,
    Failed,
    Stopped,
}

impl RunState {
    /// The label the status bar shows.
    pub fn label(self) -> &'static str {
        match self {
            RunState::Idle => "Ready",
            RunState::Starting => "Starting…",
            RunState::Running => "Running",
            RunState::Finished => "Finished",
            RunState::Failed => "Error",
            RunState::Stopped => "Stopped",
        }
    }

    /// Is a program running?
    pub fn busy(self) -> bool {
        matches!(self, RunState::Starting | RunState::Running)
    }
}

/// The state of one runner: the script or the shell.
pub struct Runner {
    pub id: Option<RunId>,
    pub state: RunState,
    pub output: OutputBuffer,
    pub report: Option<ErrorReport>,
    pub variables: Option<GlobalsSnapshot>,
    pub trace: Option<TraceSnapshot>,
    pub pause: Option<DebugEvent>,
    pub duration_ms: u64,
    pub queue: Arc<Mutex<Vec<RunEvent>>>,
    /// The words the learner typed, newest last.
    pub history: Vec<String>,
}

impl Default for Runner {
    fn default() -> Self {
        Self {
            id: None,
            state: RunState::Idle,
            output: OutputBuffer::new(),
            report: None,
            variables: None,
            trace: None,
            pause: None,
            duration_ms: 0,
            queue: Arc::new(Mutex::new(Vec::new())),
            history: Vec::new(),
        }
    }
}

/// The bottom panel: the output of the program, or the shell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bottom {
    Output,
    Shell,
}

/// The application.
pub struct PyDeApp {
    pub settings: Settings,
    pub palette: Palette,
    pub system_dark: bool,
    pub theme: Mode,

    pub documents: Vec<Document>,
    pub active: usize,

    pub runs: Runs,
    pub python_cache: PythonCache,
    pub python: Option<PythonInfo>,
    pub python_problem: Option<String>,
    pub tools: Option<pyde_core::runner::ToolsServer>,

    pub script: Runner,
    /// The box where the learner types an answer.
    pub script_input: crate::output::InputLine,
    /// The box where the learner types to the shell.
    pub shell_input: crate::output::InputLine,
    pub shell: Runner,
    pub bottom: Bottom,
    pub output_open: bool,

    pub views: Views,
    pub swapped: bool,

    pub dialog: Dialog,
    pub notice: Option<String>,
    pub cursor: (u32, u32),
    pub args_line: String,
    pub recents: Vec<PathBuf>,
    /// The text the live check looked at.
    pub checked_text: String,
    /// When the last check ran.
    pub last_check: Instant,
    /// The problems the live check found.
    pub problems: Vec<CodeProblem>,
    /// The line the error is on.
    pub error_line: Option<u32>,
    /// The line the debugger stopped on.
    pub debug_line: Option<u32>,
    /// The source that ran, so the error line is only shown when it still fits.
    pub ran_code: Option<String>,
    pub ran_document: Option<usize>,
    /// The names of the last runs, for the plotter.
    pub history_values: Vec<Vec<pyde_core::report::ValueInfo>>,
    /// True when the code editor has the keyboard focus.
    pub editor_focus: bool,
    pub wants_close: bool,
}

impl Default for PyDeApp {
    fn default() -> Self {
        Self::new()
    }
}

impl PyDeApp {
    /// A new application.
    pub fn new() -> Self {
        let settings = pyde_core::settings::load();
        let system_dark = dark_by_default();
        let theme = settings.theme;
        let palette = build_palette(theme, system_dark);
        let mut app = PyDeApp {
            settings,
            palette,
            system_dark,
            theme,
            documents: Vec::new(),
            active: 0,
            runs: Runs::default(),
            python_cache: PythonCache::default(),
            python: None,
            python_problem: None,
            tools: None,
            script: Runner::default(),
            script_input: crate::output::InputLine::new(),
            shell_input: crate::output::InputLine::new(),
            shell: Runner::default(),
            bottom: Bottom::Output,
            output_open: true,
            views: Views::default(),
            swapped: false,
            dialog: Dialog::None,
            notice: None,
            cursor: (1, 1),
            args_line: String::new(),
            recents: Vec::new(),
            checked_text: String::new(),
            last_check: Instant::now() - Duration::from_secs(10),
            problems: Vec::new(),
            error_line: None,
            debug_line: None,
            ran_code: None,
            ran_document: None,
            history_values: Vec::new(),
            editor_focus: false,
            wants_close: false,
        };
        app.restore();
        app.find_python();
        app
    }

    /// Bring the files back after a restart.
    fn restore(&mut self) {
        let session = pyde_core::session::load();
        let mut documents = Vec::new();
        let mut active = 0usize;
        if let Some(session) = session {
            for stored in session.docs {
                let mut editor = Editor::new(&stored.text);
                editor.font_size = self.settings.font_size as f32;
                editor.tab_size = self.settings.tab_size as usize;
                documents.push(Document {
                    name: stored.name,
                    path: stored.path.map(PathBuf::from),
                    saved_text: stored.saved_text,
                    editor,
                });
            }
            active = session.active_index.min(documents.len().saturating_sub(1));
        }
        if documents.is_empty() {
            let starter = pyde_core::session::starter_session();
            for stored in starter.docs {
                let mut editor = Editor::new(&stored.text);
                editor.font_size = self.settings.font_size as f32;
                editor.tab_size = self.settings.tab_size as usize;
                documents.push(Document {
                    name: stored.name,
                    path: stored.path.map(PathBuf::from),
                    saved_text: stored.saved_text,
                    editor,
                });
            }
            active = 0;
        }
        self.documents = documents;
        self.active = active;
        self.recents = pyde_core::session::load_recents();
    }

    /// The document that is showing.
    pub fn document(&self) -> Option<&Document> {
        self.documents.get(self.active)
    }

    /// The document that is showing.
    pub fn document_mut(&mut self) -> Option<&mut Document> {
        self.documents.get_mut(self.active)
    }

    /// Look for a Python and warm it up.
    pub fn find_python(&mut self) {
        let preferred = self.settings.python_path.clone();
        match self.python_cache.resolve(Some(preferred.as_str())) {
            Ok(info) => {
                self.python = Some(info.clone());
                self.python_problem = None;
                self.runs.prewarm(info);
            }
            Err(error) => {
                self.python = None;
                self.python_problem = Some(error);
            }
        }
    }

    /// The runner that is showing.
    pub fn active_runner(&mut self) -> &mut Runner {
        match self.bottom {
            Bottom::Shell => &mut self.shell,
            Bottom::Output => &mut self.script,
        }
    }

    /// Is a program running?
    pub fn busy(&self) -> bool {
        self.script.state.busy()
    }

    /// Run the current file.
    pub fn run(&mut self, mode: Option<DebugMode>) {
        if self.busy() {
            return;
        }
        // Like Thonny, a file is saved first, so the program runs from its own
        // folder.
        let mut request = RunRequest {
            python: Some(self.settings.python_path.clone()),
            args: Some(split_args(&self.args_line)),
            debug: mode,
            ..Default::default()
        };
        if let Some(document) = self.document() {
            let path = document.path.clone();
            let dirty = document.dirty();
            let text = document.editor.text();
            if let Some(path) = path {
                if dirty && !self.save_document(self.active) {
                    return;
                }
                request.path = Some(path.display().to_string());
            } else {
                request.code = Some(text.clone());
                request.display_name = Some(document.name.clone());
            }
            self.ran_code = Some(text);
            self.ran_document = Some(self.active);
        } else {
            return;
        }

        let queue = self.script.queue.clone();
        let sink: pyde_core::runner::Sink = Arc::new(move |event| {
            let mut queue = queue.lock().unwrap_or_else(|error| error.into_inner());
            queue.push(event);
        });
        let home = std::env::var_os("HOME")
            .or_else(|| std::env::var_os("USERPROFILE"))
            .map(PathBuf::from);
        match self
            .runs
            .start(&self.python_cache, request, home.as_deref(), sink)
        {
            Ok(id) => {
                self.script.id = Some(id);
                self.script.state = RunState::Starting;
                self.script.output.clear();
                self.script.report = None;
                self.script.variables = None;
                self.script.trace = None;
                self.script.pause = None;
                self.error_line = None;
                self.debug_line = None;
                self.output_open = true;
                self.bottom = Bottom::Output;
                // The answer box takes the keyboard while the program waits.
                if let Some(document) = self.document_mut() {
                    document.editor.active = false;
                }
            }
            Err(error) => self.notice = Some(error),
        }
    }

    /// Stop the program.
    pub fn stop(&mut self) {
        if let Some(id) = self.script.id
            && let Err(error) = self.runs.stop(id)
        {
            self.notice = Some(error);
        }
        self.script.state = RunState::Stopped;
    }

    /// Stop the shell.
    pub fn stop_shell(&mut self) {
        if let Some(id) = self.shell.id
            && let Err(error) = self.runs.stop(id)
        {
            self.notice = Some(error);
        }
        self.shell.state = RunState::Stopped;
    }

    /// Start the shell.
    pub fn start_shell(&mut self) {
        if self.shell.state.busy() {
            return;
        }
        let request = RunRequest {
            python: Some(self.settings.python_path.clone()),
            repl: Some(true),
            ..Default::default()
        };
        let queue = self.shell.queue.clone();
        let sink: pyde_core::runner::Sink = Arc::new(move |event| {
            let mut queue = queue.lock().unwrap_or_else(|error| error.into_inner());
            queue.push(event);
        });
        let home = std::env::var_os("HOME")
            .or_else(|| std::env::var_os("USERPROFILE"))
            .map(PathBuf::from);
        match self
            .runs
            .start(&self.python_cache, request, home.as_deref(), sink)
        {
            Ok(id) => {
                self.shell.id = Some(id);
                self.shell.state = RunState::Starting;
                self.shell.output.clear();
            }
            Err(error) => self.notice = Some(error),
        }
    }

    /// Send a line to the program.
    pub fn send_line(&mut self, line: &str) {
        let id = self.script.id;
        let Some(id) = id else { return };
        self.script
            .output
            .push(SegmentKind::Input, &format!("{line}\n"));
        if !line.trim().is_empty() {
            self.script.history.push(line.to_string());
            if self.script.history.len() > 100 {
                self.script.history.remove(0);
            }
        }
        if let Err(error) = self.runs.send_input(id, &format!("{line}\n")) {
            self.script
                .output
                .push(SegmentKind::System, &format!("{error}\n"));
        }
    }

    /// Send a line to the shell.
    pub fn send_shell_line(&mut self, line: &str) {
        let Some(id) = self.shell.id else { return };
        self.shell
            .output
            .push(SegmentKind::Input, &format!("{line}\n"));
        if !line.trim().is_empty() {
            self.shell.history.push(line.to_string());
            if self.shell.history.len() > 100 {
                self.shell.history.remove(0);
            }
        }
        if let Err(error) = self.runs.send_input(id, &format!("{line}\n")) {
            self.shell
                .output
                .push(SegmentKind::System, &format!("{error}\n"));
        }
    }

    /// Send a command to the debugger.
    pub fn debug_command(&mut self, action: &str, line: Option<u64>) {
        let Some(id) = self.script.id else { return };
        let command = DebugCommand {
            action: action.to_string(),
            line,
        };
        if let Err(error) = self.runs.send_debug_command(id, &command) {
            self.notice = Some(error);
        }
        self.script.pause = None;
    }

    /// Take the events that arrived and act on them.
    ///
    /// It answers whether anything came in, so the window can ask to be
    /// painted again.
    pub fn drain_events(&mut self) -> bool {
        let mut any = false;
        let events: Vec<RunEvent> = {
            let mut queue = self
                .script
                .queue
                .lock()
                .unwrap_or_else(|error| error.into_inner());
            std::mem::take(&mut *queue)
        };
        for event in events {
            any = true;
            self.apply_event(event, true);
        }
        let events: Vec<RunEvent> = {
            let mut queue = self
                .shell
                .queue
                .lock()
                .unwrap_or_else(|error| error.into_inner());
            std::mem::take(&mut *queue)
        };
        for event in events {
            any = true;
            self.apply_event(event, false);
        }
        any
    }

    /// Act on one event.
    fn apply_event(&mut self, event: RunEvent, is_script: bool) {
        match event {
            RunEvent::Started { .. } => {
                if is_script {
                    self.script.state = RunState::Running;
                } else {
                    self.shell.state = RunState::Running;
                }
            }
            RunEvent::Output { stream, text } => {
                let kind = match stream {
                    pyde_core::runner::Stream::Stdout => SegmentKind::Stdout,
                    pyde_core::runner::Stream::Stderr => SegmentKind::Stderr,
                    pyde_core::runner::Stream::System => SegmentKind::System,
                };
                if is_script {
                    self.script.output.push(kind, &text);
                } else {
                    self.shell.output.push(kind, &text);
                }
            }
            RunEvent::Debug(event) => {
                if let DebugEvent::Paused { line, .. } = &event {
                    self.debug_line = Some(*line);
                    if let Some(document) = self.document_mut() {
                        document.editor.debug_line = Some(*line);
                        document.editor.wanted_line = Some(*line);
                    }
                    self.views.activate(ViewId::Variables);
                }
                if is_script {
                    self.script.pause = Some(event);
                }
            }
            RunEvent::Exited {
                code,
                stopped,
                duration_ms,
                report,
                variables,
                trace,
            } => {
                if is_script {
                    self.script.state = if stopped {
                        RunState::Stopped
                    } else if code == Some(0) {
                        RunState::Finished
                    } else {
                        RunState::Failed
                    };
                    self.script.report = report;
                    self.script.variables = variables;
                    self.script.trace = trace;
                    self.script.duration_ms = duration_ms;
                    if let Some(report) = &self.script.report {
                        self.error_line = Some(report.line.unwrap_or(0)).filter(|line| *line > 0);
                        self.views.activate(ViewId::Assistant);
                    } else if self.script.trace.is_some() {
                        self.views.activate(ViewId::Birdseye);
                    }
                    // The error line is only marked while the code is the code
                    // that ran.
                    let error_line = self.error_line;
                    if let Some(document) = self.document_mut() {
                        document.editor.error_line = error_line;
                    }
                    if let Some(values) = &self.script.variables {
                        self.history_values.push(values.variables.clone());
                        if self.history_values.len() > 12 {
                            self.history_values.remove(0);
                        }
                    }
                    self.script.pause = None;
                    self.debug_line = None;
                    // The code takes the keyboard back.
                    if let Some(document) = self.document_mut() {
                        document.editor.active = true;
                    }
                } else {
                    self.shell.state = if stopped {
                        RunState::Stopped
                    } else {
                        RunState::Finished
                    };
                    self.shell.duration_ms = duration_ms;
                }
            }
        }
    }

    /// Save the file that is showing.
    pub fn save_document(&mut self, index: usize) -> bool {
        let Some(document) = self.documents.get_mut(index) else {
            return false;
        };
        let Some(path) = document.path.clone() else {
            return self.save_document_as(index);
        };
        let text = document.editor.text();
        match files::write_text(&path, &text) {
            Ok(()) => {
                self.documents[index].saved_text = text;
                self.remember(&path);
                self.save_session();
                true
            }
            Err(error) => {
                self.notice = Some(error);
                false
            }
        }
    }

    /// Ask where to save the file that is showing.
    pub fn save_document_as(&mut self, index: usize) -> bool {
        let Some(document) = self.documents.get(index) else {
            return false;
        };
        let Some(path) = rfd::FileDialog::new()
            .set_title("Save As")
            .set_file_name(&document.name)
            .add_filter("Python files", &["py", "pyw"])
            .save_file()
        else {
            return false;
        };
        let text = self.documents[index].editor.text();
        match files::write_text(&path, &text) {
            Ok(()) => {
                self.documents[index].path = Some(path.clone());
                self.documents[index].name = file_name(&path);
                self.documents[index].saved_text = text;
                self.remember(&path);
                self.save_session();
                true
            }
            Err(error) => {
                self.notice = Some(error);
                false
            }
        }
    }

    /// Open a file.
    pub fn open_file(&mut self, path: PathBuf) {
        match files::read_text(&path) {
            Ok(text) => {
                if let Some(index) = self
                    .documents
                    .iter()
                    .position(|document| document.path.as_deref() == Some(path.as_path()))
                {
                    self.active = index;
                } else {
                    let mut editor = Editor::new(&text);
                    editor.font_size = self.settings.font_size as f32;
                    editor.tab_size = self.settings.tab_size as usize;
                    self.documents.push(Document {
                        name: file_name(&path),
                        path: Some(path.clone()),
                        saved_text: text,
                        editor,
                    });
                    self.active = self.documents.len() - 1;
                }
                self.remember(&path);
                self.save_session();
            }
            Err(error) => self.notice = Some(error),
        }
    }

    /// Ask for a file to open.
    pub fn open_file_dialog(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .set_title("Open")
            .add_filter("Python files", &["py", "pyw"])
            .pick_file()
        else {
            return;
        };
        self.open_file(path);
    }

    /// Open the files named on the command line.
    pub fn open_arguments(&mut self, arguments: &[String]) {
        for argument in arguments {
            let path = PathBuf::from(argument);
            if path.is_file() {
                self.open_file(path);
            }
        }
    }

    /// Change the theme and repaint with its colours at once.
    pub fn set_theme(&mut self, mode: Mode) {
        self.theme = mode;
        self.settings.theme = mode;
        self.palette = build_palette(mode, self.system_dark);
    }

    /// A new, empty file.
    pub fn new_file(&mut self) {
        let mut editor = Editor::new("");
        editor.font_size = self.settings.font_size as f32;
        editor.tab_size = self.settings.tab_size as usize;
        self.documents.push(Document {
            name: format!("untitled{}.py", self.documents.len() + 1),
            path: None,
            saved_text: String::new(),
            editor,
        });
        self.active = self.documents.len() - 1;
        self.save_session();
    }

    /// Close a file.
    pub fn close_document(&mut self, index: usize) {
        if index >= self.documents.len() {
            return;
        }
        if self.documents[index].dirty() {
            self.dialog = Dialog::Unsaved { index };
            return;
        }
        self.documents.remove(index);
        if self.active >= self.documents.len() {
            self.active = self.documents.len().saturating_sub(1);
        }
        self.save_session();
    }

    /// Remember a file that was opened recently.
    fn remember(&mut self, path: &std::path::Path) {
        let path = path.to_path_buf();
        self.recents.retain(|recent| recent != &path);
        self.recents.insert(0, path.clone());
        self.recents.truncate(8);
        let _ = pyde_core::session::save_recents(&self.recents);
    }

    /// Write the session down, so the files come back after a restart.
    pub fn save_session(&self) {
        let docs: Vec<pyde_core::session::StoredDocument> = self
            .documents
            .iter()
            .map(|document| pyde_core::session::StoredDocument {
                path: document
                    .path
                    .as_ref()
                    .map(|path| path.display().to_string()),
                name: document.name.clone(),
                text: document.editor.text(),
                saved_text: document.saved_text.clone(),
            })
            .collect();
        let session = pyde_core::session::Session {
            docs,
            active_index: self.active,
        };
        let _ = pyde_core::session::save(&session);
    }

    /// Check the code that is showing.
    pub fn run_check(&mut self) {
        let Some(text) = self.document().map(|document| document.editor.text()) else {
            return;
        };
        if text != self.checked_text {
            self.checked_text = text.clone();
            let check = analysis::check(&text);
            self.problems = check.problems.clone();
            let spans = pyde_core::syntax::Parsed::parse(&text)
                .map(|parsed| parsed.spans())
                .unwrap_or_default();
            if let Some(document) = self.document_mut() {
                document.editor.problems = check.problems;
                document.editor.spans = spans;
            }
        }
        // The error line is only right while the code is still the code that
        // ran.
        let unchanged = self.ran_code.as_deref() == Some(text.as_str());
        let line = if unchanged { self.error_line } else { None };
        if let Some(document) = self.document_mut() {
            document.editor.error_line = line;
        }
    }
    /// The explanation of the last crash.
    pub fn explanation(&self) -> Option<pyde_core::explain::Explanation> {
        self.script.report.as_ref().map(pyde_core::explain::explain)
    }
}

/// The file name of a path.
pub fn file_name(path: &std::path::Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.display().to_string())
}

/// Split the words the program should receive.
pub fn split_args(line: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut current = String::new();
    let mut quote: Option<char> = None;
    let mut started = false;
    for character in line.chars() {
        match quote {
            Some(mark) => {
                if character == mark {
                    quote = None;
                } else {
                    current.push(character);
                }
            }
            None => {
                if character == '"' || character == '\'' {
                    quote = Some(character);
                    started = true;
                } else if character.is_whitespace() {
                    if started || !current.is_empty() {
                        words.push(std::mem::take(&mut current));
                        started = false;
                    }
                } else {
                    current.push(character);
                    started = true;
                }
            }
        }
    }
    if started || !current.is_empty() {
        words.push(current);
    }
    words
}

/// Should the app start dark?
pub fn dark_by_default() -> bool {
    std::env::var("PYDE_DARK")
        .map(|value| value == "1")
        .unwrap_or_else(|_| {
            #[cfg(target_os = "windows")]
            {
                true
            }
            #[cfg(not(target_os = "windows"))]
            {
                false
            }
        })
}

/// The colours for a theme setting.
pub fn build_palette(mode: Mode, system_dark: bool) -> Palette {
    theme::palette(mode.is_dark(system_dark)).clone()
}

/// A small round button.
pub fn round_button(ui: &mut Ui, label: &str, active: bool, palette: &Palette) -> egui::Response {
    let size = egui::emath::vec2(28.0, 24.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let painter = ui.painter();
    let fill = if active || response.hovered() {
        style::to_color32(palette.control)
    } else {
        style::to_color32(palette.surface)
    };
    painter.rect_filled(rect, 6.0, fill);
    if response.hovered() {
        painter.rect_stroke(
            rect,
            6.0,
            Stroke::new(1.0, style::to_color32(palette.accent)),
            egui::StrokeKind::Middle,
        );
    }
    painter.text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        egui::FontId::proportional(12.0),
        style::to_color32(palette.text),
    );
    response
}

/// Draw a thin line.
pub fn separator(ui: &mut Ui, palette: &Palette) {
    let (rect, _) =
        ui.allocate_exact_size(egui::emath::vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter()
        .rect_filled(rect, 0.0, style::to_color32(palette.border));
}
