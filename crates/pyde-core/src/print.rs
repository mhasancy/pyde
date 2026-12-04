//! Printing a program.
//!
//! GPUI cannot print, so the program is written as a web page with its code
//! coloured, and the browser prints it. The page uses the Light theme, because
//! paper is white.

use crate::syntax::{self, KEYWORDS};
use crate::theme::{Color, LIGHT};

fn css(colour: Color) -> String {
    format!("#{:02x}{:02x}{:02x}", colour.r, colour.g, colour.b)
}

fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for character in text.chars() {
        match character {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            other => out.push(other),
        }
    }
    out
}

/// The coloured pieces of the code: byte ranges and a CSS class, in order and
/// never overlapping.
fn pieces(source: &str) -> Vec<(usize, usize, &'static str)> {
    let mut out = Vec::new();
    let Some(tree) = syntax::parse_tree(source) else {
        return out;
    };
    let mut stack = vec![tree.root_node()];
    while let Some(node) = stack.pop() {
        let class = match node.kind() {
            "comment" => Some("c"),
            "string" | "concatenated_string" => Some("s"),
            "integer" | "float" | "true" | "false" | "none" => Some("n"),
            kind if !node.is_named() && KEYWORDS.contains(&kind) => Some("k"),
            _ => None,
        };
        if let Some(class) = class {
            // A string or a comment is coloured whole; its insides are not.
            out.push((node.start_byte(), node.end_byte(), class));
            continue;
        }
        let name = match node.kind() {
            "function_definition" => node.child_by_field_name("name").map(|n| (n, "f")),
            "class_definition" => node.child_by_field_name("name").map(|n| (n, "t")),
            "call" => node
                .child_by_field_name("function")
                .and_then(|function| match function.kind() {
                    "identifier" => Some(function),
                    "attribute" => function.child_by_field_name("attribute"),
                    _ => None,
                })
                .map(|n| (n, "f")),
            _ => None,
        };
        if let Some((name, class)) = name {
            out.push((name.start_byte(), name.end_byte(), class));
        }
        let mut cursor = node.walk();
        let children: Vec<_> = node.children(&mut cursor).collect();
        // Children go on the stack last first, so they come off in order.
        stack.extend(children.into_iter().rev());
    }
    out.sort_by_key(|piece| piece.0);
    // A name piece can sit inside an earlier string piece; drop overlaps.
    let mut last_end = 0;
    out.retain(|piece| {
        let keep = piece.0 >= last_end;
        if keep {
            last_end = piece.1;
        }
        keep
    });
    out
}

/// The code as one web page that opens the print dialog when it loads.
pub fn to_html(source: &str, title: &str) -> String {
    let code = &LIGHT.syntax;
    let mut body = String::with_capacity(source.len() * 2);
    let mut last = 0;
    for (start, end, class) in pieces(source) {
        body.push_str(&escape(&source[last..start]));
        // Each line is wrapped in its own span below, so a piece that spans
        // lines (a docstring, say) is closed and opened again at each break.
        let piece: Vec<String> = source[start..end]
            .split('\n')
            .map(|part| format!("<span class=\"{class}\">{}</span>", escape(part)))
            .collect();
        body.push_str(&piece.join("\n"));
        last = end;
    }
    body.push_str(&escape(&source[last..]));
    let lines: String = body
        .split('\n')
        .map(|line| format!("<span class=\"l\">{line}</span>\n"))
        .collect();
    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>{title}</title>
<style>
  body {{ font-family: "JetBrains Mono", Consolas, "SF Mono", monospace; color: {text}; margin: 24px; }}
  h1 {{ font: 600 14px system-ui, sans-serif; margin: 0 0 12px; }}
  pre {{ font: inherit; font-size: 11pt; line-height: 1.45; margin: 0; counter-reset: line; white-space: pre-wrap; }}
  .l {{ counter-increment: line; }}
  .l::before {{ content: counter(line); display: inline-block; width: 3em; margin-right: 1em; text-align: right; color: {muted}; }}
  .k {{ color: {keyword}; font-weight: 700; }}
  .f {{ color: {call}; font-weight: 700; }}
  .s {{ color: {string}; }}
  .n {{ color: {number}; font-weight: 700; }}
  .c {{ color: {comment}; font-style: italic; }}
  .t {{ color: {class}; }}
</style>
</head>
<body>
<h1>{title}</h1>
<pre>{lines}</pre>
<script>window.addEventListener("load", function () {{ window.print(); }});</script>
</body>
</html>
"#,
        title = escape(title),
        text = css(LIGHT.text),
        muted = css(LIGHT.muted_text),
        keyword = css(code.keyword),
        call = css(code.call),
        string = css(code.string),
        number = css(code.number),
        comment = css(code.comment),
        class = css(code.class),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_page_colours_the_code_and_keeps_every_character() {
        let source = "# note\ndef f(x):\n    return x < 2 and \"a&b\"\nprint(f(1))\n";
        let html = to_html(source, "my <program>.py");
        assert!(html.contains("<span class=\"c\"># note</span>"));
        assert!(html.contains("<span class=\"k\">def</span>"));
        assert!(html.contains("<span class=\"f\">f</span>"));
        assert!(html.contains("<span class=\"s\">&quot;a&amp;b&quot;</span>"));
        assert!(html.contains("x &lt; <span class=\"n\">2</span>"));
        assert!(html.contains("<title>my &lt;program&gt;.py</title>"));
        assert!(html.contains("window.print()"));
    }

    #[test]
    fn a_docstring_keeps_its_colour_on_every_line() {
        let html = to_html("\"\"\"One.\nTwo.\"\"\"\n", "doc.py");
        assert!(html.contains(
            "<span class=\"l\"><span class=\"s\">&quot;&quot;&quot;One.</span></span>\n\
             <span class=\"l\"><span class=\"s\">Two.&quot;&quot;&quot;</span></span>"
        ));
    }

    #[test]
    fn pieces_never_overlap() {
        let source = "print(f\"{len(x)}\")\n";
        let pieces = pieces(source);
        for pair in pieces.windows(2) {
            assert!(pair[0].1 <= pair[1].0, "{pieces:?}");
        }
    }
}
