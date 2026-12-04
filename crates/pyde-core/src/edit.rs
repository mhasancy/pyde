//! Changes to whole lines of code: comments, and tabs turned into spaces.
//!
//! Each function takes text and returns the changed text, so the editor can
//! apply the result as one step the learner can undo.

use std::ops::Range;

/// The byte range of the whole lines a selection touches, without the line
/// break after the last one.
///
/// A selection that ends at the very start of a line does not take that line
/// in, which is how editors behave after selecting lines with the mouse.
pub fn line_span(text: &str, selection: Range<usize>) -> Range<usize> {
    let start = selection.start.min(text.len());
    let mut end = selection.end.clamp(start, text.len());
    if end > start && text[..end].ends_with('\n') {
        end -= 1;
    }
    let line_start = text[..start].rfind('\n').map_or(0, |index| index + 1);
    let line_end = text[end..]
        .find('\n')
        .map_or(text.len(), |index| end + index);
    line_start..line_end
}

fn is_blank(line: &str) -> bool {
    line.trim().is_empty()
}

fn indent_of(line: &str) -> usize {
    line.len() - line.trim_start_matches([' ', '\t']).len()
}

/// Whether every line that has code is a comment.
fn all_commented(lines: &str) -> bool {
    let mut any = false;
    for line in lines.split('\n').filter(|line| !is_blank(line)) {
        any = true;
        if !line.trim_start().starts_with('#') {
            return false;
        }
    }
    any
}

/// Puts `# ` in front of every line that has code, at the smallest indent of
/// those lines, so the code keeps its shape. Blank lines stay blank.
pub fn comment_out(lines: &str) -> String {
    let indent = lines
        .split('\n')
        .filter(|line| !is_blank(line))
        .map(indent_of)
        .min()
        .unwrap_or(0);
    lines
        .split('\n')
        .map(|line| {
            if is_blank(line) {
                line.to_string()
            } else {
                format!("{}# {}", &line[..indent], &line[indent..])
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Takes the first `#` (and one space after it) off every commented line.
pub fn uncomment(lines: &str) -> String {
    lines
        .split('\n')
        .map(|line| {
            let indent = indent_of(line);
            let rest = &line[indent..];
            let rest = rest
                .strip_prefix("# ")
                .or_else(|| rest.strip_prefix('#'))
                .unwrap_or(rest);
            format!("{}{rest}", &line[..indent])
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Uncomments the lines when they are all comments, and comments them out
/// otherwise.
pub fn toggle_comment(lines: &str) -> String {
    if all_commented(lines) {
        uncomment(lines)
    } else {
        comment_out(lines)
    }
}

/// Replaces every tab with spaces, up to the next tab stop, so the code looks
/// the same as before.
pub fn tabs_to_spaces(text: &str, tab_size: usize) -> String {
    let tab_size = tab_size.max(1);
    let mut out = String::with_capacity(text.len());
    let mut column = 0;
    for character in text.chars() {
        match character {
            '\t' => {
                let spaces = tab_size - column % tab_size;
                out.extend(std::iter::repeat_n(' ', spaces));
                column += spaces;
            }
            '\n' => {
                out.push('\n');
                column = 0;
            }
            other => {
                out.push(other);
                column += 1;
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_span_covers_whole_lines() {
        let text = "one\ntwo\nthree\n";
        assert_eq!(&text[line_span(text, 5..6)], "two");
        assert_eq!(&text[line_span(text, 1..9)], "one\ntwo\nthree");
        // Ending at the start of a line leaves that line out.
        assert_eq!(&text[line_span(text, 0..8)], "one\ntwo");
        // An empty selection still means its own line.
        assert_eq!(&text[line_span(text, 0..0)], "one");
    }

    #[test]
    fn commenting_keeps_the_shape_of_the_code() {
        let code = "if x:\n    print(x)\n\n    y = 1";
        assert_eq!(comment_out(code), "# if x:\n#     print(x)\n\n#     y = 1");
        let block = "    a = 1\n        b = 2";
        assert_eq!(comment_out(block), "    # a = 1\n    #     b = 2");
    }

    #[test]
    fn uncommenting_undoes_commenting() {
        let code = "def f():\n    return 1\n";
        assert_eq!(uncomment(&comment_out(code)), code);
        assert_eq!(uncomment("#x = 1"), "x = 1");
        assert_eq!(uncomment("x = 1  # note"), "x = 1  # note");
    }

    #[test]
    fn toggling_twice_gives_the_code_back() {
        let code = "x = 1\n# already a note\ny = 2";
        let once = toggle_comment(code);
        assert!(once.lines().all(|line| line.starts_with('#')));
        assert_eq!(toggle_comment(&once), code);
    }

    #[test]
    fn tabs_become_spaces_up_to_the_next_stop() {
        assert_eq!(tabs_to_spaces("\tx", 4), "    x");
        assert_eq!(tabs_to_spaces("ab\tc", 4), "ab  c");
        assert_eq!(tabs_to_spaces("a\n\tb", 2), "a\n  b");
    }
}
