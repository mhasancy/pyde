//! Bringing the open files back after a restart.
//!
//! The text that was on screen is stored, not just the path, so a file that
//! changed on disk while the app was closed is not silently overwritten.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// One open file.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StoredDocument {
    /// Where the file lives, when it has been saved.
    pub path: Option<String>,
    pub name: String,
    /// The text as it was on screen.
    pub text: String,
    /// The text as it was last saved.
    pub saved_text: String,
}

/// The open files and which one was showing.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Session {
    pub docs: Vec<StoredDocument>,
    pub active_index: usize,
}

/// The program a new user sees.
pub const STARTER_CODE: &str = r#"# Welcome to PyDE.
# Press F5 (or the Run button) to run this program.

name = input("What is your name? ")
print(f"Hello, {name}. 👋")

age = input("How old are you? ")
print("Next year you will be", int(age) + 1)
"#;

/// Where the session is kept.
pub fn session_path() -> Option<PathBuf> {
    Some(crate::settings::data_dir()?.join("session.json"))
}

/// Where the list of recently opened files is kept.
pub fn recents_path() -> Option<PathBuf> {
    Some(crate::settings::data_dir()?.join("recents.json"))
}

/// The files that were opened recently, newest first.
pub fn load_recents() -> Vec<PathBuf> {
    let Some(path) = recents_path() else {
        return Vec::new();
    };
    std::fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str::<Vec<String>>(&text).ok())
        .map(|paths| paths.into_iter().map(PathBuf::from).collect())
        .unwrap_or_default()
}

/// Write the list of recently opened files.
pub fn save_recents(paths: &[PathBuf]) -> Result<(), String> {
    let Some(path) = recents_path() else {
        return Err("The settings folder could not be found.".into());
    };
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let text: Vec<String> = paths
        .iter()
        .map(|path| path.display().to_string())
        .collect();
    std::fs::write(
        &path,
        serde_json::to_string(&text).map_err(|error| error.to_string())?,
    )
    .map_err(|error| error.to_string())
}

/// Read the session, if there is one.
pub fn load() -> Option<Session> {
    let path = session_path()?;
    let text = std::fs::read_to_string(path).ok()?;
    let session: Session = serde_json::from_str(&text).ok()?;
    if session.docs.is_empty() {
        return None;
    }
    Some(session)
}

/// Write the session.
pub fn save(session: &Session) -> Result<(), String> {
    let Some(path) = session_path() else {
        return Err("The settings folder could not be found.".into());
    };
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let text = serde_json::to_string(session).map_err(|error| error.to_string())?;
    std::fs::write(&path, text).map_err(|error| error.to_string())
}

/// The session a first run starts with.
pub fn starter_session() -> Session {
    Session {
        docs: vec![StoredDocument {
            path: None,
            name: "untitled.py".into(),
            text: STARTER_CODE.into(),
            // The welcome program, untouched, is not work the learner could lose.
            saved_text: STARTER_CODE.into(),
        }],
        active_index: 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_session_survives_a_round_trip() {
        let session = Session {
            docs: vec![StoredDocument {
                path: Some("C:/tmp/a.py".into()),
                name: "a.py".into(),
                text: "print(1)".into(),
                saved_text: "print(1)".into(),
            }],
            active_index: 0,
        };
        let text = serde_json::to_string(&session).expect("writes");
        let read: Session = serde_json::from_str(&text).expect("reads");
        assert_eq!(read.docs[0].name, "a.py");
        assert_eq!(read.active_index, 0);
    }

    #[test]
    fn the_starter_program_asks_a_question() {
        assert!(STARTER_CODE.contains("input("));
    }

    #[test]
    fn the_starter_program_is_calm() {
        // The first thing a learner reads follows the house style.
        assert!(!STARTER_CODE.contains('!'));
    }
}
