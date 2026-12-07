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
            "timed out waiting for {what}; the Shell showed:\n{}",
            workspace.read_with(cx, |this, _| this.output_text())
        );
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// Types a line below the output and presses Enter.
fn answer(workspace: &Entity<Workspace>, cx: &mut VisualTestContext, text: &str) {
    let input = workspace.read_with(cx, |this, _| this.answer_input().clone());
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
        let output = this.console();
        assert!(output.typing());
        assert!(output.log.borrow().has_open_line());
        assert_eq!(output.rows(), output.log.borrow().len());
    });
    answer(&workspace, &mut cx, "Ada");
    wait_for(&workspace, &mut cx, "the shell after the program", |this| {
        finished(this) && this.output_text().contains(">>>")
    });
    assert!(!workspace.read_with(&cx, |this, _| this.waiting_for_answer()));
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    workspace.read_with(&cx, |this, _| {
        let output = this.console();
        assert!(
            output.typing(),
            "the shell takes lines once the program ends"
        );
        assert_eq!(output.rows(), output.log.borrow().len());
    });

    let output = workspace.read_with(&cx, |this, _| this.output_text());
    assert!(output.contains("Your name? Ada"), "{output}");
    assert!(output.contains("Hi Ada"), "{output}");
    // The order is the program's own: its output, then the end, then `>>>`.
    let hi = output.find("Hi Ada").expect("printed");
    let end = output.find("Finished in").expect("ended");
    assert!(hi < end, "{output}");
}

#[test]
fn the_shell_keeps_the_programs_names_after_a_run() {
    if !has_python() {
        return;
    }
    let (workspace, mut cx) = open();
    type_text(&workspace, &mut cx, "score = 7\nprint('done')\n");
    cx.dispatch_action(RunProgram);
    wait_for(&workspace, &mut cx, "the shell after the program", |this| {
        finished(this) && this.output_text().contains(">>>")
    });
    workspace.read_with(&cx, |this, _| {
        assert!(!this.program_running(), "Run is offered again");
        assert!(this.shell_takes_lines());
    });
    answer(&workspace, &mut cx, "score * 2");
    wait_for(
        &workspace,
        &mut cx,
        "the value of the program's name",
        |this| this.output_text().lines().any(|line| line.trim() == "14"),
    );
    // Run again starts afresh: the old shell and its names are gone.
    type_text(&workspace, &mut cx, "print('again')\n");
    cx.dispatch_action(RunProgram);
    wait_for(&workspace, &mut cx, "the second run's shell", |this| {
        finished(this) && this.output_text().contains(">>>")
    });
    assert!(!workspace.read_with(&cx, |this, _| this.output_text().contains("14")));
    answer(&workspace, &mut cx, "'score' in dir()");
    wait_for(&workspace, &mut cx, "the fresh names", |this| {
        this.output_text()
            .lines()
            .any(|line| line.trim() == "False")
    });
    cx.dispatch_action(StopShell);
    cx.run_until_parked();
}

#[test]
fn a_program_with_an_error_still_leaves_its_names() {
    if !has_python() {
        return;
    }
    let (workspace, mut cx) = open();
    type_text(&workspace, &mut cx, "total = 3\nprint(totl)\n");
    cx.dispatch_action(RunProgram);
    wait_for(&workspace, &mut cx, "the error and the shell", |this| {
        this.program_status() == Some(&Status::Failed) && this.output_text().contains(">>>")
    });
    answer(&workspace, &mut cx, "total + 1");
    wait_for(
        &workspace,
        &mut cx,
        "the name set before the error",
        |this| this.output_text().lines().any(|line| line.trim() == "4"),
    );
    cx.dispatch_action(StopShell);
    cx.run_until_parked();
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
        this.output_text().contains(">>>")
    });
    // The line is typed after the prompt, as in a terminal.
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    workspace.read_with(&cx, |this, _| {
        let shell = this.console();
        assert!(shell.typing());
        assert_eq!(shell.rows(), shell.log.borrow().len());
    });
    answer(&workspace, &mut cx, "2 + 3");
    wait_for(&workspace, &mut cx, "the shell's answer", |this| {
        this.output_text().lines().any(|line| line.trim() == "5")
    });
    assert!(workspace.read_with(&cx, |this, _| this.output_text().contains(">>> 2 + 3")));
    cx.dispatch_action(StopShell);
    wait_for(&workspace, &mut cx, "the shell to stop", |this| {
        !this.shell_takes_lines() && this.output_text().contains("The shell has ended")
    });
}

#[test]
fn a_line_typed_with_nothing_running_starts_a_shell() {
    if !has_python() {
        return;
    }
    let (workspace, mut cx) = open();
    answer(&workspace, &mut cx, "6 * 7");
    wait_for(&workspace, &mut cx, "the answer", |this| {
        this.output_text().lines().any(|line| line.trim() == "42")
    });
    // The line sits after the first prompt, as in a terminal.
    let shown = workspace.read_with(&cx, |this, _| this.output_text());
    assert!(shown.starts_with(">>> 6 * 7"), "{shown}");
    cx.dispatch_action(StopShell);
    cx.run_until_parked();
}

#[test]
fn the_keys_go_to_the_shell_only_while_it_takes_lines() {
    if !has_python() {
        return;
    }
    let (workspace, mut cx) = open();
    let focused = |cx: &mut VisualTestContext| {
        let (input, editor) = workspace.read_with(cx, |this, _| {
            (this.answer_input().clone(), this.editor().clone())
        });
        cx.update(|window, cx| {
            (
                input.read(cx).focus_handle(cx).is_focused(window),
                editor.read(cx).focus_handle(cx).is_focused(window),
            )
        })
    };
    cx.dispatch_action(FocusShell);
    cx.run_until_parked();
    assert_eq!(focused(&mut cx), (true, false), "typing goes to the shell");
    cx.dispatch_action(StopShell);
    wait_for(&workspace, &mut cx, "the shell to stop", |this| {
        !this.shell_takes_lines()
    });
    // With nothing to type for, the keys go back to the code.
    workspace.update_in(&mut cx, |this, window, cx| this.show_output(window, cx));
    cx.run_until_parked();
    assert_eq!(focused(&mut cx), (false, true), "typing goes to the code");
}

#[test]
fn a_click_beside_a_line_number_sets_a_breakpoint() {
    let (workspace, mut cx) = open();
    type_text(
        &workspace,
        &mut cx,
        "a = 1
b = 2
c = 3
",
    );
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    let editor = workspace.read_with(&cx, |this, _| this.editor().clone());
    let at = cx.update(|_, cx| {
        let state = editor.read(cx);
        let row = state.row_bounds(1).expect("the second row is laid out");
        let left = state.input_bounds().origin.x;
        gpui_kit::point(left + gpui_kit::px(4.), row.center().y)
    });
    let hit = cx.update(|_, cx| editor.read(cx).hit_test(at));
    assert!(
        matches!(
            hit,
            Some(gpui_kit::component::input::InputHit {
                area: gpui_kit::component::input::InputHitArea::Gutter { .. },
                ..
            })
        ),
        "{hit:?}"
    );
    cx.simulate_click(at, gpui_kit::Modifiers::none());
    cx.run_until_parked();
    assert_eq!(
        workspace.read_with(&cx, |this, cx| this.active().breakpoint_lines(cx)),
        [2]
    );
}

#[test]
fn continue_stops_at_a_breakpoint() {
    if !has_python() {
        return;
    }
    let (workspace, mut cx) = open();
    type_text(
        &workspace,
        &mut cx,
        "total = 0
for n in range(3):
    total += n
print(total)
",
    );
    // The cursor goes to line 3, and F9 puts a breakpoint there.
    let editor = workspace.read_with(&cx, |this, _| this.editor().clone());
    cx.update(|window, cx| {
        editor.update(cx, |state, cx| {
            state.set_cursor_position(gpui_kit::component::input::Position::new(2, 0), window, cx)
        })
    });
    cx.dispatch_action(ToggleBreakpoint);
    cx.run_until_parked();
    assert_eq!(
        workspace.read_with(&cx, |this, cx| this.active().breakpoint_lines(cx)),
        [3]
    );
    let paused_line = |this: &Workspace| match this.program_status() {
        Some(Status::Paused { line, .. }) => Some(*line),
        _ => None,
    };
    cx.dispatch_action(DebugSlowly);
    wait_for(&workspace, &mut cx, "the first pause", |this| {
        paused_line(this) == Some(1)
    });
    // Continue runs on to the breakpoint, once for each turn of the loop.
    for _ in 0..3 {
        cx.dispatch_action(Continue);
        wait_for(&workspace, &mut cx, "the breakpoint", |this| {
            paused_line(this) == Some(3)
        });
    }
    cx.dispatch_action(Continue);
    wait_for(&workspace, &mut cx, "the end", finished);
    assert!(workspace.read_with(&cx, |this, _| this.output_text().contains('3')));
    // F9 again takes the breakpoint away.
    cx.dispatch_action(ToggleBreakpoint);
    cx.run_until_parked();
    assert!(workspace.read_with(&cx, |this, cx| {
        this.active().breakpoint_lines(cx).is_empty()
    }));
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
