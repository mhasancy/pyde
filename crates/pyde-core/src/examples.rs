//! Small programs to start from: File > New from Example.
//!
//! They live in the repository's `examples/` folder and are built into the
//! program, so they work with no files beside it.

/// One example program.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Example {
    /// The name the menu shows.
    pub title: &'static str,
    /// The name of its tab, and the name offered when it is saved.
    pub file_name: &'static str,
    pub source: &'static str,
}

/// Every example, easiest first.
pub const EXAMPLES: [Example; 6] = [
    Example {
        title: "Ask a Question",
        file_name: "hello_input.py",
        source: include_str!("../../../examples/hello_input.py"),
    },
    Example {
        title: "Repeat with a Loop",
        file_name: "loops.py",
        source: include_str!("../../../examples/loops.py"),
    },
    Example {
        title: "Draw with a Turtle",
        file_name: "turtle_star.py",
        source: include_str!("../../../examples/turtle_star.py"),
    },
    Example {
        title: "Guessing Game",
        file_name: "guessing_game.py",
        source: include_str!("../../../examples/guessing_game.py"),
    },
    Example {
        title: "Step Through a Function",
        file_name: "debug_demo.py",
        source: include_str!("../../../examples/debug_demo.py"),
    },
    Example {
        title: "A Mistake to Explain",
        file_name: "error_demo.py",
        source: include_str!("../../../examples/error_demo.py"),
    },
];

/// The example with this file name.
pub fn find(file_name: &str) -> Option<&'static Example> {
    EXAMPLES
        .iter()
        .find(|example| example.file_name == file_name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analysis;

    #[test]
    fn each_example_is_clean_python_with_its_own_name() {
        let mut names = std::collections::HashSet::new();
        for example in EXAMPLES {
            assert!(names.insert(example.file_name), "{}", example.file_name);
            assert!(example.file_name.ends_with(".py"));
            assert!(!example.title.contains('!'), "{}", example.title);
            let problems = analysis::check(example.source).problems;
            // Only the example made to show a mistake has one.
            if example.file_name == "error_demo.py" {
                assert_eq!(problems.len(), 1, "{problems:?}");
            } else {
                assert!(problems.is_empty(), "{}: {problems:?}", example.file_name);
            }
        }
    }

    #[test]
    fn examples_are_found_by_file_name() {
        assert_eq!(
            find("loops.py").map(|e| e.title),
            Some("Repeat with a Loop")
        );
        assert_eq!(find("missing.py"), None);
    }
}
