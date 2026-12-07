//! Running the learner's program.
//!
//! One run is one child process. Its output is streamed, batched and bounded so
//! that even an endless `print` loop keeps the window responsive. Stop ends the
//! process and everything it started.

use std::collections::HashMap;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::agent;
use crate::files::MAX_FILE_BYTES;
use crate::process::{
    attach_to_parent_job, die_with_parent, hide_console, kill_tree, new_process_group, spawn_child,
};
use crate::python::{PythonCache, PythonInfo};
use crate::report::{ErrorReport, GlobalsSnapshot, TraceSnapshot};

/// Output beyond this is hidden, but the program keeps running.
pub const MAX_OUTPUT_BYTES: usize = 4 * 1024 * 1024;

/// How often the output is handed to the interface.
const FLUSH_INTERVAL: Duration = Duration::from_millis(16);

/// The biggest text one event carries.
const MAX_BATCH_BYTES: usize = 64 * 1024;

/// How much is read from a pipe at a time.
const READ_CHUNK: usize = 8 * 1024;

/// How long to wait for the output pipes after the program exits.
const DRAIN_GRACE: Duration = Duration::from_secs(2);

/// The identifier of one run.
pub type RunId = u32;

/// Where a piece of text came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Stream {
    Stdout,
    Stderr,
    /// A message from PyDE itself, such as the output-limit notice.
    System,
}

/// How the program should be run.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DebugMode {
    /// Stop on every line of the learner's file, with values and steps.
    Nice,
    /// Stop only on the lines of the top level.
    Fast,
    /// Record the values each line leaves behind, without stopping.
    Trace,
}

impl DebugMode {
    /// The name used on the command line.
    pub fn as_str(self) -> &'static str {
        match self {
            DebugMode::Nice => "nice",
            DebugMode::Fast => "fast",
            DebugMode::Trace => "trace",
        }
    }
}

/// What to run.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RunRequest {
    /// A saved file to run.
    pub path: Option<String>,
    /// The source of an unsaved document.
    pub code: Option<String>,
    /// The name shown for an unsaved document.
    pub display_name: Option<String>,
    /// The interpreter to use.
    pub python: Option<String>,
    /// The words the program should receive.
    pub args: Option<Vec<String>>,
    /// How to run it.
    pub debug: Option<DebugMode>,
    /// Whether this is the interactive shell.
    pub repl: Option<bool>,
    /// One-based lines where Continue stops while debugging.
    pub breakpoints: Option<Vec<u32>>,
}

/// One stop of the debugger.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum DebugEvent {
    /// The program is waiting.
    Paused {
        line: u32,
        #[serde(default)]
        frames: Vec<crate::report::FrameInfo>,
        #[serde(default)]
        locals: Vec<crate::report::ValueInfo>,
        #[serde(default)]
        values: Vec<crate::report::ValueInfo>,
        #[serde(default)]
        steps: Vec<String>,
    },
    /// The debugger could not be attached.
    Error { message: String },
}

/// A command for the debugger.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DebugCommand {
    /// `over`, `into`, `out`, `resume` or `run_to`.
    pub action: String,
    /// The line to run to.
    #[serde(default)]
    pub line: Option<u64>,
}

/// Something that happened during a run.
///
/// The `Exited` variant is the big one, because it carries the whole error
/// report. It is built once per run, so the size costs nothing.
#[allow(clippy::large_enum_variant)]
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(
    tag = "event",
    content = "data",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum RunEvent {
    /// The program started.
    Started {
        run_id: RunId,
        python: String,
        cwd: String,
    },
    /// Some text was printed.
    Output { stream: Stream, text: String },
    /// The debugger stopped, or could not be attached.
    Debug(DebugEvent),
    /// The program is done, and its process lives on as the `>>>` shell on
    /// the program's names. Only a run with `repl` sends this; `Exited`
    /// follows when the shell ends.
    Finished {
        code: Option<i32>,
        duration_ms: u64,
        #[serde(default)]
        report: Option<ErrorReport>,
        #[serde(default)]
        variables: Option<GlobalsSnapshot>,
        #[serde(default)]
        trace: Option<TraceSnapshot>,
    },
    /// The program finished.
    Exited {
        code: Option<i32>,
        stopped: bool,
        duration_ms: u64,
        #[serde(default)]
        report: Option<ErrorReport>,
        #[serde(default)]
        variables: Option<GlobalsSnapshot>,
        #[serde(default)]
        trace: Option<TraceSnapshot>,
    },
}

/// Where the events of a run go.
pub type Sink = Arc<dyn Fn(RunEvent) + Send + Sync>;

/// What the runner decided to run.
#[derive(Clone, Debug)]
pub struct Prepared {
    pub script: PathBuf,
    pub display_name: String,
    pub cwd: PathBuf,
    pub run_dir: PathBuf,
    pub args: Vec<String>,
    pub debug: Option<DebugMode>,
    pub repl: bool,
    pub breakpoints: Vec<u32>,
}

/// Decide what to run, and write the unsaved source out if needed.
///
/// A saved file runs from its own folder, the way a terminal would. Unsaved
/// code runs from the home folder, so relative paths still make sense.
pub fn prepare(
    id: RunId,
    request: &RunRequest,
    default_cwd: Option<&Path>,
) -> std::io::Result<Prepared> {
    let path = request.path.as_deref().filter(|value| !value.is_empty());
    if let Some(path) = path
        && !Path::new(path).is_file()
    {
        return Err(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            format!("{path} does not exist"),
        ));
    }
    let code = request.code.as_deref().unwrap_or_default();
    if path.is_none() && code.len() as u64 > MAX_FILE_BYTES {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "This code is larger than 5 MB, which is too big to run in PyDE.",
        ));
    }
    let run_dir = agent::run_dir(id)?;
    let args = request
        .args
        .as_ref()
        .map(|list| list.iter().filter(|arg| !arg.is_empty()).cloned().collect())
        .unwrap_or_default();
    if let Some(path) = path {
        let script = PathBuf::from(path);
        let cwd = script
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| run_dir.clone());
        return Ok(Prepared {
            display_name: script.display().to_string(),
            script,
            cwd,
            run_dir,
            args,
            debug: request.debug,
            repl: request.repl.unwrap_or(false),
            breakpoints: request.breakpoints.clone().unwrap_or_default(),
        });
    }
    let display_name = request
        .display_name
        .clone()
        .filter(|name| !name.trim().is_empty())
        .unwrap_or_else(|| "untitled.py".into());
    let script = run_dir.join("untitled.py");
    fs::write(&script, code)?;
    let cwd = default_cwd
        .filter(|dir| dir.is_dir())
        .map(Path::to_path_buf)
        .unwrap_or_else(|| run_dir.clone());
    Ok(Prepared {
        script,
        display_name,
        cwd,
        run_dir,
        args,
        debug: request.debug,
        repl: request.repl.unwrap_or(false),
        breakpoints: request.breakpoints.clone().unwrap_or_default(),
    })
}

/// One running program.
struct ActiveRun {
    pid: u32,
    stdin: Arc<Mutex<Option<ChildStdin>>>,
    stopped: Arc<AtomicBool>,
}

/// A Python process that is warmed up and waiting for a program.
struct Warm {
    executable: String,
    child: Child,
}

/// The runs of one app instance.
#[derive(Clone, Default)]
pub struct Runs {
    inner: Arc<RunsInner>,
}

#[derive(Default)]
struct RunsInner {
    active: Mutex<HashMap<RunId, ActiveRun>>,
    /// The write half of the debugger socket, while the program is paused.
    debug_writes: Mutex<HashMap<RunId, Arc<Mutex<Option<TcpStream>>>>>,
    warm: Mutex<Option<Warm>>,
}

/// Run numbers are unique for the whole process, so two `Runs` never collide.
static NEXT_ID: AtomicU32 = AtomicU32::new(1);

fn allocate_id() -> RunId {
    NEXT_ID.fetch_add(1, Ordering::Relaxed)
}

/// A queue that keeps the output of a run within its allowance.
///
/// Both streams share one budget, and the room is reserved before the text is
/// queued. That way a slow interface cannot grow an unlimited queue, and the
/// notice about the limit always comes after the last visible text.
struct OutputQueue {
    tx: std::sync::mpsc::Sender<Queued>,
    sent: usize,
    limited: bool,
}

impl OutputQueue {
    /// Queue some text. `false` means the receiver is gone.
    fn send(&mut self, stream: Stream, mut text: String) -> bool {
        if self.limited || text.is_empty() {
            return true;
        }
        let remaining = MAX_OUTPUT_BYTES.saturating_sub(self.sent);
        let overflow = text.len() > remaining;
        if overflow {
            let mut end = remaining;
            while !text.is_char_boundary(end) {
                end = end.saturating_sub(1);
            }
            text.truncate(end);
        }
        self.sent += text.len();
        if !text.is_empty() && self.tx.send(Queued::Text(stream, text)).is_err() {
            return false;
        }
        if overflow {
            self.limited = true;
            return self
                .tx
                .send(Queued::Text(
                    Stream::System,
                    "\n[PyDE] Output limit reached (4 MB). The program is still running; further \
                     output is hidden. Press Stop to end it.\n"
                        .into(),
                ))
                .is_ok();
        }
        true
    }
}

/// What the output queue carries.
enum Queued {
    Text(Stream, String),
    /// The program is done. It travels with the text, so it comes after
    /// everything the program printed.
    Event(Box<RunEvent>),
}

/// Batch the already bounded output into about sixty events per second.
fn forward(rx: std::sync::mpsc::Receiver<Queued>, sink: Sink) {
    let mut pending: Option<(Stream, String)> = None;
    let mut deadline = Instant::now() + FLUSH_INTERVAL;
    let flush = |pending: &mut Option<(Stream, String)>| {
        if let Some((stream, text)) = pending.take() {
            sink(RunEvent::Output { stream, text });
        }
    };
    loop {
        if Instant::now() >= deadline {
            flush(&mut pending);
            deadline = Instant::now() + FLUSH_INTERVAL;
        }
        match rx.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
            Ok(Queued::Text(stream, text)) => match pending.as_mut() {
                Some((current, buffer)) if *current == stream && buffer.len() < MAX_BATCH_BYTES => {
                    buffer.push_str(&text);
                }
                _ => {
                    flush(&mut pending);
                    pending = Some((stream, text));
                }
            },
            Ok(Queued::Event(event)) => {
                flush(&mut pending);
                sink(*event);
            }
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => flush(&mut pending),
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                flush(&mut pending);
                return;
            }
        }
    }
}

/// Read one pipe and feed the queue.
fn spawn_reader(
    mut pipe: impl std::io::Read + Send + 'static,
    stream: Stream,
    output: Arc<Mutex<OutputQueue>>,
) {
    std::thread::spawn(move || {
        let mut decoder = crate::utf8::Utf8Decoder::default();
        let mut buffer = [0u8; READ_CHUNK];
        loop {
            match pipe.read(&mut buffer) {
                Ok(0) | Err(_) => break,
                Ok(count) => {
                    let text = decoder.push(&buffer[..count]);
                    if text.is_empty() {
                        continue;
                    }
                    let mut queue = output.lock().unwrap_or_else(|error| error.into_inner());
                    if !queue.send(stream, text) {
                        break;
                    }
                }
            }
        }
        let rest = decoder.finish();
        if !rest.is_empty() {
            let mut queue = output.lock().unwrap_or_else(|error| error.into_inner());
            queue.send(stream, rest);
        }
    });
}

impl Runs {
    /// Start the interpreter of the given path, with the given arguments.
    fn spawn_python(
        executable: &str,
        extra: &[std::ffi::OsString],
        cwd: &Path,
    ) -> std::io::Result<Child> {
        let mut command = Command::new(executable);
        command
            .arg("-u")
            .args(["-X", "utf8"])
            .args(extra)
            .current_dir(cwd)
            .env("PYTHONUNBUFFERED", "1")
            .env("PYTHONIOENCODING", "utf-8")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        hide_console(&mut command);
        new_process_group(&mut command);
        die_with_parent(&mut command);
        let child = spawn_child(command)?;
        attach_to_parent_job(child.id());
        Ok(child)
    }

    /// The interpreter a run would use.
    pub fn interpreter(
        &self,
        cache: &PythonCache,
        preferred: Option<&str>,
    ) -> Result<String, String> {
        cache.resolve(preferred).map(|info| info.executable)
    }

    /// Start a program and report everything that happens to `sink`.
    pub fn start(
        &self,
        cache: &PythonCache,
        request: RunRequest,
        default_cwd: Option<&Path>,
        sink: Sink,
    ) -> Result<RunId, String> {
        let id = allocate_id();
        let python = cache.resolve(request.python.as_deref())?;
        let prepared = prepare(id, &request, default_cwd).map_err(|error| error.to_string())?;

        let report_path = prepared.run_dir.join("report.json");
        let variables_path = prepared.run_dir.join("variables.json");
        let trace_path = prepared.run_dir.join("trace.json");

        // The desktop owns the listening socket, so the agent never prints
        // anything to stdout that would have to be filtered out of the
        // learner's own output.
        let debug_listener = match prepared.debug {
            Some(DebugMode::Nice) | Some(DebugMode::Fast) => {
                Some(open_debug_listener().map_err(|error| error.to_string())?)
            }
            _ => None,
        };
        let debug_port = debug_listener
            .as_ref()
            .map(|listener| listener.local_addr().map(|a| a.port()))
            .transpose()
            .map_err(|error| error.to_string())?;
        // The shell after the program says through here that the program is
        // done, because its process does not end.
        let notify_listener = if prepared.repl {
            Some(open_debug_listener().map_err(|error| error.to_string())?)
        } else {
            None
        };
        let notify_port = notify_listener
            .as_ref()
            .map(|listener| listener.local_addr().map(|a| a.port()))
            .transpose()
            .map_err(|error| error.to_string())?;

        let mut args: Vec<std::ffi::OsString> = vec![
            "--report".into(),
            report_path.clone().into(),
            "--globals".into(),
            variables_path.clone().into(),
            "--display-name".into(),
            prepared.display_name.clone().into(),
        ];
        match prepared.debug {
            Some(DebugMode::Nice) => {
                args.extend(["--debug".into(), "nice".into()]);
            }
            Some(DebugMode::Fast) => {
                args.extend(["--debug".into(), "fast".into()]);
            }
            Some(DebugMode::Trace) => {
                args.extend(["--trace".into(), trace_path.clone().into()]);
            }
            None => {}
        }
        if let Some(port) = debug_port {
            args.extend(["--debug-port".into(), port.to_string().into()]);
            if !prepared.breakpoints.is_empty() {
                let lines: Vec<String> = prepared.breakpoints.iter().map(u32::to_string).collect();
                args.extend(["--breakpoints".into(), lines.join(",").into()]);
            }
        }
        if prepared.repl {
            args.push("--repl".into());
        }
        if let Some(port) = notify_port {
            args.extend(["--notify-port".into(), port.to_string().into()]);
        }
        args.push("--".into());
        args.push(prepared.script.clone().into());
        args.extend(prepared.args.iter().map(std::ffi::OsString::from));

        let started = Instant::now();
        let script = agent::script().map_err(|error| error.to_string())?;
        let runner_arg = script.clone().into_os_string();

        // Use the warm process when one is ready, so Run does not pay for
        // Python's start-up.
        let mut child = match self.take_warm(&python, &prepared.cwd, &args) {
            Some(child) => child,
            None => {
                let mut extra = vec![runner_arg];
                extra.extend(args.iter().cloned());
                Self::spawn_python(&python.executable, &extra, &prepared.cwd)
                    .map_err(|error| format!("Could not start Python: {error}"))?
            }
        };

        // Get the next one ready while this program runs.
        self.prewarm(python.clone());

        let pid = child.id();
        let stdin = Arc::new(Mutex::new(child.stdin.take()));
        let stopped = Arc::new(AtomicBool::new(false));

        {
            let mut active = self.lock();
            active.insert(
                id,
                ActiveRun {
                    pid,
                    stdin: stdin.clone(),
                    stopped: stopped.clone(),
                },
            );
        }

        sink(RunEvent::Started {
            run_id: id,
            python: python.version.clone(),
            cwd: prepared.cwd.display().to_string(),
        });

        let (tx, rx) = std::sync::mpsc::channel();
        let output = Arc::new(Mutex::new(OutputQueue {
            tx,
            sent: 0,
            limited: false,
        }));

        let stdout = child.stdout.take();
        let stderr = child.stderr.take();
        if let Some(stdout) = stdout {
            spawn_reader(stdout, Stream::Stdout, output.clone());
        }
        if let Some(stderr) = stderr {
            spawn_reader(stderr, Stream::Stderr, output.clone());
        }

        let forward_sink = sink.clone();
        let forwarder = std::thread::spawn(move || forward(rx, forward_sink));

        if let Some(listener) = notify_listener {
            let output = output.clone();
            let paths = [
                report_path.clone(),
                variables_path.clone(),
                trace_path.clone(),
            ];
            std::thread::spawn(move || wait_until_done(listener, started, paths, output));
        }

        if let Some(listener) = debug_listener {
            let runs = self.clone();
            let sink = sink.clone();
            std::thread::spawn(move || read_debug_channel(listener, id, runs, sink));
        }

        let runs = self.clone();
        let sink = sink.clone();
        let run_dir = prepared.run_dir.clone();
        std::thread::spawn(move || {
            let code = child.wait().ok().and_then(|status| status.code());
            // A shell that ended before it said the program was done leaves
            // its waiter listening; an empty connection lets it go.
            if let Some(port) = notify_port {
                TcpStream::connect(("127.0.0.1", port)).ok();
            }
            {
                let mut active = runs.lock();
                active.remove(&id);
            }
            runs.drop_debug_writer(id);

            // A background child can hold the output pipes open. Give the
            // output a moment to arrive, then finish anyway.
            let deadline = Instant::now() + DRAIN_GRACE;
            while !forwarder.is_finished() && Instant::now() < deadline {
                std::thread::sleep(Duration::from_millis(10));
            }
            if forwarder.is_finished() {
                let _ = forwarder.join();
            }

            let report = read_json(&report_path);
            let variables = read_json(&variables_path);
            let trace = read_json(&trace_path);
            agent::remove_run_dir(&run_dir);

            sink(RunEvent::Exited {
                code,
                stopped: stopped.load(Ordering::SeqCst),
                duration_ms: u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX),
                report,
                variables,
                trace,
            });
        });

        Ok(id)
    }

    /// Write a line to the program's input.
    pub fn send_input(&self, id: RunId, text: &str) -> Result<(), String> {
        let stdin = self.stdin_of(id)?;
        let mut guard = stdin.lock().unwrap_or_else(|error| error.into_inner());
        let pipe = guard
            .as_mut()
            .ok_or_else(|| "Input is closed for this program.".to_string())?;
        pipe.write_all(text.as_bytes())
            .and_then(|()| pipe.flush())
            .map_err(|error| format!("The program is no longer reading input: {error}"))
    }

    /// Close the program's input, the way `Ctrl+D` does.
    pub fn close_input(&self, id: RunId) -> Result<(), String> {
        let stdin = self.stdin_of(id)?;
        let mut guard = stdin.lock().unwrap_or_else(|error| error.into_inner());
        guard.take();
        Ok(())
    }

    /// Stop the program and everything it started.
    pub fn stop(&self, id: RunId) -> Result<(), String> {
        // Take the process id under the lock, then kill outside it: a slow
        // kill must not block input or a second Stop.
        let pid = {
            let active = self.lock();
            let run = active
                .get(&id)
                .ok_or_else(|| "This program has already finished.".to_string())?;
            run.stopped.store(true, Ordering::SeqCst);
            run.pid
        };
        kill_tree(pid)
    }

    /// Send a command to the debugger.
    pub fn send_debug_command(&self, id: RunId, command: &DebugCommand) -> Result<(), String> {
        let writer = {
            let writes = self
                .inner
                .debug_writes
                .lock()
                .unwrap_or_else(|error| error.into_inner());
            writes.get(&id).cloned().ok_or_else(|| {
                "The debugger is not waiting at a pause point at the moment.".to_string()
            })?
        };
        let mut pipe = writer.lock().unwrap_or_else(|error| error.into_inner());
        let stream = pipe
            .as_mut()
            .ok_or_else(|| "The debugger is no longer attached.".to_string())?;
        let payload = serde_json::to_string(command).unwrap_or_default();
        stream
            .write_all(payload.as_bytes())
            .and_then(|()| stream.write_all(b"\n"))
            .and_then(|()| stream.flush())
            .map_err(|_| {
                *pipe = None;
                "The debugger went away; the program keeps running without pause points."
                    .to_string()
            })
    }

    /// Stop every running program.
    pub fn stop_all(&self) {
        let pids: Vec<u32> = {
            let active = self.lock();
            active
                .values()
                .map(|run| {
                    run.stopped.store(true, Ordering::SeqCst);
                    run.pid
                })
                .collect()
        };
        for pid in pids {
            let _ = kill_tree(pid);
        }
        if let Some(warm) = self.warm_slot().take() {
            discard_warm(warm);
        }
    }

    /// The process ids of everything that is running.
    pub fn running_pids(&self) -> Vec<u32> {
        self.lock().values().map(|run| run.pid).collect()
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<RunId, ActiveRun>> {
        self.inner
            .active
            .lock()
            .unwrap_or_else(|error| error.into_inner())
    }

    fn warm_slot(&self) -> std::sync::MutexGuard<'_, Option<Warm>> {
        self.inner
            .warm
            .lock()
            .unwrap_or_else(|error| error.into_inner())
    }

    /// Clone the input handle, so a slow write never holds the run lock.
    fn stdin_of(&self, id: RunId) -> Result<Arc<Mutex<Option<ChildStdin>>>, String> {
        self.lock()
            .get(&id)
            .map(|run| run.stdin.clone())
            .ok_or_else(|| "This program has already finished.".to_string())
    }

    fn drop_debug_writer(&self, id: RunId) {
        let mut writes = self
            .inner
            .debug_writes
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        writes.remove(&id);
    }

    /// Start a waiting agent in the background, unless one is ready.
    pub fn prewarm(&self, python: PythonInfo) {
        let runs = self.clone();
        std::thread::spawn(move || {
            {
                let mut slot = runs.warm_slot();
                if let Some(warm) = slot.as_mut() {
                    if warm.executable == python.executable
                        && matches!(warm.child.try_wait(), Ok(None))
                    {
                        return;
                    }
                    if let Some(warm) = slot.take() {
                        discard_warm(warm);
                    }
                }
            }
            let child = agent::script().and_then(|script| {
                Runs::spawn_python(
                    &python.executable,
                    &[script.into_os_string(), "--wait".into()],
                    &agent::base_dir().unwrap_or_else(|_| PathBuf::from(".")),
                )
            });
            if let Ok(child) = child {
                let mut slot = runs.warm_slot();
                if let Some(old) = slot.replace(Warm {
                    executable: python.executable,
                    child,
                }) {
                    discard_warm(old); // two prewarms raced; keep one
                }
            }
        });
    }

    /// Hand the waiting agent its program, if one is ready for this
    /// interpreter. `None` means a cold start.
    fn take_warm(
        &self,
        python: &PythonInfo,
        cwd: &Path,
        args: &[std::ffi::OsString],
    ) -> Option<Child> {
        let mut warm = self.warm_slot().take()?;
        let usable =
            warm.executable == python.executable && matches!(warm.child.try_wait(), Ok(None));
        let argv: Option<Vec<&str>> = args.iter().map(|arg| arg.to_str()).collect();
        let (true, Some(argv), Some(cwd)) = (usable, argv, cwd.to_str()) else {
            discard_warm(warm);
            return None;
        };
        let request = serde_json::json!({ "cwd": cwd, "argv": argv }).to_string() + "\n";
        let Some(stdin) = warm.child.stdin.as_mut() else {
            discard_warm(warm);
            return None;
        };
        if stdin
            .write_all(request.as_bytes())
            .and_then(|()| stdin.flush())
            .is_err()
        {
            discard_warm(warm);
            return None;
        }
        Some(warm.child)
    }
}

/// Kill a waiting agent and reap it without blocking the interface.
fn discard_warm(mut warm: Warm) {
    let _ = warm.child.kill();
    std::thread::spawn(move || {
        let _ = warm.child.wait();
    });
}

/// Read a JSON file, ignoring anything that is not there.
fn read_json<T: serde::de::DeserializeOwned>(path: &Path) -> Option<T> {
    fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
}

/// Open the socket the debugger will use.
fn open_debug_listener() -> std::io::Result<TcpListener> {
    TcpListener::bind(("127.0.0.1", 0))
}

/// Waits for the agent to say the program is done, then queues `Finished`
/// behind the program's output.
fn wait_until_done(
    listener: TcpListener,
    started: Instant,
    [report, variables, trace]: [PathBuf; 3],
    output: Arc<Mutex<OutputQueue>>,
) {
    let Ok((stream, _)) = listener.accept() else {
        return;
    };
    let mut line = String::new();
    if BufReader::new(&stream).read_line(&mut line).is_err() {
        return;
    }
    let Ok(message) = serde_json::from_str::<serde_json::Value>(line.trim()) else {
        return;
    };
    let code = message
        .get("code")
        .and_then(serde_json::Value::as_i64)
        .and_then(|code| i32::try_from(code).ok());
    let duration_ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
    // The agent flushed its output before it wrote; give the readers a
    // moment to take the last of it from the pipes.
    std::thread::sleep(Duration::from_millis(40));
    let event = RunEvent::Finished {
        code,
        duration_ms,
        report: read_json(&report),
        variables: read_json(&variables),
        trace: read_json(&trace),
    };
    {
        let queue = output.lock().unwrap_or_else(|error| error.into_inner());
        queue.tx.send(Queued::Event(Box::new(event))).ok();
    }
    // Only now may the shell print its first `>>>`, so the prompt comes
    // after the news that the program is done.
    (&stream).write_all(b"go\n").ok();
}

/// Read the debugger channel until the program ends.
fn read_debug_channel(listener: TcpListener, id: RunId, runs: Runs, sink: Sink) {
    let Ok((stream, _)) = listener.accept() else {
        sink(RunEvent::Debug(DebugEvent::Error {
            message: "The debugger could not connect; the program runs without pause points."
                .into(),
        }));
        return;
    };
    let reader_stream = match stream.try_clone() {
        Ok(clone) => clone,
        Err(_) => return,
    };
    {
        let mut writes = runs
            .inner
            .debug_writes
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        writes.insert(id, Arc::new(Mutex::new(Some(stream))));
    }
    let mut reader = BufReader::new(reader_stream);
    let mut line = String::new();
    loop {
        line.clear();
        match reader.read_line(&mut line) {
            Ok(0) | Err(_) => break,
            Ok(_) => {
                let trimmed = line.trim();
                if trimmed.is_empty() {
                    continue;
                }
                match serde_json::from_str::<serde_json::Value>(trimmed) {
                    Ok(value) => {
                        let event = match serde_json::from_value::<DebugEvent>(value) {
                            Ok(event) => event,
                            Err(_) => continue,
                        };
                        sink(RunEvent::Debug(event));
                    }
                    Err(_) => continue,
                }
            }
        }
    }
    runs.drop_debug_writer(id);
}

/// A long-lived Python helper that answers questions about the standard
/// library.
///
/// One process serves every question, so a completion list never costs a
/// process start.
pub struct ToolsServer {
    state: Mutex<ToolsState>,
    executable: String,
}

struct ToolsState {
    child: Option<Child>,
    /// Kept between questions, so no answer is ever lost in a buffer.
    reader: Option<BufReader<std::process::ChildStdout>>,
}

impl ToolsServer {
    /// Start the helper for one interpreter.
    pub fn start(python: &PythonInfo) -> Result<Self, String> {
        let script = agent::script().map_err(|error| error.to_string())?;
        let mut command = Command::new(&python.executable);
        command
            .arg("-I")
            .args(["-X", "utf8"])
            .arg(&script)
            .arg("--serve")
            .env("PYTHONIOENCODING", "utf-8")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        hide_console(&mut command);
        let mut child = command.spawn().map_err(|error| error.to_string())?;
        // The helper answers on stdout; the learner's own program never runs
        // in this process.
        let reader = child.stdout.take().map(BufReader::new);
        Ok(ToolsServer {
            state: Mutex::new(ToolsState {
                child: Some(child),
                reader,
            }),
            executable: python.executable.clone(),
        })
    }

    /// Ask one question and read the answer.
    pub fn ask(&self, request: &serde_json::Value) -> Result<serde_json::Value, String> {
        let mut state = self.state.lock().unwrap_or_else(|error| error.into_inner());
        let Some(child) = state.child.as_mut() else {
            return Err("The helper is not running.".into());
        };
        let Some(stdin) = child.stdin.as_mut() else {
            return Err("The helper is not running.".into());
        };
        let line = request.to_string() + "\n";
        stdin
            .write_all(line.as_bytes())
            .and_then(|()| stdin.flush())
            .map_err(|error| error.to_string())?;
        let Some(reader) = state.reader.as_mut() else {
            return Err("The helper is not running.".into());
        };
        let mut answer = String::new();
        reader
            .read_line(&mut answer)
            .map_err(|error| error.to_string())?;
        serde_json::from_str(answer.trim()).map_err(|error| error.to_string())
    }

    /// The interpreter this helper belongs to.
    pub fn executable(&self) -> &str {
        &self.executable
    }
}

impl Drop for ToolsServer {
    fn drop(&mut self) {
        let mut state = self.state.lock().unwrap_or_else(|error| error.into_inner());
        if let Some(mut child) = state.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refuses_unsaved_code_over_the_size_limit() {
        let request = RunRequest {
            code: Some("x".repeat(6 * 1024 * 1024)),
            display_name: Some("untitled.py".into()),
            ..Default::default()
        };
        let error = prepare(80_001, &request, None).expect_err("refuses");
        assert!(error.to_string().contains("5 MB"), "{error}");
    }

    #[test]
    fn a_saved_file_runs_from_its_own_folder() {
        let dir = tempfile::tempdir().expect("temp dir");
        let script = dir.path().join("main.py");
        fs::write(&script, "print(1)\n").expect("writes");
        let request = RunRequest {
            path: Some(script.display().to_string()),
            ..Default::default()
        };
        let prepared = prepare(80_002, &request, None).expect("prepares");
        assert_eq!(prepared.cwd, dir.path());
        assert_eq!(prepared.script, script);
        agent::remove_run_dir(&prepared.run_dir);
    }

    #[test]
    fn unsaved_code_is_written_into_the_run_folder() {
        let dir = tempfile::tempdir().expect("temp dir");
        let request = RunRequest {
            code: Some("print('hi')\n".into()),
            display_name: Some("untitled.py".into()),
            ..Default::default()
        };
        let prepared = prepare(80_003, &request, Some(dir.path())).expect("prepares");
        assert_eq!(prepared.cwd, dir.path());
        assert_eq!(
            fs::read_to_string(&prepared.script).expect("reads"),
            "print('hi')\n"
        );
        agent::remove_run_dir(&prepared.run_dir);
    }

    #[test]
    fn empty_words_are_dropped() {
        let request = RunRequest {
            code: Some("pass".into()),
            args: Some(vec!["a".into(), String::new(), "b".into()]),
            ..Default::default()
        };
        let prepared = prepare(80_004, &request, None).expect("prepares");
        assert_eq!(prepared.args, vec!["a".to_string(), "b".to_string()]);
        agent::remove_run_dir(&prepared.run_dir);
    }

    #[test]
    fn the_output_queue_stops_at_its_allowance() {
        let (tx, rx) = std::sync::mpsc::channel();
        let mut queue = OutputQueue {
            tx,
            sent: 0,
            limited: false,
        };
        let block = "x".repeat(1024 * 1024);
        for _ in 0..5 {
            queue.send(Stream::Stdout, block.clone());
        }
        let mut text = String::new();
        let mut notice = false;
        while let Ok(Queued::Text(_, chunk)) = rx.try_recv() {
            if chunk.contains("Output limit reached") {
                notice = true;
            }
            text.push_str(&chunk);
        }
        assert!(notice, "the learner is told");
        assert!(text.len() <= MAX_OUTPUT_BYTES + 200, "{}", text.len());
    }

    #[test]
    fn the_output_queue_never_mixes_streams_in_one_batch() {
        let (tx, rx) = std::sync::mpsc::channel();
        let mut queue = OutputQueue {
            tx,
            sent: 0,
            limited: false,
        };
        queue.send(Stream::Stdout, "a".into());
        queue.send(Stream::Stderr, "b".into());
        let stream = |item| match item {
            Queued::Text(stream, _) => stream,
            Queued::Event(_) => panic!("only text was queued"),
        };
        assert_eq!(stream(rx.try_recv().expect("one")), Stream::Stdout);
        assert_eq!(stream(rx.try_recv().expect("two")), Stream::Stderr);
    }

    #[test]
    fn a_run_of_a_real_program_reports_its_output() {
        let Some(python) = crate::python::find_python(None).ok() else {
            eprintln!("no Python available; skipping");
            return;
        };
        let cache = PythonCache::default();
        let runs = Runs::default();
        let (tx, rx) = std::sync::mpsc::channel();
        let sink: Sink = Arc::new(move |event| {
            let _ = tx.send(event);
        });
        let dir = tempfile::tempdir().expect("temp dir");
        let script = dir.path().join("main.py");
        fs::write(&script, "print('hello from pyde')\n").expect("writes");
        let request = RunRequest {
            path: Some(script.display().to_string()),
            python: Some(python.executable.clone()),
            ..Default::default()
        };
        let id = runs
            .start(&cache, request, Some(dir.path()), sink)
            .expect("starts");
        let mut text = String::new();
        let mut exited = false;
        for _ in 0..600 {
            let Ok(event) = rx.recv_timeout(Duration::from_millis(50)) else {
                continue;
            };
            match event {
                RunEvent::Output { text: chunk, .. } => text.push_str(&chunk),
                RunEvent::Exited { code, .. } => {
                    assert_eq!(code, Some(0));
                    exited = true;
                    break;
                }
                _ => {}
            }
        }
        assert!(exited, "the program finished");
        assert!(text.contains("hello from pyde"), "{text}");
        let _ = id;
    }

    #[test]
    fn a_crash_produces_a_report() {
        let Some(python) = crate::python::find_python(None).ok() else {
            eprintln!("no Python available; skipping");
            return;
        };
        let cache = PythonCache::default();
        let runs = Runs::default();
        let (tx, rx) = std::sync::mpsc::channel();
        let sink: Sink = Arc::new(move |event| {
            let _ = tx.send(event);
        });
        let dir = tempfile::tempdir().expect("temp dir");
        let script = dir.path().join("main.py");
        fs::write(&script, "print(nme)\n").expect("writes");
        let request = RunRequest {
            path: Some(script.display().to_string()),
            python: Some(python.executable.clone()),
            ..Default::default()
        };
        runs.start(&cache, request, Some(dir.path()), sink)
            .expect("starts");
        let mut report = None;
        for _ in 0..600 {
            let Ok(event) = rx.recv_timeout(Duration::from_millis(50)) else {
                continue;
            };
            if let RunEvent::Exited { report: value, .. } = event {
                report = value;
                break;
            }
        }
        let report = report.expect("a report");
        assert_eq!(report.error_type, "NameError");
        assert_eq!(report.line, Some(1));
    }

    #[test]
    fn a_program_ends_into_a_shell_on_its_names() {
        let Some(python) = crate::python::find_python(None).ok() else {
            eprintln!("no Python available; skipping");
            return;
        };
        let runs = Runs::default();
        let (tx, rx) = std::sync::mpsc::channel();
        let sink: Sink = Arc::new(move |event| {
            let _ = tx.send(event);
        });
        let dir = tempfile::tempdir().expect("temp dir");
        let script = dir.path().join("main.py");
        fs::write(&script, "score = 7\nprint('ran')\n").expect("writes");
        let request = RunRequest {
            path: Some(script.display().to_string()),
            python: Some(python.executable.clone()),
            repl: Some(true),
            ..Default::default()
        };
        let id = runs
            .start(&PythonCache::default(), request, Some(dir.path()), sink)
            .expect("starts");
        let mut seen = Vec::new();
        let mut asked = false;
        for _ in 0..600 {
            let Ok(event) = rx.recv_timeout(Duration::from_millis(50)) else {
                continue;
            };
            match event {
                RunEvent::Output { text, .. } => seen.push(text),
                RunEvent::Finished {
                    code, variables, ..
                } => {
                    assert_eq!(code, Some(0));
                    let names = variables.expect("the program's names").variables;
                    assert!(names.iter().any(|value| value.name == "score"));
                    seen.push("<finished>".into());
                    runs.send_input(id, "score * 6\n").expect("the shell reads");
                    asked = true;
                }
                RunEvent::Exited { stopped, .. } => {
                    assert!(stopped);
                    break;
                }
                _ => {}
            }
            if asked && seen.concat().contains("42") {
                runs.stop(id).expect("stops");
            }
        }
        let seen = seen.concat();
        let ran = seen.find("ran").expect("the program printed");
        let finished = seen.find("<finished>").expect("the program ended");
        let prompt = seen.find(">>>").expect("the shell prompted");
        assert!(ran < finished && finished < prompt, "{seen}");
        assert!(seen.contains("42"), "{seen}");
    }

    #[test]
    fn the_helper_answers_questions() {
        let Some(python) = crate::python::find_python(None).ok() else {
            eprintln!("no Python available; skipping");
            return;
        };
        let tools = ToolsServer::start(&python).expect("starts");
        let answer = tools
            .ask(&serde_json::json!({"kind": "members", "module": "math"}))
            .expect("answers");
        let names: Vec<String> = serde_json::from_value(answer).expect("a list");
        assert!(names.contains(&"sqrt".to_string()), "{names:?}");
    }
}
