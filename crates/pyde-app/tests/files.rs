//! Opening, editing, checking, saving and closing files in a headless window.
//! A learner must never lose work: every close with unsaved changes asks
//! first.

use std::path::{Path, PathBuf};
use std::time::Duration;

use gpui_kit::base::Root;
use gpui_kit::component::WindowExt as _;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::*;
use pyde_app::actions::*;
use pyde_app::recents;
use pyde_app::workspace::Workspace;
use pyde_core::settings::Settings;
// `gpui_kit::*` brings GPUI's own `test` macro; these are plain tests.
use core::prelude::v1::test;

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

/// A folder of its own for each test, so tests never share files.
fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("pyde-test-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn write(path: &Path, text: &str) -> PathBuf {
    std::fs::write(path, text).unwrap();
    path.to_path_buf()
}

fn open_file(workspace: &Entity<Workspace>, cx: &mut VisualTestContext, path: &Path) {
    let path = path.to_path_buf();
    workspace.update_in(cx, |this, window, cx| this.open_path(path, window, cx));
    cx.run_until_parked();
}

/// Replaces the text of the file on show, as typing would.
fn type_text(workspace: &Entity<Workspace>, cx: &mut VisualTestContext, text: &str) {
    let editor = workspace.read_with(cx, |this, _| this.editor().clone());
    let text = text.to_string();
    cx.update(|window, cx| editor.update(cx, |state, cx| state.replace_all(text, window, cx)));
    cx.run_until_parked();
}

fn names(workspace: &Entity<Workspace>, cx: &mut VisualTestContext) -> Vec<String> {
    workspace.read_with(cx, |this, _| {
        this.documents()
            .iter()
            .map(|doc| doc.name.clone())
            .collect()
    })
}

fn active_dirty(workspace: &Entity<Workspace>, cx: &mut VisualTestContext) -> bool {
    workspace.read_with(cx, |this, _| this.active().dirty)
}

#[test]
fn a_relative_path_is_kept_whole_so_the_program_finds_its_file() {
    let (workspace, mut cx) = open();
    // Tests run in the crate's folder.
    open_file(&workspace, &mut cx, Path::new("../../examples/loops.py"));
    workspace.read_with(&cx, |this, _| {
        let path = this.active().path.clone().expect("opened from a file");
        assert!(path.is_absolute(), "{path:?}");
        assert!(path.ends_with("examples/loops.py"), "{path:?}");
    });
}

#[test]
fn an_example_opens_in_a_new_unsaved_tab() {
    let (workspace, mut cx) = open();
    let before = names(&workspace, &mut cx).len();
    cx.dispatch_action(NewFromExample {
        file_name: "guessing_game.py".into(),
    });
    cx.run_until_parked();
    let after = names(&workspace, &mut cx);
    assert_eq!(after.len(), before + 1, "{after:?}");
    workspace.read_with(&cx, |this, cx| {
        let doc = this.active();
        assert_eq!(doc.name, "guessing_game.py");
        assert!(doc.path.is_none(), "saved where the learner chooses");
        assert!(doc.text(cx).contains("random.randint"));
    });
    assert!(
        active_dirty(&workspace, &mut cx),
        "Save asks where to keep it"
    );
}

#[test]
fn the_welcome_program_opens_first_and_is_not_unsaved_work() {
    let (workspace, mut cx) = open();
    assert_eq!(names(&workspace, &mut cx), ["untitled.py"]);
    assert!(!active_dirty(&workspace, &mut cx));
}

#[test]
fn file_tabs_report_changes_and_switch_from_the_keyboard() {
    let (workspace, mut cx) = open();
    type_text(&workspace, &mut cx, "print(2)\n");
    cx.dispatch_action(NewFile);
    let (first, second) =
        workspace.read_with(&cx, |this, _| (this.documents()[0].id, this.active().id));

    cx.update(|window, cx| {
        window.render_frame(cx);
        let tab = window.find(("tab", first));
        assert_eq!(tab.role(), Some(Role::Tab));
        assert_eq!(tab.label(), Some("untitled.py"));
        assert_eq!(tab.description(), Some("Unsaved changes"));
        assert_eq!(tab.selected(), Some(false));
        assert_eq!(window.find(("tab", second)).selected(), Some(true));

        window.blur(cx);
    });
    for _ in 0..40 {
        cx.update(|window, cx| {
            window.focus_next(cx);
            window.render_frame(cx);
        });
        if cx.update(|window, _| {
            window.find(("tab", second)).focused() == Some(true)
                && window.find(("close-tab", second)).focused() == Some(false)
        }) {
            break;
        }
    }
    cx.update(|window, cx| {
        assert_eq!(window.find(("tab", second)).focused(), Some(true));
        window.press("left", cx);
        assert_eq!(window.find(("tab", first)).focused(), Some(true));
        assert_eq!(window.find(("tab", second)).selected(), Some(true));
        window.press("enter", cx);
        assert_eq!(window.find(("tab", first)).selected(), Some(true));
        let view = workspace.read(cx);
        assert_eq!(view.active().id, first);
        assert!(view.editor().read(cx).focus_handle(cx).is_focused(window));
    });
}

#[test]
fn file_shortcuts_wrap_and_reveal_the_chosen_tab() {
    let (workspace, mut cx) = open();
    for _ in 0..16 {
        cx.dispatch_action(NewFile);
    }
    cx.update(|window, cx| {
        let docs = workspace.read(cx).documents();
        let first = docs[0].id;
        let second = docs[1].id;
        let last = docs.last().unwrap().id;

        for (key, expected) in [
            ("ctrl-tab", first),
            ("ctrl-tab", second),
            ("ctrl-shift-tab", first),
            ("ctrl-shift-tab", last),
        ] {
            window.press(key, cx);
            assert_eq!(workspace.read(cx).active().id, expected);
            let tab = window.find(("tab", expected)).bounds();
            assert!(tab.left() >= px(0.));
            assert!(tab.right() <= window.find("new-file").bounds().left());
        }
    });
}

#[test]
fn a_missing_file_named_at_start_is_reported_not_a_crash() {
    let cx = TestAppContext::single();
    cx.update(|cx| pyde_app::init(Settings::default(), false, cx));
    let missing = folder("missing-at-start").join("not-there.py");
    cx.update(|cx| pyde_app::open_main_window(vec![missing], cx));
    cx.run_until_parked();
    assert_eq!(cx.update(|cx| cx.windows().len()), 1);
}

#[test]
fn an_opened_file_gets_its_own_tab_and_a_place_in_recent_files() {
    let dir = folder("open");
    let path = write(&dir.join("loops.py"), "for n in range(3):\n    print(n)\n");
    let (workspace, mut cx) = open();
    open_file(&workspace, &mut cx, &path);
    assert_eq!(names(&workspace, &mut cx), ["untitled.py", "loops.py"]);
    let text = workspace.read_with(&cx, |this, cx| this.active().text(cx));
    assert!(text.starts_with("for n"));
    assert!(cx.update(|_, cx| recents::list(cx).contains(&path)));

    // Opening it again shows the same tab.
    open_file(&workspace, &mut cx, &path);
    assert_eq!(names(&workspace, &mut cx).len(), 2);
}

#[test]
fn a_new_empty_file_gives_its_place_to_an_opened_one() {
    let dir = folder("blank");
    let path = write(&dir.join("blank.py"), "x = 1\n");
    let (workspace, mut cx) = open();
    cx.dispatch_action(NewFile);
    cx.run_until_parked();
    assert_eq!(names(&workspace, &mut cx), ["untitled.py", "untitled 2.py"]);
    open_file(&workspace, &mut cx, &path);
    assert_eq!(names(&workspace, &mut cx), ["untitled.py", "blank.py"]);
}

#[test]
fn saving_writes_the_file_and_clears_the_mark() {
    let dir = folder("save");
    let path = write(&dir.join("save.py"), "x = 1\n");
    let (workspace, mut cx) = open();
    open_file(&workspace, &mut cx, &path);
    type_text(&workspace, &mut cx, "x = 2\n");
    assert!(active_dirty(&workspace, &mut cx));

    cx.dispatch_action(Save);
    cx.run_until_parked();
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "x = 2\n");
    assert!(!active_dirty(&workspace, &mut cx));
}

#[test]
fn save_as_asks_where_and_adds_the_py_ending() {
    let dir = folder("save-as");
    let (workspace, mut cx) = open();
    cx.dispatch_action(NewFile);
    cx.run_until_parked();
    type_text(&workspace, &mut cx, "print('hi')\n");

    cx.dispatch_action(SaveAs);
    cx.run_until_parked();
    assert!(cx.did_prompt_for_new_path());
    let chosen = dir.join("greeting");
    cx.simulate_new_path_selection(move |_| Some(chosen));
    cx.run_until_parked();

    let saved = dir.join("greeting.py");
    assert_eq!(std::fs::read_to_string(&saved).unwrap(), "print('hi')\n");
    assert_eq!(names(&workspace, &mut cx)[1], "greeting.py");
    assert!(!active_dirty(&workspace, &mut cx));
}

#[test]
fn save_as_asks_before_the_py_ending_replaces_a_file() {
    let dir = folder("save-as-replace");
    let existing = write(&dir.join("game.py"), "score = 10\n");
    let (workspace, mut cx) = open();
    cx.dispatch_action(NewFile);
    cx.run_until_parked();
    type_text(&workspace, &mut cx, "print('new')\n");

    cx.dispatch_action(SaveAs);
    cx.run_until_parked();
    let chosen = dir.join("game");
    cx.simulate_new_path_selection(move |_| Some(chosen));
    cx.run_until_parked();
    assert!(cx.has_pending_prompt(), "game.py is not replaced unasked");
    cx.simulate_prompt_answer("Cancel");
    cx.run_until_parked();
    assert_eq!(std::fs::read_to_string(&existing).unwrap(), "score = 10\n");
    assert!(active_dirty(&workspace, &mut cx));
}

#[test]
fn a_file_open_in_another_tab_is_not_saved_over() {
    let dir = folder("open-elsewhere");
    let path = write(&dir.join("shared.py"), "x = 1\n");
    let (workspace, mut cx) = open();
    open_file(&workspace, &mut cx, &path);
    cx.dispatch_action(NewFile);
    cx.run_until_parked();
    type_text(&workspace, &mut cx, "x = 2\n");

    cx.dispatch_action(SaveAs);
    cx.run_until_parked();
    let chosen = path.clone();
    cx.simulate_new_path_selection(move |_| Some(chosen));
    cx.run_until_parked();
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "x = 1\n");
    assert_eq!(
        names(&workspace, &mut cx),
        ["untitled.py", "shared.py", "untitled 2.py"]
    );
}

#[test]
fn closing_a_changed_file_asks_first() {
    let dir = folder("close");
    let path = write(&dir.join("keep.py"), "x = 1\n");
    let (workspace, mut cx) = open();
    open_file(&workspace, &mut cx, &path);
    type_text(&workspace, &mut cx, "x = 99\n");

    cx.dispatch_action(CloseFile);
    cx.run_until_parked();
    assert!(
        cx.has_pending_prompt(),
        "unsaved work is never dropped silently"
    );
    cx.simulate_prompt_answer("Cancel");
    cx.run_until_parked();
    assert_eq!(names(&workspace, &mut cx).len(), 2);

    cx.dispatch_action(CloseFile);
    cx.run_until_parked();
    cx.simulate_prompt_answer("Don't Save");
    cx.run_until_parked();
    assert_eq!(names(&workspace, &mut cx), ["untitled.py"]);
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "x = 1\n");
}

#[test]
fn closing_the_window_with_changes_asks_first() {
    let (workspace, mut cx) = open();
    type_text(&workspace, &mut cx, "name = 'Ada'\n");
    cx.dispatch_action(CloseWindow);
    cx.run_until_parked();
    assert!(cx.has_pending_prompt());
    cx.simulate_prompt_answer("Cancel");
    cx.run_until_parked();
    assert!(active_dirty(&workspace, &mut cx));
}

#[test]
fn the_last_file_closed_leaves_an_empty_one() {
    let (workspace, mut cx) = open();
    cx.dispatch_action(CloseFile);
    cx.run_until_parked();
    assert_eq!(names(&workspace, &mut cx), ["untitled.py"]);
    let text = workspace.read_with(&cx, |this, cx| this.active().text(cx));
    assert!(text.is_empty());
}

#[test]
fn the_live_check_marks_a_problem() {
    let (workspace, mut cx) = open();
    type_text(&workspace, &mut cx, "print(nme)\n");
    cx.executor().advance_clock(Duration::from_millis(400));
    cx.run_until_parked();
    let problems = workspace.read_with(&cx, |this, cx| {
        this.editor()
            .read(cx)
            .diagnostics()
            .map_or(0, |set| set.len())
    });
    assert!(problems > 0, "an unknown name is underlined");
}

#[test]
fn toggle_comment_comments_the_selected_lines_and_back() {
    let (workspace, mut cx) = open();
    type_text(&workspace, &mut cx, "a = 1\nb = 2\n");
    let editor = workspace.read_with(&cx, |this, _| this.editor().clone());
    cx.update(|_, cx| editor.update(cx, |state, cx| state.set_selected_range(0..8, cx)));

    cx.dispatch_action(ToggleComment);
    cx.run_until_parked();
    let text = editor.read_with(&cx, |state, _| state.value().to_string());
    assert_eq!(text, "# a = 1\n# b = 2\n");

    cx.dispatch_action(ToggleComment);
    cx.run_until_parked();
    let text = editor.read_with(&cx, |state, _| state.value().to_string());
    assert_eq!(text, "a = 1\nb = 2\n");
}

#[test]
fn go_to_line_moves_the_cursor() {
    let (workspace, mut cx) = open();
    type_text(&workspace, &mut cx, "a = 1\nb = 2\nc = 3\n");
    cx.dispatch_action(GoToLine);
    cx.run_until_parked();
    assert!(cx.update(|window, cx| window.has_active_dialog(cx)));
    cx.simulate_keystrokes("3 enter");
    cx.run_until_parked();
    let line = workspace.read_with(&cx, |this, cx| {
        this.editor().read(cx).cursor_position().line
    });
    assert_eq!(line, 2);
    assert!(!cx.update(|window, cx| window.has_active_dialog(cx)));
}

#[test]
fn find_selects_the_next_match() {
    let (workspace, mut cx) = open();
    type_text(&workspace, &mut cx, "total = 0\ntotal += 1\n");
    let editor = workspace.read_with(&cx, |this, _| this.editor().clone());
    cx.update(|_, cx| editor.update(cx, |state, cx| state.set_selected_range(0..0, cx)));

    cx.dispatch_action(FindReplace);
    cx.run_until_parked();
    cx.simulate_input("total");
    cx.run_until_parked();
    let selected = editor.read_with(&cx, |state, _| state.selected_range());
    assert_eq!(selected, 0..5);

    cx.dispatch_action(FindNext);
    cx.run_until_parked();
    let selected = editor.read_with(&cx, |state, _| state.selected_range());
    assert_eq!(selected, 10..15);
}

/// Runs a command the way the menu bar drawn on Windows and Linux does: the
/// command first, and then the closing menu gives the keys back to the code.
fn choose_in_menu_bar(
    workspace: &Entity<Workspace>,
    cx: &mut VisualTestContext,
    action: impl Action,
) {
    let editor = workspace.read_with(cx, |this, _| this.editor().clone());
    cx.update(|window, cx| {
        let code = editor.read(cx).focus_handle(cx);
        window.focus(&code, cx);
        window.dispatch_action(Box::new(action), cx);
        window.defer(cx, move |window, cx| window.focus(&code, cx));
    });
    cx.run_until_parked();
}

#[test]
fn find_from_the_menu_bar_takes_the_typing() {
    let (workspace, mut cx) = open();
    type_text(&workspace, &mut cx, "total = 0\ntotal += 1\n");
    let editor = workspace.read_with(&cx, |this, _| this.editor().clone());
    cx.update(|_, cx| editor.update(cx, |state, cx| state.set_selected_range(0..0, cx)));

    choose_in_menu_bar(&workspace, &mut cx, FindReplace);
    cx.simulate_input("total");
    cx.run_until_parked();
    let text = editor.read_with(&cx, |state, _| state.value().to_string());
    assert_eq!(
        text, "total = 0\ntotal += 1\n",
        "the typing went into the code"
    );
    let selected = editor.read_with(&cx, |state, _| state.selected_range());
    assert_eq!(selected, 0..5);
}

#[test]
fn go_to_line_from_the_menu_bar_takes_the_typing() {
    let (workspace, mut cx) = open();
    type_text(&workspace, &mut cx, "a = 1\nb = 2\nc = 3\n");
    choose_in_menu_bar(&workspace, &mut cx, GoToLine);
    cx.simulate_keystrokes("3 enter");
    cx.run_until_parked();
    let (line, text) = workspace.read_with(&cx, |this, cx| {
        let editor = this.editor().read(cx);
        (editor.cursor_position().line, editor.value().to_string())
    });
    assert_eq!(
        text, "a = 1\nb = 2\nc = 3\n",
        "the typing went into the code"
    );
    assert_eq!(line, 2);
}

#[test]
fn a_dialog_from_the_menu_bar_takes_the_typing_and_escape() {
    let (workspace, mut cx) = open();
    type_text(&workspace, &mut cx, "a = 1\n");
    choose_in_menu_bar(&workspace, &mut cx, SendFeedback);
    assert!(cx.update(|window, cx| window.has_active_dialog(cx)));
    cx.simulate_input("It stopped");
    cx.run_until_parked();
    let text = workspace.read_with(&cx, |this, cx| this.editor().read(cx).value().to_string());
    assert_eq!(text, "a = 1\n", "the typing went into the code");
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert!(!cx.update(|window, cx| window.has_active_dialog(cx)));
}

#[test]
fn replace_all_changes_every_match_as_one_step() {
    let (workspace, mut cx) = open();
    type_text(&workspace, &mut cx, "total = 0\ntotal += 1\nprint(total)\n");
    let editor = workspace.read_with(&cx, |this, _| this.editor().clone());

    cx.dispatch_action(FindReplace);
    cx.run_until_parked();
    cx.simulate_input("total");
    cx.run_until_parked();
    workspace.update_in(&mut cx, |this, window, cx| {
        this.set_replacement("count", window, cx);
        this.replace_all(window, cx);
    });
    cx.run_until_parked();
    let text = editor.read_with(&cx, |state, _| state.value().to_string());
    assert_eq!(text, "count = 0\ncount += 1\nprint(count)\n");

    // One undo in the editor brings every match back.
    cx.dispatch_action(FocusEditor);
    cx.dispatch_action(gpui_kit::component::input::Undo);
    cx.run_until_parked();
    let text = editor.read_with(&cx, |state, _| state.value().to_string());
    assert_eq!(text, "total = 0\ntotal += 1\nprint(total)\n");
}

#[test]
fn close_all_asks_once_for_every_changed_file() {
    let dir = folder("close-all");
    let a = write(&dir.join("a.py"), "a = 1\n");
    let b = write(&dir.join("b.py"), "b = 1\n");
    let (workspace, mut cx) = open();
    open_file(&workspace, &mut cx, &a);
    type_text(&workspace, &mut cx, "a = 2\n");
    open_file(&workspace, &mut cx, &b);
    type_text(&workspace, &mut cx, "b = 2\n");

    cx.dispatch_action(CloseAllFiles);
    cx.run_until_parked();
    assert!(cx.has_pending_prompt());
    cx.simulate_prompt_answer("Save");
    cx.run_until_parked();
    assert!(!cx.has_pending_prompt(), "one question covers both files");
    assert_eq!(std::fs::read_to_string(&a).unwrap(), "a = 2\n");
    assert_eq!(std::fs::read_to_string(&b).unwrap(), "b = 2\n");
    assert_eq!(names(&workspace, &mut cx), ["untitled.py"]);
}

#[test]
fn a_recent_file_that_is_gone_leaves_the_list() {
    let dir = folder("gone");
    let path = write(&dir.join("gone.py"), "x = 1\n");
    let (workspace, mut cx) = open();
    open_file(&workspace, &mut cx, &path);
    std::fs::remove_file(&path).unwrap();

    cx.dispatch_action(OpenRecent {
        path: path.display().to_string().into(),
    });
    cx.run_until_parked();
    assert!(!cx.update(|_, cx| recents::list(cx).contains(&path)));
}
