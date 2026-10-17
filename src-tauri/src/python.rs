//! Finding a usable Python interpreter.
//!
//! Order: the path the learner chose in settings, `PYDE_PYTHON`, then the usual
//! commands for the platform. The result is cached so pressing Run does not pay
//! for a probe every time. Bundling a standalone CPython is tracked in docs/TASKS.md.

use std::path::Path;
use std::process::Command;
use std::sync::{Arc, Mutex};

use serde::Serialize;

use crate::process::hide_console;

const MIN_VERSION: (u32, u32) = (3, 10);
const PROBE: &str = "import sys; print(sys.executable); print('%d.%d.%d' % sys.version_info[:3])";

pub const NOT_FOUND: &str = "Python 3.10 or newer was not found. Install it from https://www.python.org/downloads/ \
(on Windows tick \"Add python.exe to PATH\"), then restart PyDE.";

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PythonInfo {
    /// Absolute path of the interpreter (`sys.executable`).
    pub executable: String,
    pub version: String,
}

type CacheEntry = (Option<String>, PythonInfo);

/// Remembers the last interpreter found for a given preferred path. Cheap to clone.
#[derive(Default, Clone)]
pub struct PythonCache {
    cached: Arc<Mutex<Option<CacheEntry>>>,
}

impl PythonCache {
    pub fn resolve(&self, preferred: Option<&str>) -> Result<PythonInfo, String> {
        let preferred = preferred
            .map(str::trim)
            .filter(|p| !p.is_empty())
            .map(String::from);
        let mut cached = self.cached.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((key, info)) = cached.as_ref()
            && *key == preferred
            && Path::new(&info.executable).is_file()
        {
            return Ok(info.clone());
        }
        let info = find_python(preferred.as_deref())?;
        *cached = Some((preferred, info.clone()));
        Ok(info)
    }
}

fn candidates(preferred: Option<&str>) -> Vec<Vec<String>> {
    let mut list = Vec::new();
    if let Some(path) = preferred {
        list.push(vec![path.to_string()]);
    }
    if let Ok(path) = std::env::var("PYDE_PYTHON")
        && !path.trim().is_empty()
    {
        list.push(vec![path]);
    }
    let defaults: &[&[&str]] = if cfg!(windows) {
        &[&["py", "-3"], &["python"], &["python3"]]
    } else {
        &[&["python3"], &["python"]]
    };
    list.extend(
        defaults
            .iter()
            .map(|c| c.iter().map(|s| s.to_string()).collect()),
    );
    list
}

pub fn find_python(preferred: Option<&str>) -> Result<PythonInfo, String> {
    let mut problems = Vec::new();
    for command in candidates(preferred) {
        match probe(&command) {
            Ok(info) => return Ok(info),
            Err(problem) => problems.push(format!("{}: {problem}", command.join(" "))),
        }
    }
    log::info!("python discovery failed: {}", problems.join("; "));
    Err(NOT_FOUND.to_string())
}

fn probe(command: &[String]) -> Result<PythonInfo, String> {
    let (program, args) = command.split_first().ok_or("empty command")?;
    let mut cmd = Command::new(program);
    cmd.args(args).args(["-c", PROBE]);
    hide_console(&mut cmd);
    let output = cmd.output().map_err(|e| e.to_string())?;
    if !output.status.success() {
        return Err(format!("exited with {}", output.status));
    }
    parse_probe(&String::from_utf8_lossy(&output.stdout))
}

/// Parse the two lines printed by [`PROBE`] and check the minimum version.
pub fn parse_probe(stdout: &str) -> Result<PythonInfo, String> {
    let mut lines = stdout.lines().map(str::trim).filter(|l| !l.is_empty());
    let executable = lines.next().ok_or("no output")?.to_string();
    let version = lines.next().ok_or("no version")?.to_string();
    let mut parts = version.split('.').map(|p| p.parse::<u32>());
    let (Some(Ok(major)), Some(Ok(minor))) = (parts.next(), parts.next()) else {
        return Err(format!("unexpected version {version:?}"));
    };
    if (major, minor) < MIN_VERSION {
        return Err(format!("Python {version} is too old"));
    }
    Ok(PythonInfo {
        executable,
        version,
    })
}

#[tauri::command]
pub async fn detect_python(
    cache: tauri::State<'_, PythonCache>,
    preferred: Option<String>,
) -> Result<PythonInfo, String> {
    let cache = cache.inner().clone();
    // The probe spawns a process; keep it off the async runtime's worker threads.
    tauri::async_runtime::spawn_blocking(move || cache.resolve(preferred.as_deref()))
        .await
        .map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_probe_output() {
        let info = parse_probe("/usr/bin/python3\n3.12.4\n").unwrap();
        assert_eq!(info.executable, "/usr/bin/python3");
        assert_eq!(info.version, "3.12.4");
    }

    #[test]
    fn handles_windows_line_endings() {
        let info = parse_probe("C:\\Python313\\python.exe\r\n3.13.1\r\n").unwrap();
        assert_eq!(info.executable, "C:\\Python313\\python.exe");
    }

    #[test]
    fn rejects_old_python() {
        assert!(parse_probe("/usr/bin/python3\n3.8.10\n").is_err());
        assert!(parse_probe("/usr/bin/python\n2.7.18\n").is_err());
    }

    #[test]
    fn rejects_garbage() {
        assert!(parse_probe("").is_err());
        assert!(parse_probe("python\nnot-a-version\n").is_err());
    }

    #[test]
    fn preferred_path_is_tried_first() {
        let list = candidates(Some("/opt/python/bin/python3"));
        assert_eq!(list[0], vec!["/opt/python/bin/python3".to_string()]);
    }
}
