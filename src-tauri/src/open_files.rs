//! Files passed by the operating system wait here until the editor is ready.

use std::path::PathBuf;
use std::sync::Mutex;

#[derive(Default)]
pub struct OpenFiles(Mutex<Vec<String>>);

impl OpenFiles {
    pub fn add(&self, paths: impl IntoIterator<Item = PathBuf>) {
        let mut pending = self.0.lock().unwrap_or_else(|e| e.into_inner());
        for path in paths {
            let Some(text) = path.to_str() else {
                continue;
            };
            if text.starts_with('-') {
                continue;
            }
            let path = if text.contains("://") {
                let Some(path) = tauri::Url::parse(text)
                    .ok()
                    .and_then(|url| url.to_file_path().ok())
                else {
                    continue;
                };
                path
            } else {
                path
            };
            if !path.extension().is_some_and(|ext| {
                ext.eq_ignore_ascii_case("py") || ext.eq_ignore_ascii_case("pyw")
            }) {
                continue;
            }
            if let Ok(path) = std::path::absolute(path)
                && let Some(path) = path.to_str()
            {
                pending.push(path.to_owned());
            }
        }
    }

    fn take(&self) -> Vec<String> {
        std::mem::take(&mut *self.0.lock().unwrap_or_else(|e| e.into_inner()))
    }
}

#[tauri::command]
pub fn take_open_files(files: tauri::State<'_, OpenFiles>) -> Vec<String> {
    files.take()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queues_python_files_and_file_urls_without_treating_flags_or_web_urls_as_files() {
        let pending = OpenFiles::default();
        let script = std::path::absolute("student's work/বাংলা lesson.PY").unwrap();
        let gui = std::path::absolute("window.pyw").unwrap();
        let url = tauri::Url::from_file_path(&gui).unwrap();
        pending.add([
            script.clone(),
            PathBuf::from(url.as_str()),
            "--flag.py".into(),
            "https://example.com/private.py".into(),
            "file:///%invalid".into(),
            "notes.txt".into(),
        ]);
        assert_eq!(
            pending.take(),
            vec![script.to_str().unwrap(), gui.to_str().unwrap()]
        );
        assert!(pending.take().is_empty());
        pending.add([gui.clone()]);
        assert_eq!(pending.take(), vec![gui.to_str().unwrap()]);
    }
}
