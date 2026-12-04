//! Checks the whole run pipeline with a real Python.
//!
//! These tests start real programs, so they need Python 3.10 or newer. When
//! there is none, they say so and pass.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use pyde_core::python::{PythonCache, PythonInfo};
use pyde_core::runner::{RunEvent, RunRequest, Runs, Stream};

/// The Python to test with, if there is one.
fn python() -> Option<PythonInfo> {
    pyde_core::python::find_python(None).ok()
}

/// Collects the events of a run until the program finishes.
fn collect(runs: &Runs, request: RunRequest) -> Vec<RunEvent> {
    let events: Arc<Mutex<Vec<RunEvent>>> = Arc::new(Mutex::new(Vec::new()));
    let sink_queue = events.clone();
    let sink: pyde_core::runner::Sink = Arc::new(move |event| {
        sink_queue.lock().unwrap().push(event);
    });
    let cache = PythonCache::default();
    let id = runs
        .start(&cache, request, None, sink)
        .expect("the program starts");
    let deadline = std::time::Instant::now() + Duration::from_secs(30);
    while std::time::Instant::now() < deadline {
        let done = events
            .lock()
            .unwrap()
            .iter()
            .any(|event| matches!(event, RunEvent::Exited { .. }));
        if done {
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    let _ = id;
    events.lock().unwrap().clone()
}

/// The text the program printed.
fn printed(events: &[RunEvent]) -> String {
    events
        .iter()
        .filter_map(|event| match event {
            RunEvent::Output {
                stream: Stream::Stdout,
                text,
            } => Some(text.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn a_program_runs_and_prints() {
    let Some(python) = python() else {
        eprintln!("no Python available; skipping");
        return;
    };
    let dir = tempfile::tempdir().expect("temp dir");
    let script = dir.path().join("main.py");
    std::fs::write(&script, "print('hello from pyde')\n").expect("writes");
    let runs = Runs::default();
    let events = collect(
        &runs,
        RunRequest {
            path: Some(script.display().to_string()),
            python: Some(python.executable.clone()),
            ..Default::default()
        },
    );
    assert!(printed(&events).contains("hello from pyde"), "{events:?}");
    assert!(
        events
            .iter()
            .any(|event| matches!(event, RunEvent::Exited { code: Some(0), .. })),
        "{events:?}"
    );
}

#[test]
fn a_crash_is_reported() {
    let Some(python) = python() else {
        eprintln!("no Python available; skipping");
        return;
    };
    let dir = tempfile::tempdir().expect("temp dir");
    let script = dir.path().join("main.py");
    std::fs::write(&script, "print(nme)\n").expect("writes");
    let runs = Runs::default();
    let events = collect(
        &runs,
        RunRequest {
            path: Some(script.display().to_string()),
            python: Some(python.executable.clone()),
            ..Default::default()
        },
    );
    let report = events
        .iter()
        .find_map(|event| match event {
            RunEvent::Exited { report, .. } => report.clone(),
            _ => None,
        })
        .expect("a report");
    assert_eq!(report.error_type, "NameError");
    assert_eq!(report.line, Some(1));
}

#[test]
fn the_answer_of_the_program_is_read() {
    let Some(python) = python() else {
        eprintln!("no Python available; skipping");
        return;
    };
    let dir = tempfile::tempdir().expect("temp dir");
    let script = dir.path().join("main.py");
    std::fs::write(&script, "name = input('who? ')\nprint('hi ' + name)\n").expect("writes");
    let runs = Runs::default();
    let events: Arc<Mutex<Vec<RunEvent>>> = Arc::new(Mutex::new(Vec::new()));
    let queue = events.clone();
    let sink: pyde_core::runner::Sink = Arc::new(move |event| {
        queue.lock().unwrap().push(event);
    });
    let cache = PythonCache::default();
    let request = RunRequest {
        path: Some(script.display().to_string()),
        python: Some(python.executable.clone()),
        ..Default::default()
    };
    let id = runs.start(&cache, request, None, sink).expect("starts");
    // Wait for the question, then answer it.
    let deadline = std::time::Instant::now() + Duration::from_secs(20);
    let mut answered = false;
    while std::time::Instant::now() < deadline {
        let asked =
            events.lock().unwrap().iter().any(
                |event| matches!(event, RunEvent::Output { text, .. } if text.contains("who?")),
            );
        if asked && !answered {
            runs.send_input(id, "ada\n")
                .expect("the answer goes through");
            answered = true;
        }
        let done = events
            .lock()
            .unwrap()
            .iter()
            .any(|event| matches!(event, RunEvent::Exited { .. }));
        if done {
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    let collected = events.lock().unwrap().clone();
    assert!(printed(&collected).contains("hi ada"), "{collected:?}");
}

#[test]
fn the_warm_process_serves_a_program() {
    let Some(python) = python() else {
        eprintln!("no Python available; skipping");
        return;
    };
    let runs = Runs::default();
    // Warm a process up, so the next run does not pay for starting Python.
    runs.prewarm(python.clone());
    std::thread::sleep(Duration::from_millis(600));
    let dir = tempfile::tempdir().expect("temp dir");
    let script = dir.path().join("main.py");
    std::fs::write(&script, "print('warm')\n").expect("writes");
    let events = collect(
        &runs,
        RunRequest {
            path: Some(script.display().to_string()),
            python: Some(python.executable.clone()),
            ..Default::default()
        },
    );
    assert!(printed(&events).contains("warm"), "{events:?}");
}

#[test]
fn the_warm_process_serves_the_shell() {
    let Some(python) = python() else {
        eprintln!("no Python available; skipping");
        return;
    };
    let runs = Runs::default();
    // Warm a process up, and then hand it the shell.
    runs.prewarm(python.clone());
    std::thread::sleep(Duration::from_millis(600));
    let events: Arc<Mutex<Vec<RunEvent>>> = Arc::new(Mutex::new(Vec::new()));
    let queue = events.clone();
    let sink: pyde_core::runner::Sink = Arc::new(move |event| {
        queue.lock().unwrap().push(event);
    });
    let cache = PythonCache::default();
    let request = RunRequest {
        python: Some(python.executable.clone()),
        repl: Some(true),
        ..Default::default()
    };
    let id = runs.start(&cache, request, None, sink).expect("starts");
    let deadline = std::time::Instant::now() + Duration::from_secs(15);
    let mut answered = false;
    while std::time::Instant::now() < deadline {
        let asked =
            events.lock().unwrap().iter().any(
                |event| matches!(event, RunEvent::Output { text, .. } if text.contains(">>>")),
            );
        if asked && !answered {
            runs.send_input(id, "2 + 3\n")
                .expect("the answer goes through");
            answered = true;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    let collected = events.lock().unwrap().clone();
    assert!(printed(&collected).contains(">>>"), "{collected:?}");
}

#[test]
fn the_shell_answers_a_question() {
    let Some(python) = python() else {
        eprintln!("no Python available; skipping");
        return;
    };
    let runs = Runs::default();
    let events: Arc<Mutex<Vec<RunEvent>>> = Arc::new(Mutex::new(Vec::new()));
    let queue = events.clone();
    let sink: pyde_core::runner::Sink = Arc::new(move |event| {
        queue.lock().unwrap().push(event);
    });
    let cache = PythonCache::default();
    let request = RunRequest {
        python: Some(python.executable.clone()),
        repl: Some(true),
        ..Default::default()
    };
    let id = runs.start(&cache, request, None, sink).expect("starts");
    let deadline = std::time::Instant::now() + Duration::from_secs(20);
    let mut answered = false;
    while std::time::Instant::now() < deadline {
        let asked =
            events.lock().unwrap().iter().any(
                |event| matches!(event, RunEvent::Output { text, .. } if text.contains(">>>")),
            );
        if asked && !answered {
            runs.send_input(id, "2 + 3\n")
                .expect("the answer goes through");
            answered = true;
        }
        let done = events
            .lock()
            .unwrap()
            .iter()
            .any(|event| matches!(event, RunEvent::Exited { .. }));
        if done {
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    let collected = events.lock().unwrap().clone();
    assert!(printed(&collected).contains(">>>"), "{collected:?}");
    assert!(printed(&collected).contains('5'), "{collected:?}");
}
