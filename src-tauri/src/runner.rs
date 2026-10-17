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
use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use tauri::Manager;
use tauri::ipc::Channel;

use crate::process::{hide_console, kill_tree, new_process_group};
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
    Exited {
        code: Option<i32>,
        stopped: bool,
        duration_ms: u64,
        /// Parsed `report.json` from the runner, if the program crashed.
        report: Option<serde_json::Value>,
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
        let runner = runner_script()?;
        let report_path = prepared.run_dir.join("report.json");

        let mut command = Command::new(&python.executable);
        command
            .arg("-u")
            .args(["-X", "utf8"])
            .arg(&runner)
            .arg("--report")
            .arg(&report_path)
            .arg("--display-name")
            .arg(&prepared.display_name)
            .arg("--")
            .arg(&prepared.script)
            .current_dir(&prepared.cwd)
            .env("PYTHONUNBUFFERED", "1")
            .env("PYTHONIOENCODING", "utf-8")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        hide_console(&mut command);
        new_process_group(&mut command);

        let started = Instant::now();
        let mut child = match command.spawn() {
            Ok(child) => child,
            Err(error) => {
                let _ = fs::remove_dir_all(&prepared.run_dir);
                return Err(error);
            }
        };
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
        spawn_reader(stdout, Stream::Stdout, tx.clone());
        spawn_reader(stderr, Stream::Stderr, tx);
        let forward_sink = sink.clone();
        let forwarder = thread::spawn(move || forward(rx, forward_sink));

        let runs = self.clone();
        thread::spawn(move || {
            let code = child.wait().ok().and_then(|status| status.code());
            runs.lock().remove(&id);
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
            let _ = fs::remove_dir_all(&prepared.run_dir);
            sink(RunEvent::Exited {
                code,
                stopped: stopped.load(Ordering::SeqCst),
                duration_ms: u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX),
                report,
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
        let active = self.lock();
        let run = active
            .get(&id)
            .ok_or("This program has already finished.")?;
        run.stopped.store(true, Ordering::SeqCst);
        kill_tree(run.pid);
        Ok(())
    }

    pub fn stop_all(&self) {
        for run in self.lock().values() {
            run.stopped.store(true, Ordering::SeqCst);
            kill_tree(run.pid);
        }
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

fn spawn_reader(
    mut pipe: impl Read + Send + 'static,
    stream: Stream,
    tx: mpsc::Sender<(Stream, String)>,
) {
    thread::spawn(move || {
        let mut decoder = Utf8Decoder::default();
        let mut buffer = [0u8; READ_CHUNK];
        loop {
            match pipe.read(&mut buffer) {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    let text = decoder.push(&buffer[..n]);
                    if !text.is_empty() && tx.send((stream, text)).is_err() {
                        break;
                    }
                }
            }
        }
        let rest = decoder.finish();
        if !rest.is_empty() {
            let _ = tx.send((stream, rest));
        }
    });
}

/// Batch output into ~60 events per second and enforce [`MAX_OUTPUT_BYTES`].
fn forward(rx: mpsc::Receiver<(Stream, String)>, sink: Sink) {
    let mut pending: Option<(Stream, String)> = None;
    let mut sent = 0usize;
    let mut limited = false;
    let flush = |pending: &mut Option<(Stream, String)>| {
        if let Some((stream, text)) = pending.take() {
            sink(RunEvent::Output { stream, text });
        }
    };
    loop {
        match rx.recv_timeout(FLUSH_INTERVAL) {
            Ok((stream, text)) => {
                if limited {
                    continue; // keep draining so the program never blocks on a full pipe
                }
                sent += text.len();
                if sent > MAX_OUTPUT_BYTES {
                    limited = true;
                    flush(&mut pending);
                    sink(RunEvent::Output {
                        stream: Stream::System,
                        text: "\n[PyDE] Output limit reached (4 MB). The program is still running; further output is hidden. Press Stop to end it.\n".into(),
                    });
                    continue;
                }
                match pending.as_mut() {
                    Some((current, buffer))
                        if *current == stream && buffer.len() < MAX_BATCH_BYTES =>
                    {
                        buffer.push_str(&text);
                    }
                    _ => {
                        flush(&mut pending);
                        pending = Some((stream, text));
                    }
                }
            }
            Err(RecvTimeoutError::Timeout) => flush(&mut pending),
            Err(RecvTimeoutError::Disconnected) => {
                flush(&mut pending);
                return;
            }
        }
    }
}

/// Base temp directory for this app instance.
fn base_dir() -> PathBuf {
    std::env::temp_dir().join(format!(
        "pyde-{}-{}",
        env!("CARGO_PKG_VERSION"),
        std::process::id()
    ))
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
    let dir = base_dir();
    fs::create_dir_all(&dir)?;
    let path = dir.join("pyde_runner.py");
    fs::write(&path, RUNNER_SOURCE)?;
    *cached = Some(path.clone());
    Ok(path)
}

/// Remove this instance's temp files. Called when the app exits.
pub fn cleanup() {
    let _ = fs::remove_dir_all(base_dir());
}

/// Work out what to run and where. Unsaved code is written to a per-run temp folder.
pub fn prepare(
    id: RunId,
    request: &RunRequest,
    default_cwd: Option<&Path>,
) -> io::Result<Prepared> {
    let run_dir = base_dir().join(format!("run-{id}"));
    fs::create_dir_all(&run_dir)?;
    if let Some(path) = request.path.as_deref().filter(|p| !p.is_empty()) {
        let script = PathBuf::from(path);
        if !script.is_file() {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                format!("{path} does not exist"),
            ));
        }
        let cwd = script
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| run_dir.clone());
        return Ok(Prepared {
            display_name: script.display().to_string(),
            script,
            cwd,
            run_dir,
        });
    }
    let display_name = request
        .display_name
        .clone()
        .filter(|name| !name.trim().is_empty())
        .unwrap_or_else(|| "untitled.py".into());
    let script = run_dir.join("untitled.py");
    fs::write(&script, request.code.as_deref().unwrap_or_default())?;
    let cwd = default_cwd
        .filter(|dir| dir.is_dir())
        .map(Path::to_path_buf)
        .unwrap_or_else(|| run_dir.clone());
    Ok(Prepared {
        script,
        display_name,
        cwd,
        run_dir,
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

#[tauri::command]
pub fn send_input(runs: tauri::State<'_, Runs>, run_id: RunId, text: String) -> Result<(), String> {
    runs.send_input(run_id, &text)
}

#[tauri::command]
pub fn close_input(runs: tauri::State<'_, Runs>, run_id: RunId) -> Result<(), String> {
    runs.close_input(run_id)
}

#[tauri::command]
pub fn stop_program(runs: tauri::State<'_, Runs>, run_id: RunId) -> Result<(), String> {
    runs.stop(run_id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::python::find_python;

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

    /// Start `code` as an unsaved document. Returns `None` when no Python is installed.
    fn start(code: &str) -> Option<(Runs, RunId, Recorder)> {
        let python = match find_python(None) {
            Ok(python) => python,
            Err(_) => {
                eprintln!("skipping: no Python 3.10+ on PATH");
                return None;
            }
        };
        let runs = Runs::default();
        let id = runs.allocate_id();
        let request = RunRequest {
            code: Some(code.into()),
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
    fn saved_files_run_in_their_own_folder() {
        let dir = base_dir().join("saved-file-test");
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
}
