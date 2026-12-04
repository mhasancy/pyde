//! Reading and writing the learner's files.
//!
//! Saves are atomic: the text goes into a uniquely named sibling file that is
//! then renamed over the destination, so a crash never leaves half a file
//! behind and an existing file keeps its permissions.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

/// The biggest text PyDE opens for editing, and the biggest unsaved program
/// it will run.
pub const MAX_FILE_BYTES: u64 = 5 * 1024 * 1024;

/// One entry of a folder listing.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct FileEntry {
    pub name: String,
    pub is_dir: bool,
}

/// Move a saved file to a new path.
///
/// Fails when the target already exists, so a rename never silently overwrites
/// another file.
pub fn rename(old: &Path, new: &Path) -> Result<(), String> {
    if !old.is_file() {
        return Err("The original file is no longer on disk.".into());
    }
    if new.exists() {
        return Err(format!("{} already exists.", new.display()));
    }
    fs::rename(old, new).map_err(|error| error.to_string())
}

/// Read a text file.
///
/// Invalid UTF-8 becomes U+FFFD rather than an error, so a file written on
/// another system still opens. A leading byte-order mark is removed.
pub fn read_text(path: &Path) -> Result<String, String> {
    let size = fs::metadata(path).map_err(|error| error.to_string())?.len();
    if size > MAX_FILE_BYTES {
        return Err("This file is larger than 5 MB, which is too big to edit in PyDE.".into());
    }
    let bytes = fs::read(path).map_err(|error| error.to_string())?;
    let text = match String::from_utf8(bytes) {
        Ok(text) => text,
        Err(error) => String::from_utf8_lossy(error.as_bytes()).into_owned(),
    };
    Ok(text
        .strip_prefix('\u{FEFF}')
        .map(str::to_string)
        .unwrap_or(text))
}

/// Write a text file, atomically.
///
/// The temporary file is created exclusively with a random name, so a planted
/// symlink is never written through.
pub fn write_text(path: &Path, contents: &str) -> Result<(), String> {
    path.file_name().ok_or("Invalid file name.")?;
    let parent = path
        .parent()
        .filter(|dir| !dir.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut temp = tempfile::Builder::new()
        .prefix(".pyde-")
        .suffix(".pyde-tmp")
        .tempfile_in(parent)
        .map_err(|error| error.to_string())?;
    temp.write_all(contents.as_bytes())
        .map_err(|error| error.to_string())?;
    if let Ok(metadata) = fs::metadata(path) {
        temp.as_file()
            .set_permissions(metadata.permissions())
            .map_err(|error| error.to_string())?;
    }
    temp.persist(path)
        .map(|_| ())
        .map_err(|error| error.error.to_string())
}

/// The entries of a folder, folders first, then files, both by name.
pub fn list_dir(dir: &Path) -> Result<Vec<FileEntry>, String> {
    let mut entries: Vec<FileEntry> = fs::read_dir(dir)
        .map_err(|error| format!("Cannot read {}: {error}", dir.display()))?
        .flatten()
        .map(|entry| FileEntry {
            name: entry.file_name().to_string_lossy().into_owned(),
            is_dir: entry.file_type().map(|kind| kind.is_dir()).unwrap_or(false),
        })
        .collect();
    entries.sort_by(|a, b| {
        b.is_dir
            .cmp(&a.is_dir)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    Ok(entries)
}

/// The folder a file lives in.
pub fn parent_of(path: &Path) -> PathBuf {
    path.parent()
        .filter(|dir| !dir.as_os_str().is_empty())
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."))
}

/// The user's home folder, where a system terminal opens.
pub fn home_folder() -> PathBuf {
    directories::UserDirs::new()
        .map(|dirs| dirs.home_dir().to_path_buf())
        .unwrap_or_else(|| PathBuf::from("."))
}

/// The folder a save dialog opens in when the file has none yet: the user's
/// Documents folder, or their home folder.
pub fn default_folder() -> PathBuf {
    directories::UserDirs::new()
        .and_then(|dirs| {
            dirs.document_dir()
                .map(Path::to_path_buf)
                .or_else(|| Some(dirs.home_dir().to_path_buf()))
        })
        .unwrap_or_else(|| PathBuf::from("."))
}

/// The path with `.py` added when it has no extension, because a learner
/// typing a name in a save dialog rarely types one.
pub fn with_py_extension(path: PathBuf) -> PathBuf {
    if path.extension().is_some() {
        path
    } else {
        path.with_extension("py")
    }
}

/// A name for a new file that no open file uses: `untitled.py`, then
/// `untitled 2.py`, and so on.
pub fn untitled_name<'a>(taken: impl IntoIterator<Item = &'a str>) -> String {
    let taken: Vec<&str> = taken.into_iter().collect();
    (1..)
        .map(|number| match number {
            1 => "untitled.py".to_string(),
            number => format!("untitled {number}.py"),
        })
        .find(|name| !taken.contains(&name.as_str()))
        .expect("there is always a free name")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_and_reads_back() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("hello.py");
        write_text(&path, "print('hi')\n").expect("writes");
        assert_eq!(read_text(&path).expect("reads"), "print('hi')\n");
    }

    #[test]
    fn a_failed_write_leaves_the_old_file_alone() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("hello.py");
        write_text(&path, "old").expect("writes");
        let error =
            write_text(&dir.path().join("missing").join("x.py"), "new").expect_err("cannot write");
        assert!(!error.is_empty());
        assert_eq!(read_text(&path).expect("reads"), "old");
    }

    #[test]
    fn refuses_to_overwrite_on_rename() {
        let dir = tempfile::tempdir().expect("temp dir");
        let first = dir.path().join("a.py");
        let second = dir.path().join("b.py");
        write_text(&first, "a").expect("writes");
        write_text(&second, "b").expect("writes");
        let error = rename(&first, &second).expect_err("refuses");
        assert!(error.contains("already exists"), "{error}");
        assert!(first.exists());
    }

    #[test]
    fn strips_a_byte_order_mark() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("bom.py");
        fs::write(&path, "\u{FEFF}print(1)\n").expect("writes");
        assert_eq!(read_text(&path).expect("reads"), "print(1)\n");
    }

    #[test]
    fn a_name_without_an_extension_gets_py() {
        assert_eq!(
            with_py_extension(PathBuf::from("game")),
            PathBuf::from("game.py")
        );
        assert_eq!(
            with_py_extension(PathBuf::from("a.txt")),
            PathBuf::from("a.txt")
        );
    }

    #[test]
    fn new_files_get_a_free_name() {
        assert_eq!(untitled_name([]), "untitled.py");
        assert_eq!(untitled_name(["untitled.py"]), "untitled 2.py");
        assert_eq!(
            untitled_name(["untitled.py", "untitled 2.py"]),
            "untitled 3.py"
        );
        assert_eq!(untitled_name(["untitled 2.py"]), "untitled.py");
    }
}
