//! Finding a usable Python interpreter.
//!
//! Order: the path the learner chose in settings, `PYDE_PYTHON`, the Python that
//! ships inside PyDE (release builds made with `tauri.bundle-python.conf.json`),
//! then the usual commands for the platform. The result is cached so pressing Run
//! does not pay for a probe every time.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use serde::Serialize;

use crate::process::{bounded_output, hide_console};

const MIN_VERSION: (u32, u32) = (3, 10);
const PROBE: &str = "import sys; print(sys.executable); print('%d.%d.%d' % sys.version_info[:3])";

/// A broken PATH entry or a stuck wrapper must not freeze the first Run forever.
const PROBE_DEADLINE: Duration = Duration::from_secs(10);
/// Big pip installs can take a while, but an answer should still come.
const PIP_DEADLINE: Duration = Duration::from_secs(60);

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

static BUNDLED_DIR: OnceLock<PathBuf> = OnceLock::new();

/// Where the app's resources live; a bundled Python sits in its `python/` folder.
pub fn set_bundled_dir(resources: PathBuf) {
    let _ = BUNDLED_DIR.set(resources.join("python"));
}

/// The interpreter shipped with PyDE, if this build has one.
fn bundled_python() -> Option<String> {
    let dir = BUNDLED_DIR.get()?;
    let exe = if cfg!(windows) {
        dir.join("python.exe")
    } else {
        dir.join("bin").join("python3")
    };
    exe.is_file().then(|| exe.display().to_string())
}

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
    if let Some(path) = bundled_python() {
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
    let output = bounded_output(&mut cmd, PROBE_DEADLINE)?;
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
    runs: tauri::State<'_, crate::runner::Runs>,
    preferred: Option<String>,
) -> Result<PythonInfo, String> {
    let cache = cache.inner().clone();
    let runs = runs.inner().clone();
    // The probe spawns a process; keep it off the async runtime's worker threads.
    let info = tauri::async_runtime::spawn_blocking(move || cache.resolve(preferred.as_deref()))
        .await
        .map_err(|e| e.to_string())??;
    // Have a runner waiting before the first Run.
    runs.prewarm(info.clone());
    Ok(info)
}

/// One installed pip package, as the Tools menu's "Manage packages…" shows it.
#[derive(serde::Serialize)]
pub struct PackageInfo {
    pub name: String,
    pub version: String,
}

#[derive(serde::Deserialize)]
struct RawPackage {
    name: String,
    version: String,
}

/// `pip list --format json`, without a console window flashing on Windows.
#[tauri::command]
pub async fn pip_list(
    cache: tauri::State<'_, PythonCache>,
    python: Option<String>,
) -> Result<Vec<PackageInfo>, String> {
    let cache = cache.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        // The detected interpreter, like Run; a bare `python` is often missing.
        let python = cache.resolve(python.as_deref())?;
        let mut command = std::process::Command::new(python.executable);
        command
            .args([
                "-m",
                "pip",
                "list",
                "--format",
                "json",
                "--disable-pip-version-check",
            ])
            .env("PYTHONIOENCODING", "utf-8")
            .env("PYTHONUTF8", "1");
        crate::process::hide_console(&mut command);
        let output = bounded_output(&mut command, PIP_DEADLINE).map_err(|error| {
            if error.starts_with("gave up") {
                "pip did not answer within 60 s. Try Reload again in a moment, or pick a \
                 different interpreter under Run > Configure interpreter."
                    .to_string()
            } else {
                "This interpreter could not be started. Check Run > Configure interpreter."
                    .to_string()
            }
        })?;
        if !output.status.success() {
            return Err(format!(
                "pip did not answer.{}",
                error_tail(&String::from_utf8_lossy(&output.stderr))
            ));
        }
        let raw: Vec<RawPackage> = serde_json::from_slice(&output.stdout)
            .map_err(|_| "pip's answer was not understandable.".to_string())?;
        Ok(raw
            .into_iter()
            .map(|p| PackageInfo {
                name: p.name,
                version: p.version,
            })
            .collect())
    })
    .await
    .map_err(|e| e.to_string())?
}

/// The last bit of pip's complaint, since the start is usually boilerplate.
fn error_tail(text: &str) -> String {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return "\nThe Python did not say why.".to_string();
    }
    let start = trimmed
        .char_indices()
        .find(|(index, _)| trimmed.len() - index <= 160)
        .map_or(0, |(index, _)| index);
    format!("\n{}", &trimmed[start..])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pip_errors_keep_the_last_160_bytes_on_a_character_boundary() {
        assert_eq!(
            error_tail("ERROR: No module named pip"),
            "\nERROR: No module named pip"
        );
        assert_eq!(
            error_tail(&"x".repeat(200)),
            format!("\n{}", "x".repeat(160))
        );
        assert_eq!(
            error_tail(&"界".repeat(100)),
            format!("\n{}", "界".repeat(53))
        );
        assert_eq!(error_tail("  "), "\nThe Python did not say why.");
    }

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
