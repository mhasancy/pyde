//! The views dock and the Tools and Help dialogs in a headless window. The
//! tests that run a program are skipped where no Python can be found.

use std::time::{Duration, Instant};

use gpui_kit::base::Root;
use gpui_kit::component::WindowExt as _;
use gpui_kit::*;
use pyde_app::actions::*;
use pyde_app::panels::{self, ViewId};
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

/// Other threads do the work, so the test waits for it.
fn wait_for(
    workspace: &Entity<Workspace>,
    cx: &mut VisualTestContext,
    what: &str,
    done: impl Fn(&Workspace) -> bool,
) {
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        // The live check, which feeds the Outline, waits for a pause in typing.
        cx.executor().advance_clock(Duration::from_millis(400));
        cx.run_until_parked();
        if workspace.read_with(cx, |this, _| done(this)) {
            return;
        }
        assert!(
            Instant::now() < deadline,
            "timed out waiting for {what}; output was:\n{}",
            workspace.read_with(cx, |this, _| this.output_text())
        );
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn type_text(workspace: &Entity<Workspace>, cx: &mut VisualTestContext, text: &str) {
    let editor = workspace.read_with(cx, |this, _| this.editor().clone());
    let text = text.to_string();
    cx.update(|window, cx| editor.update(cx, |state, cx| state.replace_all(text, window, cx)));
    cx.run_until_parked();
}

fn finished(this: &Workspace) -> bool {
    matches!(
        this.program_status(),
        Some(Status::Finished | Status::Failed | Status::Stopped)
    )
}

fn on_show(cx: &mut VisualTestContext) -> Option<ViewId> {
    cx.update(|_, cx| panels::active(panels::layout(cx)))
}

#[test]
fn every_view_can_be_shown_hidden_and_moved_below() {
    let (_, mut cx) = open();
    for swapped in [false, true] {
        for view in ViewId::ALL {
            cx.update(|_, cx| panels::show(view, cx));
            cx.run_until_parked();
            assert_eq!(on_show(&mut cx), Some(view));
        }
        for view in ViewId::ALL {
            cx.update(|window, cx| window.dispatch_action(view.toggle_action(), cx));
            cx.run_until_parked();
        }
        assert_eq!(on_show(&mut cx), None);
        assert_eq!(cx.update(|_, cx| panels::layout(cx).swapped), swapped);
        cx.dispatch_action(SwapPanels);
        cx.run_until_parked();
    }
    cx.dispatch_action(ShowFiles);
    cx.run_until_parked();
    assert_eq!(on_show(&mut cx), Some(ViewId::Files));
    cx.dispatch_action(ToggleOutput);
    cx.run_until_parked();
    assert!(!cx.update(|_, cx| panels::layout(cx).output_open));
}

#[test]
fn the_name_under_the_cursor_lights_up_with_its_uses() {
    let (workspace, mut cx) = open();
    let code = "total = 0
def add(n):
    step = n
    return total + step
";
    type_text(&workspace, &mut cx, code);
    wait_for(&workspace, &mut cx, "the names", |this| {
        !this.active().structure.names.is_empty()
    });
    let painted = |cx: &mut VisualTestContext| {
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
        workspace.read_with(cx, |this, cx| {
            let mut ranges = this.active().painted_names(cx);
            ranges.sort_by_key(|range| range.start);
            ranges
                .into_iter()
                .map(|range| code[range].to_string())
                .collect::<Vec<_>>()
        })
    };
    // With the cursor nowhere near a name, only the function's own names
    // (`n` and `step`, in italics) are painted.
    let editor = workspace.read_with(&cx, |this, _| this.editor().clone());
    cx.update(|window, cx| {
        editor.update(cx, |state, cx| {
            state.set_cursor_position(gpui_kit::component::input::Position::new(1, 0), window, cx)
        })
    });
    assert_eq!(painted(&mut cx), ["n", "step", "n", "step"]);
    // On `total`, both of its uses are lit as well.
    cx.update(|window, cx| {
        editor.update(cx, |state, cx| {
            state.set_cursor_position(gpui_kit::component::input::Position::new(0, 2), window, cx)
        })
    });
    assert_eq!(
        painted(&mut cx),
        ["total", "n", "step", "n", "total", "step"]
    );
}

#[test]
fn the_outline_tree_and_todos_follow_the_file() {
    let (workspace, mut cx) = open();
    type_text(
        &workspace,
        &mut cx,
        "class Cat:\n    def meow(self):\n        pass  # TODO say more\n",
    );
    wait_for(&workspace, &mut cx, "the structure", |this| {
        !this.active().structure.todos.is_empty()
    });
    workspace.read_with(&cx, |this, _| {
        let structure = &this.active().structure;
        let names: Vec<_> = structure.outline.iter().map(|i| i.name.as_str()).collect();
        assert_eq!(names, ["Cat", "meow"]);
        assert_eq!(structure.todos[0].line, 3);
        assert!(structure.tree.iter().any(|row| row.depth > 0));
    });
}

#[test]
fn files_lists_the_folder_of_the_program() {
    let folder = tempfile::tempdir().expect("a folder");
    let program = folder.path().join("sum.py");
    std::fs::write(&program, "print(1)\n").expect("written");

    let (workspace, mut cx) = open();
    let path = program.clone();
    workspace.update_in(&mut cx, |this, window, cx| this.open_path(path, window, cx));
    cx.dispatch_action(ShowFiles);
    wait_for(&workspace, &mut cx, "the folder", |this| {
        this.listed_files().iter().any(|name| name == "sum.py")
    });
}

#[test]
fn arguments_reach_the_program_and_its_values_are_listed() {
    if !has_python() {
        return;
    }
    let (workspace, mut cx) = open();
    type_text(
        &workspace,
        &mut cx,
        "import sys\nwords = sys.argv[1:]\nprint(words)\ncount = len(words)\n",
    );
    cx.update(|_, cx| panels::change(cx, |layout| layout.args = "a \"b c\"".into()));
    cx.dispatch_action(RunProgram);
    wait_for(&workspace, &mut cx, "the program to end", finished);
    workspace.read_with(&cx, |this, _| {
        assert!(
            this.output_text().contains("['a', 'b c']"),
            "{}",
            this.output_text()
        );
        assert!(this.variable_names().iter().any(|name| name == "count"));
    });
}

#[test]
fn the_plotter_draws_what_the_program_prints() {
    if !has_python() {
        return;
    }
    let (workspace, mut cx) = open();
    type_text(
        &workspace,
        &mut cx,
        "for step in range(5):
    print('height', step * 2, 'speed:', step)
print('done')
",
    );
    cx.dispatch_action(RunProgram);
    wait_for(&workspace, &mut cx, "the program to end", finished);
    assert_eq!(
        workspace.read_with(&cx, |this, _| this.plotted()),
        [("height".to_string(), 5), ("speed".to_string(), 5)]
    );
    // What is typed at `>>>` afterwards is not drawn, and Run starts afresh.
    type_text(
        &workspace,
        &mut cx,
        "print(7)
",
    );
    cx.dispatch_action(RunProgram);
    wait_for(&workspace, &mut cx, "the second run", |this| {
        finished(this) && this.plotted() == [("value 1".to_string(), 1)]
    });
}

#[test]
fn recording_values_opens_the_birds_eye_trace() {
    if !has_python() {
        return;
    }
    let (workspace, mut cx) = open();
    type_text(
        &workspace,
        &mut cx,
        "total = 0\nfor n in [1, 2]:\n    total += n\n",
    );
    cx.dispatch_action(RecordValues);
    cx.run_until_parked();
    assert!(!workspace.read_with(&cx, |this, _| this.debugging()));
    wait_for(&workspace, &mut cx, "the program to end", finished);
    assert_eq!(on_show(&mut cx), Some(ViewId::Birdseye));
    workspace.read_with(&cx, |this, _| {
        assert!(
            this.traced_lines().contains(&3),
            "{:?}",
            this.traced_lines()
        );
    });
}

#[test]
fn a_recorded_run_can_be_stepped_back_and_forth() {
    if !has_python() {
        return;
    }
    let (workspace, mut cx) = open();
    type_text(&workspace, &mut cx, "a = 1\nb = 2\nc = 3\n");
    cx.dispatch_action(RecordValues);
    wait_for(&workspace, &mut cx, "the program to end", finished);
    workspace.update(&mut cx, |this, cx| {
        assert_eq!(this.trace_position(), None);
        this.step_trace(true, cx);
        assert_eq!(this.trace_position(), Some((0, 1)));
        this.step_trace(true, cx);
        this.step_trace(true, cx);
        assert_eq!(this.trace_position(), Some((2, 3)));
        assert_eq!(this.active().marked.map(|marker| marker.row), Some(2));
        // Past the end it stays on the last step.
        this.step_trace(true, cx);
        assert_eq!(this.trace_position(), Some((2, 3)));
        this.step_trace(false, cx);
        assert_eq!(this.trace_position(), Some((1, 2)));
        assert_eq!(this.active().marked.map(|marker| marker.row), Some(1));
    });
}

#[test]
fn an_error_opens_the_assistant_and_fills_the_exception_view() {
    if !has_python() {
        return;
    }
    let (workspace, mut cx) = open();
    type_text(&workspace, &mut cx, "print(nothing)\n");
    cx.dispatch_action(ShowFiles);
    cx.dispatch_action(RunProgram);
    wait_for(&workspace, &mut cx, "the program to end", finished);
    assert_eq!(on_show(&mut cx), Some(ViewId::Assistant));
    workspace.read_with(&cx, |this, _| {
        assert_eq!(this.exception_type(), Some("NameError"));
    });
}

#[test]
fn the_first_pause_shows_the_variables() {
    if !has_python() {
        return;
    }
    let (workspace, mut cx) = open();
    type_text(&workspace, &mut cx, "a = 1\nb = 2\nprint(a + b)\n");
    cx.dispatch_action(DebugSlowly);
    wait_for(&workspace, &mut cx, "the first pause", |this| {
        matches!(this.program_status(), Some(Status::Paused { .. }))
    });
    assert_eq!(on_show(&mut cx), Some(ViewId::Variables));
    cx.dispatch_action(StepOver);
    wait_for(&workspace, &mut cx, "the next value", |this| {
        this.variable_names().iter().any(|name| name == "a")
    });
    cx.dispatch_action(StopProgram);
    wait_for(&workspace, &mut cx, "the program to stop", finished);
}

#[test]
fn the_tools_and_help_dialogs_open() {
    let (_, mut cx) = open();
    let dialogs: [Box<dyn Action>; 4] = [
        Box::new(ConfigureInterpreter),
        Box::new(ShowHelp),
        Box::new(ShowFeatures),
        Box::new(SendFeedback),
    ];
    for action in dialogs {
        cx.update(|window, cx| window.dispatch_action(action, cx));
        cx.run_until_parked();
        cx.update(|window, cx| {
            assert!(window.has_active_dialog(cx));
            window.close_all_dialogs(cx);
        });
        cx.run_until_parked();
    }
}

/// A dialog rises 8 px as it fades in and a panel slides 16 px, as in PyDE
/// 0.3.3, at every interface size.
#[test]
fn dialogs_and_panels_travel_as_in_pyde_0_3_3() {
    use gpui_kit::component::ActiveTheme as _;
    let (_, mut cx) = open();
    cx.update(|_, cx| {
        let motion = &cx.theme().motion;
        assert_eq!(motion.distance_short, pyde_app::components::u(8.));
        assert_eq!(motion.distance_medium, pyde_app::components::u(16.));
    });
}
