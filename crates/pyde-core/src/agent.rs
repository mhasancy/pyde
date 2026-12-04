//! The Python agent on disk.
//!
//! The agent is embedded in the app binary and written out once per run of the
//! app, so the install stays a single file next to a Python installation.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// The agent's source, compiled into the binary.
pub const AGENT_SOURCE: &str = include_str!("../python/pyde_agent.py");

/// The one temporary folder this instance of the app owns.
///
/// Every run gets its own folder inside it, so two programs never share a
/// report file.
static INSTANCE_DIR: Mutex<Option<tempfile::TempDir>> = Mutex::new(None);

/// The base folder for this instance.
pub fn base_dir() -> io::Result<PathBuf> {
    let mut slot = INSTANCE_DIR
        .lock()
        .unwrap_or_else(|error| error.into_inner());
    if let Some(dir) = slot.as_ref().filter(|dir| dir.path().is_dir()) {
        return Ok(dir.path().to_path_buf());
    }
    let prefix = format!("pyde-{}", env!("CARGO_PKG_VERSION"));
    let suffix = format!("-{}", std::process::id());
    let mut builder = tempfile::Builder::new();
    builder.prefix(&prefix).suffix(&suffix);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        builder.permissions(fs::Permissions::from_mode(0o700));
    }
    let dir = builder.tempdir()?;
    let path = dir.path().to_path_buf();
    *slot = Some(dir);
    Ok(path)
}

/// The path of the agent script, writing it out the first time.
pub fn script() -> io::Result<PathBuf> {
    static CACHED: Mutex<Option<PathBuf>> = Mutex::new(None);
    let mut cached = CACHED.lock().unwrap_or_else(|error| error.into_inner());
    if let Some(path) = cached.as_ref()
        && path.is_file()
    {
        return Ok(path.clone());
    }
    let dir = base_dir()?;
    let path = dir.join("pyde_agent.py");
    fs::write(&path, AGENT_SOURCE)?;
    *cached = Some(path.clone());
    Ok(path)
}

/// Delete the instance folder and everything in it.
pub fn cleanup() {
    INSTANCE_DIR
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .take();
}

/// How old a leftover folder must be before it is swept.
const STALE_AGE: std::time::Duration = std::time::Duration::from_secs(7 * 24 * 60 * 60);

/// Remove the folders a crashed session left behind.
///
/// A folder whose process is gone is removed. A folder older than a week is
/// removed too, even when the process id was reused by something else.
pub fn sweep_temp_dirs() {
    let Ok(entries) = fs::read_dir(std::env::temp_dir()) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some((prefix, pid)) = name.to_str().and_then(|name| name.rsplit_once('-')) else {
            continue;
        };
        if !prefix.starts_with("pyde-") {
            continue;
        }
        let Ok(pid) = pid.parse::<u32>() else {
            continue;
        };
        if pid == std::process::id() {
            continue; // our own folder
        }
        let young = entry
            .metadata()
            .ok()
            .and_then(|metadata| metadata.modified().ok())
            .and_then(|modified| modified.elapsed().ok())
            .is_none_or(|age| age < STALE_AGE);
        if crate::process::process_alive(pid) && young {
            continue;
        }
        let _ = fs::remove_dir_all(entry.path());
    }
}

/// The folder a run writes its files into.
pub fn run_dir(id: u32) -> io::Result<PathBuf> {
    let dir = base_dir()?.join(format!("run-{id}"));
    fs::create_dir(&dir)?;
    Ok(dir)
}

/// Remove a run folder and everything in it.
pub fn remove_run_dir(dir: &Path) {
    let _ = fs::remove_dir_all(dir);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_agent_is_embedded() {
        assert!(AGENT_SOURCE.contains("pyde_agent"));
        assert!(AGENT_SOURCE.contains("--wait"));
    }

    #[test]
    fn the_agent_script_is_written_once() {
        let first = script().expect("writes");
        let second = script().expect("writes");
        assert_eq!(first, second);
        assert!(first.is_file());
    }

    #[test]
    fn run_folders_are_separate() {
        let one = run_dir(9_001).expect("creates");
        let two = run_dir(9_002).expect("creates");
        assert_ne!(one, two);
        remove_run_dir(&one);
        remove_run_dir(&two);
    }
}
