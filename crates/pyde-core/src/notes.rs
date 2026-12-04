//! The learner's notes about a program.
//!
//! They live in a small file next to the program, `<name>.pyde-notes`, so the
//! notes move with the work.

use std::path::{Path, PathBuf};

use crate::files;

/// Where the notes for a program are kept.
pub fn path_for(program: &Path) -> PathBuf {
    let mut path = program.as_os_str().to_owned();
    path.push(".pyde-notes");
    PathBuf::from(path)
}

/// Read the notes for a program. A program without notes gives empty text.
///
/// Notes that exist but cannot be read are an error, so that saving never
/// replaces them with an empty box.
pub fn load(program: &Path) -> Result<String, String> {
    let path = path_for(program);
    if !path.try_exists().map_err(|error| error.to_string())? {
        return Ok(String::new());
    }
    files::read_text(&path)
}

/// Write the notes for a program.
pub fn save(program: &Path, text: &str) -> Result<(), String> {
    files::write_text(&path_for(program), text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notes_sit_next_to_the_program() {
        assert_eq!(
            path_for(Path::new("work/sum.py")),
            PathBuf::from("work/sum.py.pyde-notes")
        );
    }

    #[test]
    fn saved_notes_are_read_back() {
        let folder = tempfile::tempdir().expect("a folder");
        let program = folder.path().join("sum.py");
        assert_eq!(load(&program), Ok(String::new()));
        save(&program, "Remember the total.").expect("saves");
        assert_eq!(load(&program), Ok("Remember the total.".to_string()));
    }

    #[test]
    fn notes_that_cannot_be_read_are_not_empty_notes() {
        let folder = tempfile::tempdir().expect("a folder");
        let program = folder.path().join("sum.py");
        std::fs::create_dir(path_for(&program)).expect("a folder in the way");
        assert!(load(&program).is_err());
    }
}
