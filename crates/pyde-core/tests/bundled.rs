//! The bundled Python and the learner's own packages folder, end to end.
//!
//! These use the Python that `tools/fetch_python.py` unpacks under
//! `target/python`. Without it they say so and pass, like the other tests that
//! need Python.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use pyde_core::bundled::{base_executable, env_executable, prepare};
use pyde_core::python::PythonCache;
use pyde_core::runner::{RunEvent, RunRequest, Runs, Stream};

fn fetched_python() -> Option<PathBuf> {
    let target = if cfg!(windows) {
        "x86_64-pc-windows-msvc"
    } else if cfg!(target_os = "macos") {
        if cfg!(target_arch = "aarch64") {
            "aarch64-apple-darwin"
        } else {
            "x86_64-apple-darwin"
        }
    } else {
        "x86_64-unknown-linux-gnu"
    };
    let python = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/python")
        .join(target)
        .join("python");
    if base_executable(&python).is_file() {
        Some(python)
    } else {
        eprintln!("no fetched Python (run tools/fetch_python.py); skipping");
        None
    }
}

fn python_says(exe: &Path, code: &str) -> String {
    let output = Command::new(exe)
        .args(["-c", code])
        .output()
        .expect("the interpreter starts");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).trim().to_string()
}

/// A wheel made on the spot, so pip needs no network.
fn little_wheel(exe: &Path, dir: &Path) -> PathBuf {
    let wheel = dir.join("little_pkg-0.1-py3-none-any.whl");
    let code = format!(
        "import zipfile\n\
         with zipfile.ZipFile({path:?}, 'w') as z:\n\
         \x20   z.writestr('little_pkg.py', 'VALUE = 42\\n')\n\
         \x20   info = 'little_pkg-0.1.dist-info/'\n\
         \x20   z.writestr(info + 'METADATA', 'Metadata-Version: 2.1\\nName: little-pkg\\nVersion: 0.1\\n')\n\
         \x20   z.writestr(info + 'WHEEL', 'Wheel-Version: 1.0\\nGenerator: test\\nRoot-Is-Purelib: true\\nTag: py3-none-any\\n')\n\
         \x20   files = ['little_pkg.py'] + [info + n for n in ('METADATA', 'WHEEL', 'RECORD')]\n\
         \x20   z.writestr(info + 'RECORD', ''.join(f + ',,\\n' for f in files))\n",
        path = wheel.display().to_string()
    );
    python_says(exe, &code);
    wheel
}

fn rewrite_config(env: &Path, key: &str, value: &str) {
    let path = env.join("pyvenv.cfg");
    let text = std::fs::read_to_string(&path).expect("config");
    let changed: Vec<String> = text
        .lines()
        .map(|line| match line.split_once('=') {
            Some((name, _)) if name.trim() == key => format!("{key} = {value}"),
            _ => line.to_string(),
        })
        .collect();
    std::fs::write(&path, changed.join("\n") + "\n").expect("config written");
}

#[test]
fn the_packages_folder_has_turtle_and_keeps_packages_apart() {
    let Some(python) = fetched_python() else {
        return;
    };
    let home = tempfile::tempdir().expect("temp dir");
    // Many Windows user names have a space in them.
    let env = home.path().join("my packages");

    let exe = prepare(&python, &env).expect("the environment is made");
    assert_eq!(exe, env_executable(&env));
    assert_eq!(prepare(&python, &env).expect("ready"), exe);

    // No window: a CI machine may have no display.
    assert_eq!(
        python_says(
            &exe,
            "import sys, tkinter, turtle; print(sys.prefix != sys.base_prefix)"
        ),
        "True"
    );

    let wheel = little_wheel(&exe, home.path());
    let output = Command::new(&exe)
        .args([
            "-m",
            "pip",
            "install",
            "--no-index",
            "--disable-pip-version-check",
        ])
        .arg(&wheel)
        .output()
        .expect("pip starts");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let installed = python_says(&exe, "import little_pkg; print(little_pkg.__file__)");
    assert!(
        Path::new(&installed).starts_with(&env),
        "{installed} is outside {}",
        env.display()
    );
    let bundled = python_says(
        &base_executable(&python),
        "import importlib.util; print(importlib.util.find_spec('little_pkg'))",
    );
    assert_eq!(
        bundled, "None",
        "the package leaked into the bundled Python"
    );
}

/// Linux machines without a desktop, such as CI, cannot open a window.
fn has_display() -> bool {
    !cfg!(target_os = "linux")
        || std::env::var_os("DISPLAY").is_some()
        || std::env::var_os("WAYLAND_DISPLAY").is_some()
}

#[test]
fn a_turtle_program_draws_when_pyde_runs_it() {
    let Some(python) = fetched_python() else {
        return;
    };
    if !has_display() {
        eprintln!("no display; skipping");
        return;
    }
    let home = tempfile::tempdir().expect("temp dir");
    let exe = prepare(&python, &home.path().join("packages")).expect("made");
    let script = home.path().join("square.py");
    std::fs::write(
        &script,
        "import turtle\n\
         pen = turtle.Turtle()\n\
         pen.forward(40)\n\
         pen.left(90)\n\
         pen.forward(40)\n\
         print('drew', round(pen.xcor()), round(pen.ycor()))\n\
         turtle.bye()\n",
    )
    .expect("writes");

    let events: Arc<Mutex<Vec<RunEvent>>> = Arc::default();
    let queue = events.clone();
    let sink: pyde_core::runner::Sink = Arc::new(move |event| {
        queue.lock().unwrap().push(event);
    });
    let request = RunRequest {
        path: Some(script.display().to_string()),
        python: Some(exe.display().to_string()),
        ..Default::default()
    };
    Runs::default()
        .start(&PythonCache::default(), request, None, sink)
        .expect("the program starts");
    let deadline = Instant::now() + Duration::from_secs(30);
    let finished = |events: &[RunEvent]| {
        events.iter().find_map(|event| match event {
            RunEvent::Exited { code, .. } => Some(*code),
            _ => None,
        })
    };
    while finished(&events.lock().unwrap()).is_none() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(50));
    }
    let events = events.lock().unwrap().clone();
    let printed: String = events
        .iter()
        .filter_map(|event| match event {
            RunEvent::Output {
                stream: Stream::Stdout,
                text,
            } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    assert!(printed.contains("drew 40 40"), "{events:?}");
    assert_eq!(finished(&events), Some(Some(0)), "{events:?}");
}

#[test]
fn a_moved_pyde_keeps_the_learners_packages() {
    let Some(python) = fetched_python() else {
        return;
    };
    let home = tempfile::tempdir().expect("temp dir");
    let env = home.path().join("packages");
    let exe = prepare(&python, &env).expect("made");
    let wheel = little_wheel(&exe, home.path());
    let status = Command::new(&exe)
        .args(["-m", "pip", "install", "-q", "--no-index"])
        .arg(&wheel)
        .status()
        .expect("pip starts");
    assert!(status.success());

    // As if PyDE had been installed somewhere else.
    rewrite_config(
        &env,
        "home",
        &home.path().join("old place").display().to_string(),
    );
    let exe = prepare(&python, &env).expect("repointed");
    assert_eq!(
        python_says(&exe, "import little_pkg; print(little_pkg.VALUE)"),
        "42"
    );
}

#[test]
fn an_environment_cut_short_is_repaired() {
    let Some(python) = fetched_python() else {
        return;
    };
    let home = tempfile::tempdir().expect("temp dir");
    let env = home.path().join("packages");
    prepare(&python, &env).expect("made");
    assert!(!home.path().join("packages.partial").exists());
    // How venv leaves the file when PyDE is closed halfway through.
    rewrite_config(&env, "include-system-site-packages", "false");

    let exe = prepare(&python, &env).expect("repaired");
    assert_eq!(python_says(&exe, "import pip; print('pip')"), "pip");
}

#[test]
fn a_new_python_release_puts_the_old_packages_aside() {
    let Some(python) = fetched_python() else {
        return;
    };
    let home = tempfile::tempdir().expect("temp dir");
    let env = home.path().join("packages");
    prepare(&python, &env).expect("made");
    rewrite_config(&env, "version", "3.9.1");

    let exe = prepare(&python, &env).expect("made again");
    assert!(exe.is_file());
    let aside = home.path().join("packages-python3.9");
    assert!(
        aside.join("pyvenv.cfg").is_file(),
        "the old folder was kept"
    );
    let config = std::fs::read_to_string(env.join("pyvenv.cfg")).expect("config");
    assert!(!config.contains("3.9.1"), "{config}");
}
