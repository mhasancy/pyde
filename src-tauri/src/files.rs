//! Reading and saving the learner's `.py` files.
//!
//! Paths come from the native Open/Save dialogs in the UI. Saves are atomic
//! (write a sibling temp file, then rename) so a crash never leaves half a file.

use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;

/// The biggest text PyDE opens for editing, and the biggest unsaved program it will run.
pub(crate) const MAX_FILE_BYTES: u64 = 5 * 1024 * 1024;

/// Move a saved file to a new path. Fails when `new` already exists, so a
/// rename never silently overwrites another file.
pub fn rename(old: &Path, new: &Path) -> Result<(), String> {
    if !old.is_file() {
        return Err("The original file is no longer on disk.".into());
    }
    if new.exists() {
        return Err(format!("{} already exists.", new.display()));
    }
    fs::rename(old, new).map_err(|e| e.to_string())
}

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

/// Move a saved file to a new path (`Move / rename…`). Fails when `new` already
/// exists, so a rename never silently overwrites another file.
#[tauri::command]
pub async fn rename_file(old: String, new: String) -> Result<(), String> {
    rename(&PathBuf::from(&old), &PathBuf::from(&new))
}

/// One entry of the Files view: name plus whether it is a folder.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FileEntry {
    pub name: String,
    pub is_dir: bool,
}

/// Show PyDE's own folder in the file manager (Tools > Open PyDE program folder…).
#[tauri::command]
pub fn reveal_app_folder() -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    use tauri_plugin_opener as opener;
    opener::reveal_item_in_dir(exe)
        .map_err(|e| format!("The file manager could not open PyDE's folder. {e}"))
}

/// The entries of a folder, folders first, then files, both by name. Used by the Files view.
pub fn list_dir(dir: &Path) -> Result<Vec<FileEntry>, String> {
    let mut entries: Vec<FileEntry> = fs::read_dir(dir)
        .map_err(|e| format!("Cannot read {}: {}", dir.display(), e))?
        .flatten()
        .map(|entry| FileEntry {
            name: entry.file_name().to_string_lossy().into_owned(),
            is_dir: entry.file_type().map(|t| t.is_dir()).unwrap_or(false),
        })
        .collect();
    entries.sort_by(|a, b| {
        b.is_dir
            .cmp(&a.is_dir)
            .then(a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    Ok(entries)
}

#[tauri::command]
pub async fn list_files(dir: String) -> Result<Vec<FileEntry>, String> {
    list_dir(&PathBuf::from(&dir))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serializes_folder_entries_for_the_frontend() {
        assert_eq!(
            serde_json::to_value(FileEntry {
                name: "examples".into(),
                is_dir: true
            })
            .unwrap(),
            serde_json::json!({ "name": "examples", "isDir": true })
        );
    }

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

    #[test]
    fn renames_only_when_target_is_free() {
        let from = temp_path("renamed-from.py");
        let to = temp_path("renamed-to.py");
        write_text(&from, "print('ok')").unwrap();
        rename(&from, &to).unwrap();
        assert!(!from.exists());
        assert_eq!(read_text(&to).unwrap(), "print('ok')");

        // An existing target must not be overwritten.
        write_text(&from, "again").unwrap();
        assert!(rename(&from, &to).is_err());
        assert_eq!(read_text(&to).unwrap(), "print('ok')");
    }

    #[test]
    fn refuses_to_rename_a_missing_file() {
        let ghost = temp_path("gone.py");
        let to = temp_path("moved.py");
        assert!(rename(&ghost, &to).is_err());
        assert!(!to.exists());
    }

    #[test]
    fn lists_a_folder_folders_first() {
        let dir = std::env::temp_dir().join(format!("pyde-files-test-list-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        fs::create_dir_all(dir.join("zeta")).unwrap();
        write_text(&dir.join("beta.py"), "1").unwrap();
        write_text(&dir.join("ALPHA.py"), "2").unwrap();

        let names: Vec<(String, bool)> = list_dir(&dir)
            .unwrap()
            .into_iter()
            .map(|entry| (entry.name, entry.is_dir))
            .collect();
        assert!(names.contains(&("zeta".into(), true)));
        assert!(names.contains(&("beta.py".into(), false)));
        assert!(names.contains(&("ALPHA.py".into(), false)));
        // Folders come before files even when the file name sorts earlier.
        let first_file = names.iter().position(|(_, is_dir)| !is_dir).unwrap();
        assert!(names[..first_file].iter().all(|(_, is_dir)| *is_dir));
        let _ = fs::remove_dir_all(&dir);
    }
}
