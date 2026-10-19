//! Running learner programs.
//!
//! Every Run starts a fresh Python process (`pyde_runner.py` wrapping the
//! learner's script), streams stdout/stderr to the UI in small batches, forwards
//! typed input to stdin, and on exit hands the UI the JSON error report written
//! by the runner. Stop kills the whole process tree.
//!
//! The core (`Runs`) does not depend on Tauri so it can be tested with a plain
//! closure as the event sink; the `#[tauri::command]` functions are thin wrappers.

use std::collections::HashMap;
use std::ffi::OsString;
use std::fs;
use std::io::{self, BufRead, Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use tauri::Manager;
use tauri::ipc::Channel;

use crate::process::{
    attach_to_parent_job, die_with_parent, hide_console, kill_tree, new_process_group,
    process_alive, spawn_child,
};
use crate::python::{PythonCache, PythonInfo};
use crate::utf8::Utf8Decoder;

pub type RunId = u32;

const RUNNER_SOURCE: &str = include_str!("../../python/pyde_runner.py");
/// Output beyond this is dropped (the program keeps running) so an endless `print` loop cannot freeze the UI.
const MAX_OUTPUT_BYTES: usize = 4 * 1024 * 1024;
const FLUSH_INTERVAL: Duration = Duration::from_millis(16);
const MAX_BATCH_BYTES: usize = 64 * 1024;
const READ_CHUNK: usize = 8 * 1024;
/// How long to wait for output pipes after the process exits (a background child may keep them open).
const DRAIN_GRACE: Duration = Duration::from_secs(2);

#[derive(Deserialize, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct RunRequest {
    /// A saved file to run. The UI saves before running, like Thonny.
    pub path: Option<String>,
    /// Source of an unsaved ("untitled") document.
    pub code: Option<String>,
    /// Name shown in tracebacks for unsaved code, e.g. `untitled.py`.
    pub display_name: Option<String>,
    /// Interpreter chosen in settings; `None` means auto-detect.
    pub python: Option<String>,
    /// Words for the program's `sys.argv` ("Program arguments" in the View menu).
    pub args: Option<Vec<String>>,
    /// `nice`/`fast` = step debugger, `trace` = record values per line, `None` = plain run.
    pub debug: Option<String>,
    /// The Shell tab: run the code, then keep an interactive prompt on its names.
    pub repl: Option<bool>,
}

#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Stream {
    Stdout,
    Stderr,
    /// Messages from PyDE itself, e.g. "output limit reached".
    System,
}

#[derive(Serialize, Clone, Debug)]
#[serde(
    tag = "event",
    content = "data",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum RunEvent {
    Started {
        run_id: RunId,
        python: String,
        cwd: String,
    },
    Output {
        stream: Stream,
        text: String,
    },
    /// One debugger stop (or a debugger problem): a JSON payload from the runner.
    Debug(serde_json::Value),
    Exited {
        code: Option<i32>,
        stopped: bool,
        duration_ms: u64,
        /// Parsed `report.json` from the runner, if the program crashed.
        report: Option<serde_json::Value>,
        /// Top-level variable values from the runner (`variables.json`), the Variables view's data.
        variables: Option<serde_json::Value>,
        /// Per-line recorded values from the runner (`trace.json`), the Bird's eye view's data.
        trace: Option<serde_json::Value>,
    },
}

pub type Sink = Arc<dyn Fn(RunEvent) + Send + Sync>;

/// A program ready to start.
#[derive(Debug)]
pub struct Prepared {
    pub script: PathBuf,
    pub display_name: String,
    pub cwd: PathBuf,
    pub run_dir: PathBuf,
    /// Extra words after the script name; the program reads them in `sys.argv[1:]`.
    pub args: Vec<String>,
    /// `nice`/`fast`/`trace` when the Run menu asked for the debugger or a trace run.
    pub debug: Option<String>,
    /// Keep an interactive prompt open afterwards (the Shell tab).
    pub repl: bool,
}

/// What the stdout reader needs to catch the debugger's announce line.
struct DebugSpawn {
    runs: Runs,
    id: RunId,
    sink: Sink,
}

enum DebugWatch {
    /// Waiting for the `@PYDE_DEBUG <port>` line to be complete. Windows pipes
    /// can split the announce anywhere, even inside the prefix, so the bytes
    /// that arrived before its newline are held here and never shipped on.
    Armed { spawn: DebugSpawn, held: String },
    /// Not a debug run, or the announce is over.
    Off,
}

/// The line the runner prints before exec'ing the program in debug mode.
const DEBUG_PORT_PREFIX: &str = "@PYDE_DEBUG ";

/// A runner started ahead of time (`--wait`), so the next Run skips Python's
/// start-up. It is only used with the interpreter it was started with.
struct Warm {
    executable: String,
    child: Child,
}

fn discard_warm(mut warm: Warm) {
    let _ = warm.child.kill();
    // Killing alone leaves a zombie on Unix; reap without blocking the UI.
    thread::spawn(move || {
        let _ = warm.child.wait();
    });
}

struct ActiveRun {
    pid: u32,
    stdin: Arc<Mutex<Option<ChildStdin>>>,
    stopped: Arc<AtomicBool>,
}

/// Process-wide so every run gets its own temp folder, even with several `Runs` (tests).
static NEXT_ID: AtomicU32 = AtomicU32::new(1);

#[derive(Default)]
struct RunsInner {
    active: Mutex<HashMap<RunId, ActiveRun>>,
    /// Write half of the debugger socket per run, when the runner is paused.
    debug_writes: Mutex<HashMap<RunId, Arc<Mutex<Option<TcpStream>>>>>,
    warm: Mutex<Option<Warm>>,
}

/// All running programs. Cheap to clone; clones share state.
#[derive(Clone, Default)]
pub struct Runs {
    inner: Arc<RunsInner>,
}

impl Runs {
    pub fn allocate_id(&self) -> RunId {
        NEXT_ID.fetch_add(1, Ordering::Relaxed)
    }

    pub fn start(
        &self,
        id: RunId,
        python: &PythonInfo,
        prepared: Prepared,
        sink: Sink,
    ) -> io::Result<RunId> {
        let report_path = prepared.run_dir.join("report.json");
        let variables_path = prepared.run_dir.join("variables.json");
        let trace_path = prepared.run_dir.join("trace.json");

        let mut args: Vec<OsString> = vec![
            "--report".into(),
            report_path.clone().into(),
            "--globals".into(),
            variables_path.clone().into(),
            "--display-name".into(),
            prepared.display_name.clone().into(),
        ];
        match prepared.debug.as_deref() {
            Some(mode @ ("nice" | "fast")) => args.extend(["--debug".into(), mode.into()]),
            Some("trace") => args.extend(["--trace".into(), trace_path.clone().into()]),
            _ => {}
        }
        if prepared.repl {
            args.push("--repl".into());
        }
        args.push("--".into());
        args.push(prepared.script.clone().into());
        args.extend(prepared.args.iter().map(OsString::from));

        let started = Instant::now();
        let spawned = match self.take_warm(python, &prepared.cwd, &args) {
            Some(child) => Ok(child),
            None => runner_script().and_then(|runner| {
                let mut extra = vec![runner.into_os_string()];
                extra.extend(args);
                spawn_python(&python.executable, &extra, &prepared.cwd)
            }),
        };
        let mut child = match spawned {
            Ok(child) => child,
            Err(error) => {
                let _ = fs::remove_dir_all(&prepared.run_dir);
                return Err(error);
            }
        };
        // Get the next one ready while this program runs.
        self.prewarm(python.clone());
        let stdout = child.stdout.take().expect("stdout is piped");
        let stderr = child.stderr.take().expect("stderr is piped");
        let stdin = Arc::new(Mutex::new(child.stdin.take()));
        let stopped = Arc::new(AtomicBool::new(false));

        self.lock().insert(
            id,
            ActiveRun {
                pid: child.id(),
                stdin,
                stopped: stopped.clone(),
            },
        );
        sink(RunEvent::Started {
            run_id: id,
            python: python.version.clone(),
            cwd: prepared.cwd.display().to_string(),
        });

        let (tx, rx) = mpsc::channel::<(Stream, String)>();
        let output = Arc::new(Mutex::new(OutputQueue {
            tx,
            sent: 0,
            limited: false,
        }));
        let watch =
            matches!(prepared.debug.as_deref(), Some("nice") | Some("fast")).then(|| DebugSpawn {
                runs: self.clone(),
                id,
                sink: sink.clone(),
            });
        spawn_reader(stdout, Stream::Stdout, output.clone(), watch);
        spawn_reader(stderr, Stream::Stderr, output, None);
        let forward_sink = sink.clone();
        let forwarder = thread::spawn(move || forward(rx, forward_sink));

        let runs = self.clone();
        thread::spawn(move || {
            let code = child.wait().ok().and_then(|status| status.code());
            runs.lock().remove(&id);
            runs.drop_debug_writer(&id);
            let deadline = Instant::now() + DRAIN_GRACE;
            while !forwarder.is_finished() && Instant::now() < deadline {
                thread::sleep(Duration::from_millis(10));
            }
            if forwarder.is_finished() {
                let _ = forwarder.join();
            }
            let report = fs::read_to_string(&report_path)
                .ok()
                .and_then(|text| serde_json::from_str(&text).ok());
            let variables = fs::read_to_string(&variables_path)
                .ok()
                .and_then(|text| serde_json::from_str(&text).ok());
            let trace = fs::read_to_string(&trace_path)
                .ok()
                .and_then(|text| serde_json::from_str(&text).ok());
            let _ = fs::remove_dir_all(&prepared.run_dir);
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

    pub fn send_input(&self, id: RunId, text: &str) -> Result<(), String> {
        let stdin = self.stdin_of(id)?;
        let mut guard = stdin.lock().unwrap_or_else(|e| e.into_inner());
        let pipe = guard.as_mut().ok_or("Input is closed for this program.")?;
        pipe.write_all(text.as_bytes())
            .and_then(|()| pipe.flush())
            .map_err(|_| "The program is no longer reading input.".to_string())
    }

    /// Send end-of-file, like Ctrl+D in a terminal.
    pub fn close_input(&self, id: RunId) -> Result<(), String> {
        let stdin = self.stdin_of(id)?;
        stdin.lock().unwrap_or_else(|e| e.into_inner()).take();
        Ok(())
    }

    pub fn stop(&self, id: RunId) -> Result<(), String> {
        // Copy the pid and flag the stop under the lock, then kill outside it:
        // a slow taskkill must not block input or a second Stop.
        let pid = {
            let active = self.lock();
            let run = active
                .get(&id)
                .ok_or("This program has already finished.")?;
            run.stopped.store(true, Ordering::SeqCst);
            run.pid
        };
        kill_tree(pid)
    }

    /// Kill everything still running; used when the app exits.
    pub fn stop_all(&self) {
        for run in self.lock().values() {
            run.stopped.store(true, Ordering::SeqCst);
            let _ = kill_tree(run.pid);
        }
        if let Some(warm) = self.warm_slot().take() {
            discard_warm(warm);
        }
    }

    /// Start a waiting runner for `python` in the background, unless one is ready.
    pub fn prewarm(&self, python: PythonInfo) {
        let runs = self.clone();
        thread::spawn(move || {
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
            let child = runner_script().and_then(|runner| {
                spawn_python(
                    &python.executable,
                    &[runner.into_os_string(), "--wait".into()],
                    &base_dir()?,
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

    /// Hand the waiting runner its program, if one is ready for this interpreter.
    /// `None` (cold start) when there is none, it died, or an argument is not UTF-8.
    fn take_warm(&self, python: &PythonInfo, cwd: &Path, args: &[OsString]) -> Option<Child> {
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

    fn warm_slot(&self) -> std::sync::MutexGuard<'_, Option<Warm>> {
        self.inner.warm.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Send one step command to the paused program's debugger channel.
    pub fn send_debug_command(
        &self,
        id: RunId,
        action: &str,
        line: Option<u64>,
    ) -> Result<(), String> {
        let writer = {
            let writes = self
                .inner
                .debug_writes
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            writes.get(&id).cloned().ok_or_else(|| {
                "The debugger is not waiting at a pause point at the moment.".to_string()
            })?
        };
        let mut pipe = writer.lock().unwrap_or_else(|e| e.into_inner());
        let stream = pipe
            .as_mut()
            .ok_or_else(|| "The debugger is no longer attached.".to_string())?;
        let payload = match line {
            Some(line) => serde_json::json!({ "action": action, "line": line }),
            None => serde_json::json!({ "action": action }),
        };
        stream
            .write_all(payload.to_string().as_bytes())
            .and_then(|()| stream.write_all(b"\n"))
            .and_then(|()| stream.flush())
            .map_err(|_| {
                *pipe = None;
                "The debugger went away; the program keeps running without pause points."
                    .to_string()
            })
    }

    fn register_debug_writer(&self, id: RunId, writer: Arc<Mutex<Option<TcpStream>>>) {
        self.inner
            .debug_writes
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(id, writer);
    }

    fn drop_debug_writer(&self, id: &RunId) {
        self.inner
            .debug_writes
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(id);
    }

    fn stdin_of(&self, id: RunId) -> Result<Arc<Mutex<Option<ChildStdin>>>, String> {
        // Clone the handle so a slow write never blocks Stop, which needs the map lock.
        self.lock()
            .get(&id)
            .map(|run| run.stdin.clone())
            .ok_or_else(|| "This program has already finished.".to_string())
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<RunId, ActiveRun>> {
        self.inner.active.lock().unwrap_or_else(|e| e.into_inner())
    }
}

/// Start `python -u -X utf8 <extra…>` with piped stdio, no console window, in its own
/// process group and tied to PyDE's lifetime, so Stop and app exit can always kill it.
fn spawn_python(executable: &str, extra: &[OsString], cwd: &Path) -> io::Result<Child> {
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

/// Editor helpers from `pyde_runner.py --tool`: the live check and module names.
/// The request goes through a file (code can be longer than a command line allows).
pub fn python_tool(
    python: &PythonInfo,
    request: &serde_json::Value,
) -> Result<serde_json::Value, String> {
    static NEXT_TOOL: AtomicU32 = AtomicU32::new(1);
    let runner = runner_script().map_err(|e| e.to_string())?;
    let path = base_dir().map_err(|e| e.to_string())?.join(format!(
        "tool-{}.json",
        NEXT_TOOL.fetch_add(1, Ordering::Relaxed)
    ));
    fs::write(&path, request.to_string()).map_err(|e| e.to_string())?;
    let mut command = Command::new(&python.executable);
    command
        .arg("-I")
        .args(["-X", "utf8"])
        .arg(&runner)
        .arg("--tool")
        .arg(&path)
        .env("PYTHONIOENCODING", "utf-8");
    hide_console(&mut command);
    let output = crate::process::bounded_output(&mut command, TOOL_DEADLINE);
    let _ = fs::remove_file(&path);
    let output = output?;
    serde_json::from_slice(&output.stdout).map_err(|e| e.to_string())
}

/// A live check that takes longer than this is not worth waiting for.
const TOOL_DEADLINE: Duration = Duration::from_secs(5);

struct OutputQueue {
    tx: mpsc::Sender<(Stream, String)>,
    sent: usize,
    limited: bool,
}

impl OutputQueue {
    fn send(&mut self, stream: Stream, mut text: String) -> bool {
        if self.limited || text.is_empty() {
            return true;
        }
        let remaining = MAX_OUTPUT_BYTES - self.sent;
        let overflow = text.len() > remaining;
        if overflow {
            let mut end = remaining;
            while !text.is_char_boundary(end) {
                end -= 1;
            }
            text.truncate(end);
        }
        self.sent += text.len();
        if !text.is_empty() && self.tx.send((stream, text)).is_err() {
            return false;
        }
        if overflow {
            self.limited = true;
            return self.tx.send((Stream::System,
                "\n[PyDE] Output limit reached (4 MB). The program is still running; further output is hidden. Press Stop to end it.\n".into(),
            )).is_ok();
        }
        true
    }
}

fn spawn_reader(
    mut pipe: impl Read + Send + 'static,
    stream: Stream,
    output: Arc<Mutex<OutputQueue>>,
    debug: Option<DebugSpawn>,
) {
    thread::spawn(move || {
        let mut decoder = Utf8Decoder::default();
        let mut buffer = [0u8; READ_CHUNK];
        let mut watch = match debug {
            Some(spawn) => DebugWatch::Armed {
                spawn,
                held: String::new(),
            },
            None => DebugWatch::Off,
        };
        loop {
            match pipe.read(&mut buffer) {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    let mut text = decoder.push(&buffer[..n]);
                    // The very first stdout line announces the debugger port; keep
                    // it away from the learner's output, but only once it is
                    // complete: a split inside `@PYDE…` must not leak or lose it.
                    match std::mem::replace(&mut watch, DebugWatch::Off) {
                        DebugWatch::Off => {}
                        DebugWatch::Armed { spawn, mut held } => {
                            held.push_str(&text);
                            match held.find('\n') {
                                Some(break_at) => {
                                    let first = &held[..break_at];
                                    match first
                                        .strip_prefix(DEBUG_PORT_PREFIX)
                                        .and_then(|port| port.trim().parse().ok())
                                    {
                                        Some(port) => {
                                            spawn_debug_client(
                                                &spawn.runs,
                                                spawn.id,
                                                &spawn.sink,
                                                port,
                                            );
                                            text = held[break_at + 1..].to_string();
                                        }
                                        None => text = held,
                                    }
                                }
                                None if DEBUG_PORT_PREFIX.starts_with(&held)
                                    || held.strip_prefix(DEBUG_PORT_PREFIX).is_some_and(
                                        |port| {
                                            port.len() <= 5
                                                && port.bytes().all(|b| b.is_ascii_digit())
                                        },
                                    ) =>
                                {
                                    // Line not complete yet; keep holding.
                                    text = String::new();
                                    watch = DebugWatch::Armed { spawn, held };
                                }
                                None => text = held,
                            }
                        }
                    }
                    // Reserve and enqueue under one lock so the shared limit marker follows both streams.
                    // The sink runs elsewhere; these readers keep draining after the limit.
                    if !output
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .send(stream, text)
                    {
                        break;
                    }
                }
            }
        }
        let mut rest = decoder.finish();
        // A held announce that never saw its newline still belongs on screen.
        if let DebugWatch::Armed { held, .. } = watch {
            rest.insert_str(0, &held);
        }
        if !rest.is_empty() {
            output
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .send(stream, rest);
        }
    });
}

/// Attach to the runner's debugger socket: its stop reports become Debug events,
/// and the stored write half is how step commands reach the program. The
/// announce line is caught in [`spawn_reader`] however the pipe splits it.
fn spawn_debug_client(runs: &Runs, id: RunId, sink: &Sink, port: u16) {
    let runs = runs.clone();
    let sink = sink.clone();
    thread::spawn(move || match TcpStream::connect(("127.0.0.1", port)) {
        Ok(stream) => {
            let writer = stream
                .try_clone()
                .ok()
                .map(|w| Arc::new(Mutex::new(Some(w))));
            if let Some(writer) = &writer {
                runs.register_debug_writer(id, writer.clone());
            }
            let mut reader = io::BufReader::new(stream);
            let mut line = String::new();
            loop {
                line.clear();
                match reader.read_line(&mut line) {
                    Ok(0) | Err(_) => break,
                    Ok(_) => {
                        if let Ok(value) = serde_json::from_str::<serde_json::Value>(line.trim()) {
                            sink(RunEvent::Debug(value));
                        }
                    }
                }
            }
            runs.drop_debug_writer(&id);
        }
        Err(error) => {
            sink(RunEvent::Debug(serde_json::json!({
                "kind": "error",
                "message": format!("The debugger could not connect ({error}); the program runs without pause points.")
            })));
        }
    });
}

/// Batch the already bounded reader output into ~60 events per second.
fn forward(rx: mpsc::Receiver<(Stream, String)>, sink: Sink) {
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
            Ok((stream, text)) => match pending.as_mut() {
                Some((current, buffer)) if *current == stream && buffer.len() < MAX_BATCH_BYTES => {
                    buffer.push_str(&text);
                }
                _ => {
                    flush(&mut pending);
                    pending = Some((stream, text));
                }
            },
            Err(RecvTimeoutError::Timeout) => flush(&mut pending),
            Err(RecvTimeoutError::Disconnected) => {
                flush(&mut pending);
                return;
            }
        }
    }
}

/// Base temp directory for this app instance.
static INSTANCE_DIR: Mutex<Option<tempfile::TempDir>> = Mutex::new(None);

fn base_dir() -> io::Result<PathBuf> {
    let mut slot = INSTANCE_DIR.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(dir) = slot.as_ref().filter(|dir| dir.path().is_dir()) {
        return Ok(dir.path().to_path_buf());
    }
    let prefix = format!("pyde-{}-", env!("CARGO_PKG_VERSION"));
    let suffix = format!("-{}", std::process::id());
    let mut builder = tempfile::Builder::new();
    builder.prefix(&prefix).suffix(&suffix);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        builder.permissions(fs::Permissions::from_mode(0o700));
    }
    let dir = builder.tempdir()?;
    let path = dir.path().to_path_buf();
    *slot = Some(dir);
    Ok(path)
}

/// Write the embedded runner script once per app instance and return its path.
fn runner_script() -> io::Result<PathBuf> {
    static CACHED: Mutex<Option<PathBuf>> = Mutex::new(None);
    let mut cached = CACHED.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(path) = cached.as_ref()
        && path.is_file()
    {
        return Ok(path.clone());
    }
    let dir = base_dir()?;
    let path = dir.join("pyde_runner.py");
    fs::write(&path, RUNNER_SOURCE)?;
    *cached = Some(path.clone());
    Ok(path)
}

/// Remove this instance's temp files. Called when the app exits.
pub fn cleanup() {
    INSTANCE_DIR
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .take();
}

/// A folder whose pid died gets removed whenever this instance spots it. One
/// escape: when the pid is alive but the folder is this old, the live process
/// almost certainly just reused the pid of a crashed instance (pid numbers are
/// recycled), so sweep it anyway instead of keeping the folder forever.
/// Unreadable or future dates count as young and are kept — sweep less, not more.
/// shortcut: a live second PyDE idle longer than this loses its temp files;
/// `prepare` and `runner_script` re-create everything on the next Run/App start.
const STALE_AGE: Duration = Duration::from_secs(7 * 24 * 60 * 60);

/// Remove `pyde-<version>-<pid>` folders left behind by instances that died without
/// cleanup (crash, Task Manager, power loss). A folder from a live process is kept,
/// so a second PyDE running at the same time is never disturbed.
pub fn sweep_temp_dirs() {
    let Ok(entries) = fs::read_dir(std::env::temp_dir()) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some((prefix, pid)) = name.to_str().and_then(|name| name.rsplit_once('-')) else {
            continue;
        };
        if !prefix.starts_with("pyde-") {
            continue;
        }
        let Ok(pid) = pid.parse::<u32>() else {
            continue;
        };
        if pid == std::process::id() {
            continue; // our own files
        }
        let young = entry
            .metadata()
            .ok()
            .and_then(|metadata| metadata.modified().ok())
            .and_then(|modified| modified.elapsed().ok())
            .is_none_or(|age| age < STALE_AGE);
        if process_alive(pid) && young {
            continue;
        }
        let _ = fs::remove_dir_all(entry.path());
    }
}

/// Work out what to run and where. Unsaved code is written to a per-run temp folder.
pub fn prepare(
    id: RunId,
    request: &RunRequest,
    default_cwd: Option<&Path>,
) -> io::Result<Prepared> {
    let path = request.path.as_deref().filter(|p| !p.is_empty());
    if let Some(path) = path
        && !Path::new(path).is_file()
    {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            format!("{path} does not exist"),
        ));
    }
    let code = request.code.as_deref().unwrap_or_default();
    if path.is_none() && code.len() as u64 > crate::files::MAX_FILE_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "This code is larger than 5 MB, which is too big to run in PyDE.",
        ));
    }
    let run_dir = base_dir()?.join(format!("run-{id}"));
    fs::create_dir(&run_dir)?;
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
            debug: request.debug.clone(),
            repl: request.repl.unwrap_or(false),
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
        debug: request.debug.clone(),
        repl: request.repl.unwrap_or(false),
    })
}

#[tauri::command]
pub async fn run_program(
    app: tauri::AppHandle,
    runs: tauri::State<'_, Runs>,
    pythons: tauri::State<'_, PythonCache>,
    request: RunRequest,
    on_event: Channel<RunEvent>,
) -> Result<RunId, String> {
    let runs = runs.inner().clone();
    let pythons = pythons.inner().clone();
    let home = app.path().home_dir().ok();
    tauri::async_runtime::spawn_blocking(move || {
        let python = pythons.resolve(request.python.as_deref())?;
        let id = runs.allocate_id();
        let prepared = prepare(id, &request, home.as_deref())
            .map_err(|e| format!("Could not prepare the program: {e}"))?;
        let sink: Sink = Arc::new(move |event| {
            let _ = on_event.send(event);
        });
        runs.start(id, &python, prepared, sink)
            .map_err(|e| format!("Could not start Python: {e}"))
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Live check / completions for the editor. Errors become an empty answer: the
/// editor simply shows nothing rather than bothering the learner.
#[tauri::command]
pub async fn python_tool_request(
    pythons: tauri::State<'_, PythonCache>,
    python: Option<String>,
    request: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let pythons = pythons.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let python = pythons.resolve(python.as_deref())?;
        python_tool(&python, &request)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn send_input(
    runs: tauri::State<'_, Runs>,
    run_id: RunId,
    text: String,
) -> Result<(), String> {
    let runs = runs.inner().clone();
    tauri::async_runtime::spawn_blocking(move || runs.send_input(run_id, &text))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn close_input(runs: tauri::State<'_, Runs>, run_id: RunId) -> Result<(), String> {
    let runs = runs.inner().clone();
    tauri::async_runtime::spawn_blocking(move || runs.close_input(run_id))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn stop_program(runs: tauri::State<'_, Runs>, run_id: RunId) -> Result<(), String> {
    let runs = runs.inner().clone();
    tauri::async_runtime::spawn_blocking(move || runs.stop(run_id))
        .await
        .map_err(|e| e.to_string())?
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DebugCommand {
    /// `over`, `into`, `out`, `resume`, `run_to`.
    pub action: String,
    /// Target line for `run_to`, otherwise `None`.
    pub line: Option<u64>,
}

#[tauri::command]
pub fn debug_command(
    runs: tauri::State<'_, Runs>,
    run_id: RunId,
    command: DebugCommand,
) -> Result<(), String> {
    runs.send_debug_command(run_id, &command.action, command.line)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serializes_debug_payload_for_the_frontend() {
        let data = serde_json::json!({
            "kind": "paused", "line": 1, "frames": [], "locals": [], "values": []
        });
        assert_eq!(
            serde_json::to_value(RunEvent::Debug(data.clone())).unwrap(),
            serde_json::json!({ "event": "debug", "data": data })
        );
    }
    use crate::python::find_python;

    #[test]
    fn python_survives_its_callers_thread() {
        let python = find_python(None).expect("Python 3.10+ is required for runner tests");
        let mut child = thread::spawn(move || {
            spawn_python(
                &python.executable,
                &["-c".into(), "import time; time.sleep(0.2)".into()],
                &base_dir().unwrap(),
            )
            .unwrap()
        })
        .join()
        .unwrap();
        assert!(
            child.wait().unwrap().success(),
            "Python died with its spawning thread"
        );
    }

    #[test]
    fn discarded_warm_process_is_reaped() {
        let python = find_python(None).expect("Python 3.10+ is required for runner tests");
        let child = spawn_python(
            &python.executable,
            &["-c".into(), "import time; time.sleep(30)".into()],
            &base_dir().unwrap(),
        )
        .unwrap();
        let pid = child.id();
        discard_warm(Warm {
            executable: python.executable,
            child,
        });
        let deadline = Instant::now() + Duration::from_secs(3);
        while process_alive(pid) && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(10));
        }
        assert!(!process_alive(pid), "discarded warm process was not reaped");
    }

    #[cfg(unix)]
    #[test]
    fn instance_directory_is_private() {
        use std::os::unix::fs::PermissionsExt;
        let dir = base_dir().unwrap();
        assert_eq!(
            fs::metadata(&dir).unwrap().permissions().mode() & 0o777,
            0o700
        );
        assert_eq!(base_dir().unwrap(), dir);
        assert_ne!(
            dir.file_name().unwrap(),
            format!("pyde-{}-{}", env!("CARGO_PKG_VERSION"), std::process::id()).as_str()
        );
    }

    struct Recorder {
        events: mpsc::Receiver<RunEvent>,
    }

    impl Recorder {
        fn wait_for_exit(&self) -> (String, String, RunEvent) {
            let (mut stdout, mut stderr) = (String::new(), String::new());
            loop {
                let event = self
                    .events
                    .recv_timeout(Duration::from_secs(30))
                    .expect("run timed out");
                match &event {
                    RunEvent::Output {
                        stream: Stream::Stdout,
                        text,
                    } => stdout.push_str(text),
                    RunEvent::Output {
                        stream: Stream::Stderr,
                        text,
                    } => stderr.push_str(text),
                    RunEvent::Exited { .. } => return (stdout, stderr, event),
                    _ => {}
                }
            }
        }
    }

    /// Start `code` as an unsaved document; process tests require Python.
    fn start(code: &str) -> Option<(Runs, RunId, Recorder)> {
        start_with_args(code, &[])
    }

    /// Start a run in one of the Run menu's debug/trace modes.
    fn start_debug(code: &str, mode: &str) -> Option<(Runs, RunId, Recorder)> {
        let python = find_python(None).expect("Python 3.10+ is required for debugger tests");
        let runs = Runs::default();
        let id = runs.allocate_id();
        let request = RunRequest {
            code: Some(code.into()),
            debug: Some(mode.into()),
            ..Default::default()
        };
        let prepared = prepare(id, &request, None).unwrap();
        let (tx, rx) = mpsc::channel();
        let sink: Sink = Arc::new(move |event| {
            let _ = tx.send(event);
        });
        runs.start(id, &python, prepared, sink).unwrap();
        Some((runs, id, Recorder { events: rx }))
    }

    /// Step the debugger through a run: one command per pause, drain to exit.
    fn drive_debug(
        runs: &Runs,
        id: RunId,
        recorder: &Recorder,
        commands: &[&str],
    ) -> (Vec<(u64, serde_json::Value)>, String, String) {
        let mut pauses = Vec::new();
        let mut stdout = String::new();
        let mut stderr = String::new();
        let mut next = 0;
        loop {
            let event = recorder
                .events
                .recv_timeout(Duration::from_secs(60))
                .expect("debug run timed out");
            match event {
                RunEvent::Output {
                    stream: Stream::Stdout,
                    text,
                } => stdout.push_str(&text),
                RunEvent::Output {
                    stream: Stream::Stderr,
                    text,
                } => stderr.push_str(&text),
                RunEvent::Debug(data) => {
                    if let Some(&command) = commands.get(next) {
                        next += 1;
                        let line = data["line"].as_u64().expect("pause has a line");
                        pauses.push((line, data));
                        runs.send_debug_command(id, command, None)
                            .unwrap_or_else(|e| panic!("{e}"));
                    }
                    // later debug events are detritus; the run ends on its own
                }
                RunEvent::Exited { .. } => break,
                _ => {}
            }
        }
        (pauses, stdout, stderr)
    }

    fn start_with_args(code: &str, args: &[&str]) -> Option<(Runs, RunId, Recorder)> {
        let python = find_python(None).expect("Python 3.10+ is required for runner tests");
        let runs = Runs::default();
        let id = runs.allocate_id();
        let request = RunRequest {
            code: Some(code.into()),
            args: Some(args.iter().map(|arg| (*arg).to_string()).collect()),
            ..Default::default()
        };
        let prepared = prepare(id, &request, None).unwrap();
        let (tx, rx) = mpsc::channel();
        let sink: Sink = Arc::new(move |event| {
            let _ = tx.send(event);
        });
        runs.start(id, &python, prepared, sink).unwrap();
        Some((runs, id, Recorder { events: rx }))
    }

    #[test]
    fn runs_a_program_and_reports_success() {
        let Some((_, _, recorder)) = start("print('hello')\n") else {
            return;
        };
        let (stdout, _, exited) = recorder.wait_for_exit();
        assert_eq!(stdout, "hello\n");
        let RunEvent::Exited {
            code,
            stopped,
            report,
            ..
        } = exited
        else {
            unreachable!()
        };
        assert_eq!(code, Some(0));
        assert!(!stopped);
        assert!(report.is_none());
    }

    #[test]
    fn forwards_input() {
        let Some((runs, id, recorder)) = start("name = input('Name: ')\nprint('Hi', name)\n")
        else {
            return;
        };
        runs.send_input(id, "Ada\n").unwrap();
        let (stdout, _, _) = recorder.wait_for_exit();
        assert_eq!(stdout, "Name: Hi Ada\n");
    }

    #[test]
    fn returns_the_error_report() {
        let Some((_, _, recorder)) = start("x = 1\npritn(x)\n") else {
            return;
        };
        let (_, stderr, exited) = recorder.wait_for_exit();
        assert!(stderr.contains("NameError"));
        assert!(stderr.contains("untitled.py"));
        let RunEvent::Exited { code, report, .. } = exited else {
            unreachable!()
        };
        assert_eq!(code, Some(1));
        let report = report.expect("report");
        assert_eq!(report["type"], "NameError");
        assert_eq!(report["line"], 2);
        assert_eq!(report["details"]["suggestion"], "print");
    }

    #[test]
    fn sends_the_final_variables() {
        let Some((_, _, recorder)) = start("x = 1\nprint(x)\n") else {
            return;
        };
        let (_, _, exited) = recorder.wait_for_exit();
        let RunEvent::Exited { variables, .. } = exited else {
            unreachable!()
        };
        let variables = variables.expect("variables");
        let items = variables["variables"].as_array().expect("items");
        let x = items
            .iter()
            .find(|item| item["name"] == "x")
            .expect("x listed");
        assert_eq!(x["type"], "int");
        assert_eq!(x["repr"], "1");
    }

    #[test]
    fn program_arguments_reach_sys_argv() {
        let Some((_, _, recorder)) =
            start_with_args("import sys\nprint(sys.argv[1:])\n", &["-n", "5"])
        else {
            return;
        };
        let (stdout, _, exited) = recorder.wait_for_exit();
        assert_eq!(stdout, "['-n', '5']\n");
        let RunEvent::Exited { code, .. } = exited else {
            unreachable!()
        };
        assert_eq!(code, Some(0));
    }

    #[test]
    fn a_prewarmed_runner_runs_the_next_program() {
        let python = find_python(None).expect("Python 3.10+ is required for runner tests");
        let runs = Runs::default();
        runs.prewarm(python.clone());
        for _ in 0..200 {
            if runs.warm_slot().is_some() {
                break;
            }
            thread::sleep(Duration::from_millis(20));
        }
        assert!(runs.warm_slot().is_some(), "no warm runner was started");
        let dir = base_dir().unwrap().join("warm-test");
        fs::create_dir_all(&dir).unwrap();
        let script = dir.join("hi.py");
        fs::write(
            &script,
            "import os\nprint(input(), os.path.basename(os.getcwd()))\n",
        )
        .unwrap();
        let request = RunRequest {
            path: Some(script.display().to_string()),
            ..Default::default()
        };
        let id = runs.allocate_id();
        let prepared = prepare(id, &request, None).unwrap();
        let (tx, rx) = mpsc::channel();
        let sink: Sink = Arc::new(move |event| {
            let _ = tx.send(event);
        });
        runs.start(id, &python, prepared, sink).unwrap();
        runs.send_input(id, "warm\n").unwrap();
        let (stdout, stderr, _) = Recorder { events: rx }.wait_for_exit();
        assert_eq!(stdout, "warm warm-test\n", "{stderr}");
        let _ = fs::remove_dir_all(&dir);
        runs.stop_all();
    }

    #[test]
    fn shell_mode_keeps_a_prompt_on_the_programs_names() {
        let python = find_python(None).expect("Python 3.10+ is required for runner tests");
        let runs = Runs::default();
        let id = runs.allocate_id();
        let request = RunRequest {
            code: Some("x = 41\n".into()),
            repl: Some(true),
            ..Default::default()
        };
        let prepared = prepare(id, &request, None).unwrap();
        let (tx, rx) = mpsc::channel();
        let sink: Sink = Arc::new(move |event| {
            let _ = tx.send(event);
        });
        runs.start(id, &python, prepared, sink).unwrap();
        runs.send_input(id, "print(x + 1)\n").unwrap();
        runs.close_input(id).unwrap();
        let (stdout, _, _) = Recorder { events: rx }.wait_for_exit();
        assert!(stdout.contains("42"), "{stdout:?}");
        runs.stop_all();
    }

    #[test]
    fn the_editor_tool_finds_undefined_names() {
        let python = find_python(None).expect("Python 3.10+ is required for runner tests");
        let answer = python_tool(
            &python,
            &serde_json::json!({ "kind": "lint", "code": "print(nme)\n" }),
        )
        .unwrap();
        assert_eq!(answer[0]["name"], "nme");
    }

    #[test]
    fn stop_kills_an_endless_loop() {
        let Some((runs, id, recorder)) = start("while True:\n    pass\n") else {
            return;
        };
        thread::sleep(Duration::from_millis(300));
        runs.stop(id).unwrap();
        let (_, _, exited) = recorder.wait_for_exit();
        let RunEvent::Exited {
            stopped, report, ..
        } = exited
        else {
            unreachable!()
        };
        assert!(stopped);
        assert!(report.is_none());
        assert!(runs.stop(id).is_err(), "finished runs are forgotten");
    }

    #[test]
    fn output_limit_does_not_block_the_program() {
        let Some((runs, id, recorder)) =
            start("for i in range(400_000):\n    print('x' * 20)\nprint('done')\n")
        else {
            return;
        };
        let mut saw_limit = false;
        loop {
            match recorder
                .events
                .recv_timeout(Duration::from_secs(60))
                .expect("run timed out")
            {
                RunEvent::Output {
                    stream: Stream::System,
                    ..
                } => saw_limit = true,
                RunEvent::Exited { code, .. } => {
                    assert_eq!(code, Some(0));
                    break;
                }
                _ => {}
            }
        }
        assert!(saw_limit);
        let _ = runs.stop(id);
    }

    #[test]
    fn continuous_small_output_is_flushed_before_the_stream_ends() {
        let (tx, rx) = mpsc::channel();
        let (events, received) = mpsc::channel();
        let sink: Sink = Arc::new(move |event| {
            let _ = events.send(event);
        });
        let forwarder = thread::spawn(move || forward(rx, sink));
        let producing = Arc::new(AtomicBool::new(true));
        let keep_producing = producing.clone();
        let producer = thread::spawn(move || {
            while keep_producing.load(Ordering::Relaxed) {
                if tx.send((Stream::Stdout, ".".into())).is_err() {
                    break;
                }
                thread::sleep(Duration::from_millis(1));
            }
        });
        let event = received.recv_timeout(Duration::from_millis(500));
        producing.store(false, Ordering::Relaxed);
        producer.join().unwrap();
        forwarder.join().unwrap();
        assert!(
            matches!(event, Ok(RunEvent::Output { .. })),
            "output waited for the stream to end"
        );
    }

    #[test]
    fn stop_unblocks_a_large_input_write_when_python_is_not_reading() {
        let Some((runs, id, recorder)) = start("while True:\n    pass\n") else {
            return;
        };
        let input_runs = runs.clone();
        let writer = thread::spawn(move || input_runs.send_input(id, &"x".repeat(2 * 1024 * 1024)));
        thread::sleep(Duration::from_millis(100));
        runs.stop(id).unwrap();
        assert!(writer.join().unwrap().is_err());
        recorder.wait_for_exit();
        runs.stop_all();
    }

    #[test]
    fn saved_files_run_in_their_own_folder() {
        let dir = base_dir().unwrap().join("saved-file-test");
        fs::create_dir_all(&dir).unwrap();
        let script = dir.join("hello.py");
        fs::write(&script, "print('saved')\n").unwrap();
        let request = RunRequest {
            path: Some(script.display().to_string()),
            ..Default::default()
        };
        let prepared = prepare(Runs::default().allocate_id(), &request, None).unwrap();
        assert_eq!(prepared.script, script);
        assert_eq!(prepared.cwd, dir);
        let _ = fs::remove_dir_all(&prepared.run_dir);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn refuses_unsaved_code_over_the_size_limit() {
        let id = Runs::default().allocate_id();
        let request = RunRequest {
            code: Some("x".repeat(crate::files::MAX_FILE_BYTES as usize + 1)),
            ..Default::default()
        };
        let error = prepare(id, &request, None).unwrap_err();
        assert!(error.to_string().contains("5 MB"));
        assert!(
            !base_dir().unwrap().join(format!("run-{id}")).exists(),
            "nothing should be written for refused code"
        );
    }

    #[test]
    fn sweep_removes_dead_temp_dirs_only() {
        // `--list` makes the test binary print its tests and exit, giving us a really dead pid.
        let mut exited = Command::new(std::env::current_exe().unwrap())
            .arg("--list")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let dead_pid = exited.id();
        exited.wait().unwrap();
        drop(exited); // release the handle so the OS can fully retire the pid

        let temp = std::env::temp_dir();
        let stale = temp.join(format!("pyde-0.0.0-{dead_pid}"));
        let live = temp.join(format!("pyde-0.0.0-{}", std::process::id()));
        let weird = temp.join("pyde-0.0.0-not-a-pid");
        for dir in [&stale, &live, &weird] {
            fs::create_dir_all(dir).unwrap();
        }

        sweep_temp_dirs();

        assert!(
            !stale.exists(),
            "a dead instance's folder should be removed"
        );
        assert!(live.exists(), "the running instance's folder must stay");
        assert!(weird.exists(), "unrecognised names must stay");
        let _ = fs::remove_dir_all(&live);
        let _ = fs::remove_dir_all(&weird);
    }

    #[test]
    fn debug_steps_to_every_module_line() {
        let Some((runs, id, recorder)) = start_debug("a = 1\nb = 2\nprint(a + b)\n", "nice") else {
            return;
        };
        let (pauses, stdout, stderr) = drive_debug(&runs, id, &recorder, &["over", "over", "over"]);
        let lines: Vec<u64> = pauses.iter().map(|(line, _)| *line).collect();
        assert_eq!(lines, [1, 2, 3]);
        // the announce line never reaches the learner, the program output does
        assert_eq!(stdout, "3\n");
        assert!(stderr.is_empty(), "{stderr:?}");
    }

    #[test]
    fn debug_into_enters_a_function_and_fast_mode_skips_them() {
        let source = "def double(n):\n    return n * 2\n\ntotal = double(2)\nprint(total)\n";
        let Some((runs, id, recorder)) = start_debug(source, "nice") else {
            return;
        };
        let (pauses, stdout, _) =
            drive_debug(&runs, id, &recorder, &["into", "into", "out", "resume"]);
        let lines: Vec<u64> = pauses.iter().map(|(line, _)| *line).collect();
        assert_eq!(lines, [1, 4, 2, 5]);
        assert_eq!(stdout, "4\n");
        let (_, data) = &pauses[2];
        assert_eq!(data["frames"][0]["function"], "double");

        let Some((runs, id, recorder)) = start_debug(source, "fast") else {
            return;
        };
        let (pauses, _, _) = drive_debug(&runs, id, &recorder, &["over", "over", "over"]);
        let lines: Vec<u64> = pauses.iter().map(|(line, _)| *line).collect();
        assert_eq!(lines, [1, 4, 5]);
    }

    #[test]
    fn debug_pause_carries_locals_and_values() {
        let Some((runs, id, recorder)) = start_debug("x = 1\ny = x + 1\nprint(y)\n", "nice") else {
            return;
        };
        let (pauses, _, _) = drive_debug(&runs, id, &recorder, &["over", "over", "over"]);
        let (_, second) = &pauses[1];
        assert_eq!(second["line"], 2);
        let names: Vec<&str> = second["locals"]
            .as_array()
            .expect("locals")
            .iter()
            .map(|item| item["name"].as_str().expect("name"))
            .collect();
        assert_eq!(names, ["x"]);
        assert_eq!(second["values"][0]["repr"], "1");
    }

    #[test]
    fn trace_records_values_per_line() {
        let Some((_, _, recorder)) = start_debug("x = 1\ny = x + 1\nprint(y)\n", "trace") else {
            return;
        };
        let (stdout, _, exited) = recorder.wait_for_exit();
        assert_eq!(stdout, "2\n");
        let RunEvent::Exited {
            code,
            trace,
            variables,
            ..
        } = exited
        else {
            unreachable!()
        };
        assert_eq!(code, Some(0));
        let trace = trace.expect("trace");
        let lines = trace["lines"].as_array().expect("lines");
        assert_eq!(lines.len(), 3);
        let by_line = |line: u64| {
            lines
                .iter()
                .find(|row| row["line"] == line)
                .and_then(|row| row["values"].as_array())
                .map(|values| {
                    values
                        .iter()
                        .map(|value| (value["name"].as_str().expect("name"), value["repr"].clone()))
                        .collect::<Vec<(&str, serde_json::Value)>>()
                })
                .expect("line recorded")
        };
        assert_eq!(by_line(1), [("x", "1".into())]);
        assert_eq!(by_line(2), [("y", "2".into()), ("x", "1".into())]);
        assert_eq!(by_line(3), [("y", "2".into())]);
        assert!(variables.is_some(), "globals still arrive with trace runs");
    }

    /// A pipe that hands out its bytes in one bounded read and then the rest,
    /// so any split the OS pipe could make is replayed exactly.
    struct SlicedPipe {
        first: Vec<u8>,
        rest: Vec<u8>,
        stage: u8,
    }

    impl Read for SlicedPipe {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            loop {
                let chunk = match self.stage {
                    0 => {
                        self.stage = 1;
                        std::mem::take(&mut self.first)
                    }
                    1 => {
                        self.stage = 2;
                        std::mem::take(&mut self.rest)
                    }
                    _ => return Ok(0),
                };
                if chunk.is_empty() {
                    continue; // an empty side is not end-of-stream
                }
                buf[..chunk.len()].copy_from_slice(&chunk);
                return Ok(chunk.len());
            }
        }
    }

    #[test]
    fn stalled_output_is_bounded_while_a_debug_pipe_keeps_draining() {
        struct Flood {
            remaining: usize,
            eof: mpsc::Sender<()>,
        }
        impl Read for Flood {
            fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
                let count = buffer.len().min(self.remaining);
                buffer[..count].fill(b'x');
                self.remaining -= count;
                if count == 0 {
                    self.eof.send(()).unwrap();
                }
                Ok(count)
            }
        }
        let (tx, rx) = mpsc::channel();
        let (done, drained) = mpsc::channel();
        spawn_reader(
            Flood {
                remaining: MAX_OUTPUT_BYTES * 4,
                eof: done,
            },
            Stream::Stdout,
            Arc::new(Mutex::new(OutputQueue {
                tx,
                sent: 0,
                limited: false,
            })),
            Some(DebugSpawn {
                runs: Runs::default(),
                id: 1,
                sink: Arc::new(|_| {}),
            }),
        );
        // No consumer until EOF: a full queue must never block Python or hold an unbounded first line.
        drained
            .recv_timeout(Duration::from_secs(5))
            .expect("pipe did not drain");
        let chunks: Vec<_> = rx.into_iter().collect();
        let bytes: usize = chunks
            .iter()
            .filter(|(s, _)| *s == Stream::Stdout)
            .map(|(_, t)| t.len())
            .sum();
        assert_eq!(bytes, MAX_OUTPUT_BYTES);
        assert!(
            chunks[..chunks.len() - 1]
                .iter()
                .all(|(s, t)| *s == Stream::Stdout && t.bytes().all(|b| b == b'x'))
        );
        assert_eq!(chunks.last().unwrap().0, Stream::System);
        assert_eq!(
            chunks.iter().filter(|(s, _)| *s == Stream::System).count(),
            1
        );
    }

    #[test]
    fn output_streams_share_one_utf8_safe_allowance_and_one_marker() {
        let (tx, rx) = mpsc::channel();
        let mut output = OutputQueue {
            tx,
            sent: 0,
            limited: false,
        };
        assert!(output.send(Stream::Stdout, "x".repeat(MAX_OUTPUT_BYTES - 3)));
        assert!(output.send(Stream::Stderr, "ééDROP".into()));
        assert!(output.send(Stream::Stdout, "hidden".into()));
        drop(output);
        let chunks: Vec<_> = rx.into_iter().collect();
        assert_eq!(chunks.len(), 3);
        assert_eq!(chunks[1], (Stream::Stderr, "é".into()));
        assert_eq!(chunks[2].0, Stream::System);
    }

    #[test]
    fn announce_survives_a_split_anywhere() {
        let announce = format!("{DEBUG_PORT_PREFIX}0\n"); // port 0: connect is refused
        let program = "the program's line\n";
        let runs = Runs::default();
        let client_tries = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        for cut in 0..=announce.len() {
            let tries = Arc::clone(&client_tries);
            let sink: Sink = Arc::new(move |_| {
                tries.fetch_add(1, Ordering::SeqCst);
            });
            let (tx, rx) = mpsc::channel();
            spawn_reader(
                SlicedPipe {
                    first: announce.as_bytes()[..cut].to_vec(),
                    rest: announce.as_bytes()[cut..]
                        .iter()
                        .chain(program.as_bytes())
                        .copied()
                        .collect(),
                    stage: 0,
                },
                Stream::Stdout,
                Arc::new(Mutex::new(OutputQueue {
                    tx,
                    sent: 0,
                    limited: false,
                })),
                Some(DebugSpawn {
                    runs: runs.clone(),
                    id: runs.allocate_id(),
                    sink,
                }),
            );
            let mut shipped = String::new();
            loop {
                match rx.recv_timeout(Duration::from_secs(2)) {
                    Ok((_, text)) => shipped.push_str(&text),
                    Err(RecvTimeoutError::Timeout) => panic!("reader hung after cut {cut}"),
                    Err(RecvTimeoutError::Disconnected) => break,
                }
            }
            assert_eq!(shipped, program, "announce leaked at cut {cut}");
            // The connect attempt (to refused port 0) reached the sink.
            for _ in 0..50 {
                if client_tries.load(Ordering::SeqCst) > cut {
                    break;
                }
                thread::sleep(Duration::from_millis(20));
            }
            assert!(
                client_tries.load(Ordering::SeqCst) > cut,
                "no connect attempt after cut {cut}"
            );
        }
    }
}
