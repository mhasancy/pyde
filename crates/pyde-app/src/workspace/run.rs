//! The Run menu: running the program, the debugger, the Shell, and running
//! in a terminal window.
//!
//! Each run is a child process managed by `pyde_core::runner`. Its events
//! arrive on the runner's threads and are passed to the interface through a
//! channel, so the window never waits for the program.
//!
//! As in Thonny, the Shell is the program's own process: when a program ends,
//! the panel below the code shows `>>>` and the learner can type the
//! program's names to see their values. With no program, a line typed there
//! starts a bare shell.

use std::path::PathBuf;

use futures::StreamExt as _;
use futures::channel::mpsc;
use gpui_kit::component::WindowExt as _;
use gpui_kit::component::input::Position;
use gpui_kit::component::notification::Notification;
use gpui_kit::*;
use pyde_core::explain::Explanation;
use pyde_core::python::PythonCache;
use pyde_core::report::ErrorReport;
use pyde_core::runner::{DebugCommand, DebugEvent, DebugMode, RunEvent, RunId, RunRequest, Runs};

use super::Workspace;
use crate::actions::*;
use crate::appearance;
use crate::assistant::{Advice, Explained};
use crate::document::RunMarker;
use crate::focus::focus_after_command;
use crate::menus::RunMenu;
use crate::output::Kind;
use crate::panels::{self, ViewId};

/// Where a run is.
#[derive(Clone, Debug, PartialEq)]
pub enum Status {
    Running,
    /// The debugger is waiting on this line.
    Paused {
        line: u32,
        /// The function it waits in; none at the top level of the file.
        inside: Option<String>,
        /// The values the line uses, as `name = value`.
        values: Vec<(String, String)>,
        /// How Python works the line out, innermost part first.
        steps: Vec<String>,
    },
    Finished,
    Failed,
    Stopped,
}

/// The program the Output panel belongs to.
pub struct Program {
    generation: u64,
    id: Option<RunId>,
    /// The tab the program came from.
    pub doc: u64,
    /// The name its errors are reported under.
    display: String,
    pub debug: Option<DebugMode>,
    pub status: Status,
    /// Why the debugger could not join the program, if it could not.
    pub debug_error: Option<String>,
    /// Whether this run has stopped in the debugger before.
    has_paused: bool,
    /// The program is done and its process waits at `>>>`.
    pub shell: bool,
    /// A shell started with no program, so it has nothing to report.
    bare: bool,
    /// Lines typed before Python was ready.
    waiting: Vec<String>,
    /// Lines typed for the shell before its first `>>>`. Each is shown when
    /// a prompt arrives, so it sits after the prompt, as in a terminal.
    echoes: Vec<String>,
    /// The shell has shown its first prompt.
    prompted: bool,
}

impl Program {
    fn accepts_events(&self, generation: u64) -> bool {
        self.generation == generation && self.is_alive()
    }

    /// Whether its process still takes lines: the program, or the shell
    /// after it.
    pub fn is_alive(&self) -> bool {
        self.is_running() || self.shell
    }

    pub fn is_running(&self) -> bool {
        matches!(self.status, Status::Running | Status::Paused { .. })
    }

    /// Whether the learner can step through it now. Recording values also
    /// uses a debug mode, but never waits.
    pub fn is_stepping(&self) -> bool {
        self.is_running() && matches!(self.debug, Some(DebugMode::Nice | DebugMode::Fast))
    }
}

#[derive(Default)]
pub struct RunState {
    runs: Runs,
    cache: PythonCache,
    generation: u64,
    pub program: Option<Program>,
}

impl RunState {
    fn next_generation(&mut self) -> u64 {
        self.generation += 1;
        self.generation
    }

    /// Ends every program and the shell, as the window closes.
    pub fn stop_everything(&self) {
        self.runs.stop_all();
    }

    /// What the Run menu's commands can act on now.
    pub fn menu(&self) -> RunMenu {
        let program = self.program.as_ref();
        RunMenu {
            program_running: program.is_some_and(Program::is_running),
            paused: program.is_some_and(|program| {
                program.is_stepping() && matches!(program.status, Status::Paused { .. })
            }),
            shell_running: program.is_some_and(|program| program.shell),
        }
    }
}

/// How a program ended, with what it left behind.
struct End {
    code: Option<i32>,
    stopped: bool,
    duration_ms: u64,
    report: Option<ErrorReport>,
    variables: Option<pyde_core::report::GlobalsSnapshot>,
    trace: Option<pyde_core::report::TraceSnapshot>,
}

const SHELL_ENDED: &str = "The shell has ended. Type a line of Python to start a new one.";

/// Where the shell's first prompt in `text` ends: `>>> ` or `... ` at the
/// start of a line.
fn prompt_end(text: &str) -> Option<usize> {
    let mut start = 0;
    for line in text.split_inclusive('\n') {
        if line.starts_with(">>> ") || line.starts_with("... ") {
            return Some(start + 4);
        }
        start += line.len();
    }
    None
}

/// "0.05 s", or "1 min 4 s" for a long run.
pub fn duration(ms: u64) -> String {
    if ms < 60_000 {
        format!("{:.2} s", ms as f64 / 1000.)
    } else {
        format!("{} min {} s", ms / 60_000, (ms % 60_000) / 1000)
    }
}

impl Workspace {
    pub(super) fn run_actions(&self, root: Stateful<Div>, cx: &Context<Self>) -> Stateful<Div> {
        root.on_action(
            cx.listener(|this, _: &RunProgram, window, cx| this.run_program(None, window, cx)),
        )
        .on_action(cx.listener(|this, _: &DebugSlowly, window, cx| {
            this.run_program(Some(DebugMode::Nice), window, cx)
        }))
        .on_action(cx.listener(|this, _: &DebugFaster, window, cx| {
            this.run_program(Some(DebugMode::Fast), window, cx)
        }))
        .on_action(cx.listener(|this, _: &RecordValues, window, cx| {
            this.run_program(Some(DebugMode::Trace), window, cx)
        }))
        .on_action(cx.listener(|this, _: &StepOver, window, cx| this.step("over", window, cx)))
        .on_action(cx.listener(|this, _: &StepInto, window, cx| this.step("into", window, cx)))
        .on_action(cx.listener(|this, _: &StepOut, window, cx| this.step("out", window, cx)))
        .on_action(cx.listener(|this, _: &Continue, window, cx| this.step("resume", window, cx)))
        .on_action(cx.listener(|this, _: &RunToLine, window, cx| this.step("run_to", window, cx)))
        .on_action(cx.listener(|this, _: &ToggleBreakpoint, _, cx| {
            let row = this.active().editor.read(cx).cursor_position().line as usize;
            let index = this.active;
            this.docs[index].toggle_breakpoint(row, cx);
            cx.notify();
        }))
        .on_action(cx.listener(|this, _: &StopProgram, _, cx| this.stop_program(cx)))
        .on_action(cx.listener(|this, _: &StopShell, _, cx| this.stop_shell(cx)))
        .on_action(cx.listener(|this, _: &ClearShell, _, cx| {
            this.output.clear();
            cx.notify();
        }))
        .on_action(
            cx.listener(|this, _: &FocusShell, window, cx| this.show_shell(true, window, cx)),
        )
        .on_action(
            cx.listener(|this, _: &RunInTerminal, window, cx| this.run_in_terminal(window, cx)),
        )
    }

    fn preferred_python(cx: &App) -> Option<String> {
        let path = appearance::settings(cx).python_path.trim().to_string();
        (!path.is_empty()).then_some(path)
    }

    /// Runs the file on show, or debugs it with `debug`. A program that is
    /// still running is stopped first. A saved file with changes is saved
    /// before it runs, so it runs from its own folder and can import its
    /// neighbours.
    pub fn run_program(
        &mut self,
        debug: Option<DebugMode>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.stop_program(cx);
        let doc = self.active();
        let doc_id = doc.id;
        if doc.path.is_some() && doc.dirty {
            let saving = self.save_document(doc_id, false, window, cx);
            cx.spawn_in(window, async move |this, cx| {
                if saving.await {
                    this.update_in(cx, |this, window, cx| this.start_program(debug, window, cx))
                        .ok();
                }
            })
            .detach();
        } else {
            self.start_program(debug, window, cx);
        }
    }

    fn start_program(
        &mut self,
        debug: Option<DebugMode>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // Two runs may each have waited for a save; only the newer may live.
        self.stop_program(cx);
        for doc in &mut self.docs {
            doc.set_marker(None, cx);
        }
        let doc = self.active();
        let (request, display) = match &doc.path {
            Some(path) => (
                RunRequest {
                    path: Some(path.display().to_string()),
                    ..RunRequest::default()
                },
                path.display().to_string(),
            ),
            None => (
                RunRequest {
                    code: Some(doc.text(cx)),
                    display_name: Some(doc.name.clone()),
                    ..RunRequest::default()
                },
                doc.name.clone(),
            ),
        };
        let request = RunRequest {
            python: Self::preferred_python(cx),
            args: Some(pyde_core::layout::split_args(&panels::layout(cx).args)),
            debug,
            // A program being stepped through ends as it always has; the
            // debugger is not made to watch a shell.
            repl: Some(matches!(debug, None | Some(DebugMode::Trace))),
            breakpoints: matches!(debug, Some(DebugMode::Nice | DebugMode::Fast))
                .then(|| doc.breakpoint_lines(cx)),
            ..request
        };
        let source = doc.text(cx);
        let doc_id = doc.id;
        let generation = self.run.next_generation();
        self.run.program = Some(Program {
            generation,
            id: None,
            doc: doc_id,
            display,
            debug,
            status: Status::Running,
            debug_error: None,
            has_paused: false,
            shell: false,
            bare: false,
            waiting: Vec::new(),
            echoes: Vec::new(),
            prompted: false,
        });
        self.views.findings = Default::default();
        self.views.plot = Default::default();
        panels::change(cx, |layout| layout.output_open = true);
        self.advice = Advice::Running;
        self.last_source = source;
        self.output.clear();
        if matches!(debug, None | Some(DebugMode::Trace)) {
            self.page = super::Page::Console;
            // A program that asks a question gets its answer here.
            let answer_box = self.output.input.read(cx).focus_handle(cx);
            focus_after_command(&answer_box, window, cx);
        }
        let default_cwd = pyde_core::files::default_folder();
        self.start_run(request, generation, Some(default_cwd), window, cx);
        cx.notify();
    }

    /// Starts a run away from the interface (finding Python can take a
    /// moment) and passes its events back as they come.
    fn start_run(
        &mut self,
        request: RunRequest,
        generation: u64,
        default_cwd: Option<PathBuf>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (sender, mut events) = mpsc::unbounded::<RunEvent>();
        let runs = self.run.runs.clone();
        let cache = self.run.cache.clone();
        let started = cx.background_spawn(async move {
            let sink: pyde_core::runner::Sink = std::sync::Arc::new(move |event| {
                sender.unbounded_send(event).ok();
            });
            runs.start(&cache, request, default_cwd.as_deref(), sink)
        });
        cx.spawn_in(window, async move |this, cx| {
            let id = match started.await {
                Ok(id) => id,
                Err(error) => {
                    this.update(cx, |this, cx| {
                        this.run_failed_to_start(generation, &error, cx)
                    })
                    .ok();
                    return;
                }
            };
            this.update(cx, |this, _| this.set_run_id(generation, id))
                .ok();
            while let Some(event) = events.next().await {
                let exited = matches!(event, RunEvent::Exited { .. });
                let alive = this.update_in(cx, |this, window, cx| {
                    this.on_run_event(generation, event, window, cx)
                });
                if alive.is_err() || exited {
                    break;
                }
            }
        })
        .detach();
    }

    fn set_run_id(&mut self, generation: u64, id: RunId) {
        let Some(program) = self
            .run
            .program
            .as_mut()
            .filter(|program| program.accepts_events(generation))
        else {
            // Stop can arrive while Python is still starting.
            self.run.runs.stop(id).ok();
            return;
        };
        program.id = Some(id);
        for line in std::mem::take(&mut program.waiting) {
            self.run.runs.send_input(id, &line).ok();
        }
    }

    fn run_failed_to_start(&mut self, generation: u64, error: &str, cx: &mut Context<Self>) {
        let Some(program) = self
            .run
            .program
            .as_mut()
            .filter(|program| program.accepts_events(generation))
        else {
            return;
        };
        program.status = Status::Failed;
        program.shell = false;
        self.advice = Advice::Idle;
        self.output
            .note(&format!("PyDE could not start Python. {error}"));
        cx.notify();
    }

    fn on_run_event(
        &mut self,
        generation: u64,
        event: RunEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let current = self
            .run
            .program
            .as_ref()
            .is_some_and(|program| program.accepts_events(generation));
        if !current {
            return;
        }
        match event {
            RunEvent::Started { .. } => {}
            RunEvent::Output { stream, text } => {
                let kind = match stream {
                    pyde_core::runner::Stream::Stdout => Kind::Out,
                    pyde_core::runner::Stream::Stderr => Kind::Err,
                    pyde_core::runner::Stream::System => Kind::Note,
                };
                let program = self.run.program.as_mut().expect("checked above");
                // The Plotter draws what the program prints, not the shell.
                if !program.shell && kind == Kind::Out {
                    self.views.plot.push(&text);
                }
                let mut rest = text.as_str();
                if program.shell {
                    // A line typed early goes right after the prompt it
                    // answers, wherever that prompt falls in the text.
                    while !program.echoes.is_empty() {
                        let Some(end) = prompt_end(rest) else {
                            break;
                        };
                        program.prompted = true;
                        self.output.push(kind, &rest[..end]);
                        self.output.push(Kind::Answer, &program.echoes.remove(0));
                        rest = &rest[end..];
                    }
                    if prompt_end(rest).is_some() {
                        program.prompted = true;
                    }
                }
                self.output.push(kind, rest);
            }
            RunEvent::Debug(DebugEvent::Paused {
                line,
                frames,
                locals,
                values,
                steps,
            }) => {
                let inside = frames
                    .first()
                    .map(|frame| frame.function.clone())
                    .filter(|function| function != "<module>");
                let values = values
                    .into_iter()
                    .map(|value| (value.name, value.repr))
                    .collect();
                let status = Status::Paused {
                    line,
                    inside,
                    values,
                    steps,
                };
                self.views.findings.paused = Some((frames, locals));
                self.paused(status, window, cx);
            }
            RunEvent::Debug(DebugEvent::Error { message }) => {
                if let Some(program) = self.run.program.as_mut() {
                    program.debug_error = Some(message);
                }
            }
            RunEvent::Finished {
                code,
                duration_ms,
                report,
                variables,
                trace,
            } => {
                let program = self.run.program.as_mut().expect("checked above");
                program.shell = true;
                if !program.bare {
                    let end = End {
                        code,
                        stopped: false,
                        duration_ms,
                        report,
                        variables,
                        trace,
                    };
                    self.program_done(end, window, cx);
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
                let program = self.run.program.as_mut().expect("checked above");
                program.id = None;
                if std::mem::replace(&mut program.shell, false) {
                    // The program was done already; only its shell ended.
                    if !stopped {
                        self.output.note(SHELL_ENDED);
                    }
                } else {
                    let end = End {
                        code,
                        stopped,
                        duration_ms,
                        report,
                        variables,
                        trace,
                    };
                    self.program_done(end, window, cx);
                }
            }
        }
        cx.notify();
    }

    /// The program ended, or ended and left its shell behind.
    fn program_done(&mut self, end: End, window: &mut Window, cx: &mut Context<Self>) {
        let End {
            code,
            stopped,
            duration_ms,
            report,
            variables,
            trace,
        } = end;
        {
            {
                self.views.findings.paused = None;
                if !stopped {
                    self.views.ran(variables.map(|snapshot| snapshot.variables));
                    // An error matters more than the trace that led to it.
                    if report.is_some() {
                        self.page = super::Page::Views;
                        panels::show(ViewId::Assistant, cx);
                    } else if trace.is_some() {
                        self.page = super::Page::Views;
                        panels::show(ViewId::Birdseye, cx);
                    }
                    self.views.findings.report = report.clone();
                    self.views.findings.trace = trace;
                    self.views.trace_step = None;
                }
                self.exited(code, stopped, duration_ms, report, window, cx)
            }
        }
    }

    fn paused(&mut self, status: Status, window: &mut Window, cx: &mut Context<Self>) {
        let Status::Paused { line, .. } = status else {
            return;
        };
        let Some(program) = self.run.program.as_mut() else {
            return;
        };
        program.status = status;
        let doc_id = program.doc;
        // The first stop of a run puts the values next to the code.
        if !std::mem::replace(&mut program.has_paused, true) {
            panels::show(ViewId::Variables, cx);
            // In a narrow window the step controls live with the code.
            self.last_view = Some(ViewId::Variables);
        }
        self.page = super::Page::Code;
        self.mark_line(doc_id, line, true, window, cx);
    }

    /// Marks a line of the program's file, and shows it.
    fn mark_line(
        &mut self,
        doc_id: u64,
        line: u32,
        paused: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(index) = self.index_of(doc_id) else {
            return;
        };
        let row = line.saturating_sub(1) as usize;
        self.docs[index].set_marker(Some(RunMarker { row, paused }), cx);
        if index != self.active {
            self.activate(index, window, cx);
        }
        // Moving the cursor there brings the line into view.
        let editor = self.docs[index].editor.clone();
        editor.update(cx, |state, cx| {
            state.set_cursor_position(Position::new(row as u32, 0), window, cx)
        });
    }

    fn exited(
        &mut self,
        code: Option<i32>,
        stopped: bool,
        duration_ms: u64,
        report: Option<ErrorReport>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(program) = self.run.program.as_ref() else {
            return;
        };
        let doc_id = program.doc;
        let display = program.display.clone();
        if let Some(index) = self.index_of(doc_id) {
            self.docs[index].set_marker(None, cx);
        }
        let took = duration(duration_ms);
        let program = self.run.program.as_mut().expect("checked above");
        if stopped {
            program.status = Status::Stopped;
            self.output.note(&format!("■ Stopped after {took}"));
            self.advice = Advice::Idle;
            return;
        }
        match (code, report) {
            (_, Some(report)) => {
                program.status = Status::Failed;
                // The exit code means nothing to a learner here; the error
                // explains what happened.
                self.output
                    .note(&format!("✗ Stopped with an error after {took}"));
                if let Some(line) = error_line(&report, &display) {
                    self.mark_line(doc_id, line, false, window, cx);
                }
                let explanation: Explanation = pyde_core::explain::explain(&report);
                self.advice = Advice::Explained(Box::new(Explained::new(
                    explanation,
                    self.last_source.clone(),
                )));
                self.check_tutor(cx);
            }
            (Some(0) | None, None) => {
                program.status = Status::Finished;
                self.output.note(&format!("✓ Finished in {took}"));
                self.advice = Advice::AllGood;
            }
            (Some(code), None) => {
                program.status = Status::Failed;
                self.output
                    .note(&format!("✗ Ended with exit code {code} after {took}"));
                self.advice = Advice::Idle;
            }
        }
    }

    /// Sends a command to the debugger. With no program being debugged,
    /// Step Into and Step Over start the debugger instead.
    fn step(&mut self, action: &'static str, window: &mut Window, cx: &mut Context<Self>) {
        let paused = self.run.program.as_ref().and_then(|program| {
            let id = program.id?;
            matches!(program.status, Status::Paused { .. }).then_some((id, program.doc))
        });
        let Some((id, doc_id)) = paused else {
            // Stepping with nothing running starts the debugger; a program
            // that is running is never restarted by a step.
            if !self.program_running() && matches!(action, "over" | "into") {
                self.run_program(Some(DebugMode::Nice), window, cx);
            }
            return;
        };
        let line = (action == "run_to").then(|| {
            let doc = self.doc(doc_id).unwrap_or(self.active());
            u64::from(doc.editor.read(cx).cursor_position().line) + 1
        });
        let command = DebugCommand {
            action: action.to_string(),
            line,
        };
        if let Err(error) = self.run.runs.send_debug_command(id, &command) {
            self.output.note(&error);
        }
        if let Some(program) = self.run.program.as_mut() {
            program.status = Status::Running;
        }
        self.views.findings.paused = None;
        if let Some(doc) = self.doc_mut(doc_id) {
            doc.set_marker(None, cx);
        }
        cx.notify();
    }

    pub(super) fn stop_program(&mut self, cx: &mut Context<Self>) {
        let Some(program) = self
            .run
            .program
            .as_mut()
            .filter(|program| program.is_alive())
        else {
            return;
        };
        if let Some(id) = program.id {
            self.run.runs.stop(id).ok();
        } else if program.shell {
            program.shell = false;
        } else {
            program.status = Status::Stopped;
            self.advice = Advice::Idle;
            self.output.note("Stopped.");
        }
        cx.notify();
    }

    /// Sends the line typed below the output: an answer for the running
    /// program, or a line of Python for the shell after it. With neither, a
    /// bare shell starts and takes the line.
    pub(super) fn send_answer(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let answer = self.output.take_answer(window, cx);
        let line = format!("{answer}\n");
        if !self.shell_takes_lines() {
            self.start_shell(window, cx);
        }
        let Some(program) = self.run.program.as_mut() else {
            return;
        };
        if program.shell && !program.prompted {
            program.echoes.push(line.clone());
        } else {
            self.output.push(Kind::Answer, &line);
        }
        match program.id {
            Some(id) => {
                if let Err(error) = self.run.runs.send_input(id, &line) {
                    self.output.note(&error);
                }
            }
            None => program.waiting.push(line),
        }
        cx.notify();
    }

    /// Tells the program there is no more input, as Ctrl+D does in a terminal.
    pub(super) fn end_input(&mut self, cx: &mut Context<Self>) {
        if let Some(id) = self.run.program.as_ref().and_then(|program| program.id) {
            self.run.runs.close_input(id).ok();
            self.output.note("(end of input)");
            cx.notify();
        }
    }

    /// Shows the Shell. While a program or its shell takes lines, the line
    /// below the output takes the keys; otherwise they go back to the code.
    pub fn show_output(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.page = super::Page::Console;
        if self.shell_takes_lines() {
            let answer_box = self.output.input.read(cx).focus_handle(cx);
            focus_after_command(&answer_box, window, cx);
        } else {
            self.focus_visible_page(window, cx);
        }
        cx.notify();
    }

    /// Whether a typed line goes to a live process now.
    pub fn shell_takes_lines(&self) -> bool {
        self.run.program.as_ref().is_some_and(Program::is_alive)
    }

    /// Shows the Shell with the keys in it, starting a bare shell when no
    /// program or shell is alive.
    pub(super) fn show_shell(&mut self, focus: bool, window: &mut Window, cx: &mut Context<Self>) {
        if focus {
            self.page = super::Page::Console;
            panels::change(cx, |layout| layout.output_open = true);
        }
        if !self.shell_takes_lines() {
            self.start_shell(window, cx);
        }
        if focus {
            let line = self.output.input.read(cx).focus_handle(cx);
            focus_after_command(&line, window, cx);
        }
        cx.notify();
    }

    /// A shell with no program, in the home folder.
    fn start_shell(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let generation = self.run.next_generation();
        let doc = self.active().id;
        self.run.program = Some(Program {
            generation,
            id: None,
            doc,
            display: "shell".into(),
            debug: None,
            status: Status::Finished,
            debug_error: None,
            has_paused: false,
            shell: true,
            bare: true,
            waiting: Vec::new(),
            echoes: Vec::new(),
            prompted: false,
        });
        let request = RunRequest {
            code: Some(String::new()),
            display_name: Some("shell".into()),
            python: Self::preferred_python(cx),
            repl: Some(true),
            ..RunRequest::default()
        };
        let home = pyde_core::files::default_folder();
        self.start_run(request, generation, Some(home), window, cx);
    }

    /// Ends the shell after the program, or the bare shell.
    fn stop_shell(&mut self, cx: &mut Context<Self>) {
        if let Some(program) = self.run.program.as_mut().filter(|program| program.shell) {
            // Its end then arrives as a stopped shell, which says nothing.
            match program.id {
                Some(id) => {
                    self.run.runs.stop(id).ok();
                }
                None => program.shell = false,
            }
            self.output.note(SHELL_ENDED);
        }
        cx.notify();
    }

    /// Runs the saved file in a terminal window of the system. A file that
    /// was never saved, or has changes, is saved first.
    fn run_in_terminal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let doc_id = self.active().id;
        let needs_save = self.active().path.is_none() || self.active().dirty;
        let saving = if needs_save {
            self.save_document(doc_id, false, window, cx)
        } else {
            Task::ready(true)
        };
        let cache = self.run.cache.clone();
        let preferred = Self::preferred_python(cx);
        cx.spawn_in(window, async move |this, cx| {
            if !saving.await {
                return;
            }
            let Ok(Some(path)) = this.update(cx, |this, _| {
                this.doc(doc_id).and_then(|doc| doc.path.clone())
            }) else {
                return;
            };
            let opened = cx
                .background_spawn(async move {
                    let home = pyde_core::files::default_folder();
                    pyde_core::terminal::run_in_terminal(
                        &cache,
                        preferred.as_deref(),
                        &path,
                        Some(&home),
                    )
                })
                .await;
            if let Err(error) = opened {
                cx.update(|window, cx| {
                    let message = format!("PyDE could not open a terminal window. {error}");
                    window.push_notification(Notification::error(message), cx);
                })
                .ok();
            }
        })
        .detach();
    }

    /// The run the Assistant's explanation belongs to. A tutor's answer
    /// that comes back after a newer run is dropped, so it never sits under
    /// another error.
    fn advice_generation(&self) -> Option<u64> {
        self.run.program.as_ref().map(|program| program.generation)
    }

    /// Asks whether the local tutor can help, away from the interface.
    pub fn check_tutor(&mut self, cx: &mut Context<Self>) {
        let generation = self.advice_generation();
        let checking = cx.background_spawn(async { pyde_core::ai::status() });
        cx.spawn(async move |this, cx| {
            let status = checking.await;
            this.update(cx, |this, cx| {
                if this.advice_generation() != generation {
                    return;
                }
                let model = appearance::settings(cx).local_model.clone();
                if let Advice::Explained(explained) = &mut this.advice {
                    explained.tutor_status(status, &model);
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    /// Asks the local tutor for a longer explanation of the error.
    pub fn ask_tutor(&mut self, cx: &mut Context<Self>) {
        let model = appearance::settings(cx).local_model.clone();
        let generation = self.advice_generation();
        let Advice::Explained(explained) = &mut self.advice else {
            return;
        };
        let Some(prompt) = explained.start_asking() else {
            return;
        };
        // `generate` gives up after a few minutes, so a stuck model ends in
        // a message rather than a tutor that thinks for ever.
        let asking = cx.background_spawn(async move { pyde_core::ai::generate(&model, &prompt) });
        cx.spawn(async move |this, cx| {
            let answer = asking.await;
            this.update(cx, |this, cx| {
                if this.advice_generation() != generation {
                    return;
                }
                if let Advice::Explained(explained) = &mut this.advice {
                    explained.tutor_answered(answer);
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
        cx.notify();
    }
}

/// The line of the program's own file an error points at: where it
/// happened, or, when that was inside another file, the last line of the
/// program's file on the way there.
pub fn error_line(report: &ErrorReport, display: &str) -> Option<u32> {
    if report.file == display {
        return report.line;
    }
    report
        .frames
        .iter()
        .rev()
        .find(|frame| frame.file == display)
        .map(|frame| frame.line)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_prompt_is_found_at_the_start_of_a_line() {
        assert_eq!(prompt_end(">>> "), Some(4));
        assert_eq!(prompt_end(">>> 42\n>>> "), Some(4));
        assert_eq!(prompt_end("done\n>>> "), Some(9));
        assert_eq!(prompt_end("... "), Some(4));
        assert_eq!(prompt_end("a >>> b"), None);
        assert_eq!(prompt_end("42\n"), None);
    }
    use pyde_core::report::FrameInfo;
    // `gpui_kit::*` brings GPUI's own `test` macro; these are plain tests.
    use core::prelude::v1::test;

    #[test]
    fn durations_read_naturally() {
        assert_eq!(duration(50), "0.05 s");
        assert_eq!(duration(64_000), "1 min 4 s");
    }

    #[test]
    fn an_error_in_another_file_marks_the_call_in_this_one() {
        let report = ErrorReport {
            file: "helper.py".into(),
            line: Some(3),
            frames: vec![
                FrameInfo {
                    file: "main.py".into(),
                    line: 7,
                    ..FrameInfo::default()
                },
                FrameInfo {
                    file: "helper.py".into(),
                    line: 3,
                    ..FrameInfo::default()
                },
            ],
            ..ErrorReport::default()
        };
        assert_eq!(error_line(&report, "main.py"), Some(7));
        assert_eq!(error_line(&report, "helper.py"), Some(3));
        assert_eq!(error_line(&report, "other.py"), None);
    }
}
