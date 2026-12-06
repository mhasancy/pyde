//! Running, debugging and explaining programs in a headless window, with a
//! real Python. Each test is skipped where no Python can be found.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use gpui_kit::base::Root;
use gpui_kit::component::input::InputEvent;
use gpui_kit::*;
use pyde_app::actions::*;
use pyde_app::assistant::Advice;
use pyde_app::workspace::{Status, Workspace};
use pyde_core::settings::Settings;
// `gpui_kit::*` brings GPUI's own `test` macro; these are plain tests.
use core::prelude::v1::test;

fn has_python() -> bool {
    let found = pyde_core::python::find_python(None).is_ok();
    if !found {
        eprintln!("no Python available; skipping");
    }
    found
}

fn open() -> (Entity<Workspace>, VisualTestContext) {
    let mut cx = TestAppContext::single();
    cx.update(|cx| pyde_app::init(Settings::default(), false, cx));
    let workspace = std::cell::RefCell::new(None);
    let (_, window) = cx.add_window_view(|window, cx| {
        let view = cx.new(|cx| Workspace::new(window, cx));
        *workspace.borrow_mut() = Some(view.clone());
        Root::new(view, window, cx)
    });
    let window = window.clone();
    (workspace.into_inner().expect("built"), window)
}

fn example(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples")
        .join(name)
}

fn open_file(workspace: &Entity<Workspace>, cx: &mut VisualTestContext, path: &Path) {
    let path = path.to_path_buf();
    workspace.update_in(cx, |this, window, cx| this.open_path(path, window, cx));
    cx.run_until_parked();
}

fn type_text(workspace: &Entity<Workspace>, cx: &mut VisualTestContext, text: &str) {
    let editor = workspace.read_with(cx, |this, _| this.editor().clone());
    let text = text.to_string();
    cx.update(|window, cx| editor.update(cx, |state, cx| state.replace_all(text, window, cx)));
    cx.run_until_parked();
}

/// The program runs in a real process, so its events come from other
/// threads: the test lets the window work, then waits a little, until
/// `done` holds or a generous time has passed.
fn wait_for(
    workspace: &Entity<Workspace>,
    cx: &mut VisualTestContext,
    what: &str,
    done: impl Fn(&Workspace) -> bool,
) {
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        cx.run_until_parked();
        if workspace.read_with(cx, |this, _| done(this)) {
            return;
        }
        assert!(
            Instant::now() < deadline,
            "timed out waiting for {what}; output was:\n{}\nshell was:\n{}",
            workspace.read_with(cx, |this, _| this.output_text()),
            workspace.read_with(cx, |this, _| this.shell_text())
        );
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// Types a line into the Output or Shell input and presses Enter.
fn answer(workspace: &Entity<Workspace>, cx: &mut VisualTestContext, shell: bool, text: &str) {
    let input = workspace.read_with(cx, |this, _| this.input_for(shell).clone());
    let text = text.to_string();
    cx.update(|window, cx| {
        input.update(cx, |state, cx| {
            state.set_value(text, window, cx);
            cx.emit(InputEvent::PressEnter {
                secondary: false,
                shift: false,
            });
        })
    });
    cx.run_until_parked();
}

fn finished(this: &Workspace) -> bool {
    matches!(
        this.program_status(),
        Some(Status::Finished | Status::Failed | Status::Stopped)
    )
}

#[test]
fn the_debug_demo_runs_to_the_end_and_needs_no_help() {
    if !has_python() {
        return;
    }
    let (workspace, mut cx) = open();
    open_file(&workspace, &mut cx, &example("debug_demo.py"));
    cx.dispatch_action(RunProgram);
    wait_for(&workspace, &mut cx, "the program to end", finished);

    let output = workspace.read_with(&cx, |this, _| this.output_text());
    assert!(output.contains("Hello, Ada"), "{output}");
    assert!(output.contains("HELLO, GRACE"), "{output}");
    assert!(output.contains("Finished in"), "{output}");
    workspace.read_with(&cx, |this, _| {
        assert_eq!(this.program_status(), Some(&Status::Finished));
        assert!(matches!(this.advice(), Advice::AllGood));
        assert!(!this.program_running());
    });
}

#[test]
fn an_error_is_explained_and_its_line_marked() {
    if !has_python() {
        return;
    }
    let (workspace, mut cx) = open();
    open_file(&workspace, &mut cx, &example("error_demo.py"));
    cx.dispatch_action(RunProgram);
    wait_for(&workspace, &mut cx, "the program to end", finished);

    workspace.read_with(&cx, |this, _| {
        assert_eq!(this.program_status(), Some(&Status::Failed));
        let Advice::Explained(explained) = this.advice() else {
            panic!("the error is not explained");
        };
        assert_eq!(explained.explanation.error_type, "NameError");
        assert_eq!(explained.explanation.line, Some(4));
        let marker = this.active().marked.expect("the error line is marked");
        assert_eq!(marker.row, 3);
        assert!(!marker.paused);
    });
    let output = workspace.read_with(&cx, |this, _| this.output_text());
    assert!(output.contains("Stopped with an error after"), "{output}");
    assert!(!output.contains("exit code"), "{output}");
}

#[test]
fn a_program_that_asks_gets_the_typed_answer() {
    if !has_python() {
        return;
    }
    let (workspace, mut cx) = open();
    type_text(
        &workspace,
        &mut cx,
        "name = input('Your name? ')\nprint('Hi', name)\n",
    );
    cx.dispatch_action(RunProgram);
    wait_for(&workspace, &mut cx, "the question", |this| {
        this.output_text().contains("Your name?")
    });
    // The window shows that the program waits for the learner.
    assert!(workspace.read_with(&cx, |this, _| this.waiting_for_answer()));
    // The answer is typed right after the question, with no line of its own.
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    workspace.read_with(&cx, |this, _| {
        let output = this.console(false);
        assert!(output.typing());
        assert!(output.log.borrow().has_open_line());
        assert_eq!(output.rows(), output.log.borrow().len());
    });
    answer(&workspace, &mut cx, false, "Ada");
    wait_for(&workspace, &mut cx, "the program to end", finished);
    assert!(!workspace.read_with(&cx, |this, _| this.waiting_for_answer()));
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    workspace.read_with(&cx, |this, _| {
        let output = this.console(false);
        assert!(!output.typing(), "no field once the program has ended");
        assert_eq!(output.rows(), output.log.borrow().len());
    });

    let output = workspace.read_with(&cx, |this, _| this.output_text());
    assert!(output.contains("Your name? Ada"), "{output}");
    assert!(output.contains("Hi Ada"), "{output}");
}

#[test]
fn stop_ends_a_program_that_would_run_for_ever() {
    if !has_python() {
        return;
    }
    let (workspace, mut cx) = open();
    type_text(
        &workspace,
        &mut cx,
        "import time\nprint('start', flush=True)\nwhile True:\n    time.sleep(0.05)\n",
    );
    cx.dispatch_action(RunProgram);
    wait_for(&workspace, &mut cx, "the program to start", |this| {
        this.output_text().contains("start")
    });
    assert!(workspace.read_with(&cx, |this, _| this.program_running()));
    // A step while the program runs normally leaves it be.
    cx.dispatch_action(StepOver);
    cx.run_until_parked();
    workspace.read_with(&cx, |this, _| {
        assert!(this.program_running());
        assert!(!this.debugging());
        assert!(this.output_text().contains("start"));
    });
    cx.dispatch_action(StopProgram);
    wait_for(&workspace, &mut cx, "the program to stop", finished);
    workspace.read_with(&cx, |this, _| {
        assert_eq!(this.program_status(), Some(&Status::Stopped));
        assert!(this.output_text().contains("Stopped after"));
    });
}

#[test]
fn the_shell_answers_a_line_of_python() {
    if !has_python() {
        return;
    }
    let (workspace, mut cx) = open();
    cx.dispatch_action(FocusShell);
    wait_for(&workspace, &mut cx, "the shell's prompt", |this| {
        this.shell_text().contains(">>>")
    });
    // The line is typed after the prompt, as in a terminal.
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    workspace.read_with(&cx, |this, _| {
        let shell = this.console(true);
        assert!(shell.typing());
        assert_eq!(shell.rows(), shell.log.borrow().len());
    });
    answer(&workspace, &mut cx, true, "2 + 3");
    wait_for(&workspace, &mut cx, "the shell's answer", |this| {
        this.shell_text().lines().any(|line| line.trim() == "5")
    });
    assert!(workspace.read_with(&cx, |this, _| this.shell_text().contains(">>> 2 + 3")));
    cx.dispatch_action(StopShell);
    wait_for(&workspace, &mut cx, "the shell to stop", |this| {
        this.shell_text().contains("The shell has stopped")
    });
}

#[test]
fn choosing_the_shell_or_output_moves_the_keys_there() {
    if !has_python() {
        return;
    }
    let (workspace, mut cx) = open();
    let focused = |cx: &mut VisualTestContext, shell: bool| {
        let (input, editor) = workspace.read_with(cx, |this, _| {
            (this.input_for(shell).clone(), this.editor().clone())
        });
        cx.update(|window, cx| {
            (
                input.read(cx).focus_handle(cx).is_focused(window),
                editor.read(cx).focus_handle(cx).is_focused(window),
            )
        })
    };
    workspace.update_in(&mut cx, |this, window, cx| {
        this.choose_console(true, window, cx)
    });
    cx.run_until_parked();
    assert_eq!(
        focused(&mut cx, true),
        (true, false),
        "typing goes to the shell"
    );
    // With no program running, Output has no box to type in, so the keys
    // go back to the code.
    workspace.update_in(&mut cx, |this, window, cx| {
        this.choose_console(false, window, cx)
    });
    cx.run_until_parked();
    assert_eq!(
        focused(&mut cx, false),
        (false, true),
        "typing goes to the code"
    );
    cx.dispatch_action(StopShell);
    cx.run_until_parked();
}

#[test]
fn the_debugger_pauses_steps_and_continues() {
    if !has_python() {
        return;
    }
    let (workspace, mut cx) = open();
    open_file(&workspace, &mut cx, &example("debug_demo.py"));
    cx.dispatch_action(DebugSlowly);
    let paused_line = |this: &Workspace| match this.program_status() {
        Some(Status::Paused { line, .. }) => Some(*line),
        _ => None,
    };
    wait_for(&workspace, &mut cx, "the first pause", |this| {
        paused_line(this).is_some()
    });
    let first = workspace.read_with(&cx, |this, _| {
        let marker = this.active().marked.expect("the paused line is marked");
        assert!(marker.paused);
        let line = paused_line(this).unwrap();
        assert_eq!(marker.row, line as usize - 1);
        line
    });

    cx.dispatch_action(StepOver);
    wait_for(&workspace, &mut cx, "the next pause", |this| {
        paused_line(this).is_some_and(|line| line != first)
    });

    // Stepping into `greet(person)` waits inside the function.
    let into = |this: &Workspace| {
        matches!(
            this.program_status(),
            Some(Status::Paused { inside: Some(name), .. }) if name == "greet"
        )
    };
    while !workspace.read_with(&cx, |this, _| into(this)) {
        let before = workspace.read_with(&cx, |this, _| paused_line(this));
        cx.dispatch_action(StepInto);
        wait_for(&workspace, &mut cx, "a pause after stepping in", |this| {
            paused_line(this).is_some_and(|line| Some(line) != before) || finished(this)
        });
        assert!(
            !workspace.read_with(&cx, |this, _| finished(this)),
            "never stepped into greet"
        );
    }

    cx.dispatch_action(Continue);
    wait_for(&workspace, &mut cx, "the program to end", finished);
    workspace.read_with(&cx, |this, _| {
        assert_eq!(this.program_status(), Some(&Status::Finished));
        assert!(this.active().marked.is_none());
        assert!(this.output_text().contains("HELLO, GRACE"));
    });
}
