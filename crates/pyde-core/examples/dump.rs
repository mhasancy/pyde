//! Prints the parse tree of a Python file. Used while working on the parser.
//!
//!     cargo run -p pyde-core --example dump -- file.py

fn main() {
    let source = std::env::args()
        .nth(1)
        .and_then(|path| std::fs::read_to_string(path).ok())
        .unwrap_or_else(|| "x = 1\nfor item in [1]:\n    print(item)\n".to_string());
    let mut parser = tree_sitter::Parser::new();
    parser
        .set_language(&tree_sitter_python::LANGUAGE.into())
        .expect("a parser");
    let tree = parser.parse(source.as_bytes(), None).expect("a tree");
    println!("{}", tree.root_node().to_sexp());
}
