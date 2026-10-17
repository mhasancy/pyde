//! Reading and saving the learner's `.py` files.
//!
//! Paths come from the native Open/Save dialogs in the UI. Saves are atomic
//! (write a sibling temp file, then rename) so a crash never leaves half a file.

use std::fs;
use std::path::{Path, PathBuf};

const MAX_FILE_BYTES: u64 = 5 * 1024 * 1024;

pub fn read_text(path: &Path) -> Result<String, String> {
    let size = fs::metadata(path).map_err(|e| e.to_string())?.len();
    if size > MAX_FILE_BYTES {
        return Err("This file is larger than 5 MB, which is too big to edit in PyDE.".into());
    }
    let bytes = fs::read(path).map_err(|e| e.to_string())?;
    let text = match String::from_utf8(bytes) {
        Ok(text) => text,
        Err(error) => String::from_utf8_lossy(error.as_bytes()).into_owned(),
    };
    Ok(text
        .strip_prefix('\u{FEFF}')
        .map(str::to_string)
        .unwrap_or(text))
}

pub fn write_text(path: &Path, contents: &str) -> Result<(), String> {
    let file_name = path.file_name().ok_or("Invalid file name.")?;
    let mut temp_name = file_name.to_os_string();
    temp_name.push(".pyde-tmp");
    let temp = path.with_file_name(temp_name);
    fs::write(&temp, contents).map_err(|e| e.to_string())?;
    fs::rename(&temp, path).map_err(|e| {
        let _ = fs::remove_file(&temp);
        e.to_string()
    })
}

#[tauri::command]
pub async fn read_text_file(path: String) -> Result<String, String> {
    read_text(&PathBuf::from(path))
}

#[tauri::command]
pub async fn write_text_file(path: String, contents: String) -> Result<(), String> {
    write_text(&PathBuf::from(path), &contents)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_path(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("pyde-files-test-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        dir.join(name)
    }

    #[test]
    fn round_trips_unicode_text() {
        let path = temp_path("hello.py");
        write_text(&path, "print('সালাম')\n").unwrap();
        assert_eq!(read_text(&path).unwrap(), "print('সালাম')\n");
        assert!(!path.with_file_name("hello.py.pyde-tmp").exists());
    }

    #[test]
    fn strips_byte_order_mark() {
        let path = temp_path("bom.py");
        fs::write(&path, "\u{FEFF}x = 1\n").unwrap();
        assert_eq!(read_text(&path).unwrap(), "x = 1\n");
    }

    #[test]
    fn overwrites_existing_file() {
        let path = temp_path("over.py");
        write_text(&path, "old").unwrap();
        write_text(&path, "new").unwrap();
        assert_eq!(read_text(&path).unwrap(), "new");
    }
}
