//! Checks the code editor.

use pyde_app::editor::Editor;

fn editor(text: &str) -> Editor {
    Editor::new(text)
}

#[test]
fn the_text_is_kept() {
    let code = editor("print('hi')\n");
    assert_eq!(code.text(), "print('hi')\n");
    assert_eq!(code.line_count(), 2);
}

#[test]
fn text_is_inserted_at_the_caret() {
    let mut code = editor("ab");
    code.set_caret(1, false);
    code.insert("X");
    assert_eq!(code.text(), "aXb");
    assert_eq!(code.cursor(), 2);
}

#[test]
fn a_selection_is_replaced() {
    let mut code = editor("hello world");
    code.set_caret(6, false);
    code.set_caret(11, true);
    assert_eq!(code.selected_text().as_deref(), Some("world"));
    code.insert("there");
    assert_eq!(code.text(), "hello there");
}
#[test]
fn backspace_removes_one_character() {
    let mut code = editor("abc");
    code.set_caret(3, false);
    code.backspace();
    assert_eq!(code.text(), "ab");
}

#[test]
fn undo_and_redo_work() {
    let mut code = editor("a");
    code.insert("b");
    assert_eq!(code.text(), "ab");
    code.undo();
    assert_eq!(code.text(), "a");
    code.redo();
    assert_eq!(code.text(), "ab");
}

#[test]
fn a_new_line_keeps_the_indent() {
    let mut code = editor("    print(1)");
    code.set_caret(12, false);
    code.newline();
    assert_eq!(code.text(), "    print(1)\n    ");
}

#[test]
fn a_new_line_after_a_colon_indents_more() {
    let mut code = editor("if x:");
    code.set_caret(5, false);
    code.newline();
    assert_eq!(code.text(), "if x:\n    ");
}

#[test]
fn tab_inserts_spaces() {
    let mut code = editor("a");
    code.set_caret(1, false);
    code.indent();
    assert_eq!(code.text(), "a    ");
}

#[test]
fn shift_tab_removes_the_indent() {
    let mut code = editor("    a");
    code.set_caret(5, false);
    code.dedent();
    assert_eq!(code.text(), "a");
}

#[test]
fn a_comment_can_be_turned_on_and_off() {
    let mut code = editor("x = 1\n");
    code.set_caret(0, false);
    code.toggle_comment();
    assert_eq!(code.text(), "# x = 1\n");
    code.set_caret(0, false);
    code.toggle_comment();
    assert_eq!(code.text(), "x = 1\n");
}

#[test]
fn the_position_of_the_caret_is_known() {
    let code = editor("one\ntwo\nthree");
    assert_eq!(code.position(0), (1, 1));
    assert_eq!(code.position(4), (2, 1));
    assert_eq!(code.position(9), (3, 2));
}

#[test]
fn a_place_in_the_text_is_found_from_a_line_and_column() {
    let code = editor("one\ntwo\nthree");
    assert_eq!(code.offset(1, 1), 0);
    assert_eq!(code.offset(2, 1), 4);
    assert_eq!(code.offset(3, 2), 9);
}

#[test]
fn a_word_is_found() {
    let code = editor("print(hello)");
    assert_eq!(code.word_at(6), (6, 11));
    assert_eq!(code.word_at(0), (0, 5));
}

#[test]
fn the_caret_moves_by_character() {
    let mut code = editor("abc");
    code.set_caret(0, false);
    code.move_by(2, false);
    assert_eq!(code.cursor(), 2);
    code.move_by(-1, false);
    assert_eq!(code.cursor(), 1);
}

#[test]
fn the_caret_moves_by_word() {
    let mut code = editor("print hello world");
    code.set_caret(0, false);
    code.move_by_word(true, false);
    assert_eq!(code.cursor(), 5);
    code.move_by_word(true, false);
    assert_eq!(code.cursor(), 11);
}

#[test]
fn everything_can_be_selected() {
    let mut code = editor("abc");
    code.select_all();
    assert_eq!(code.selected_text().as_deref(), Some("abc"));
}

#[test]
fn the_text_can_be_replaced_wholesale() {
    let mut code = editor("old");
    code.set_text("new");
    assert_eq!(code.text(), "new");
}
