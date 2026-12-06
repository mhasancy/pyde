//! Finding a Python interpreter and remembering the answer.
//!
//! The probe runs once per interpreter choice and is then cached, so the first
//! Run after startup does not pay for it again.

use std::path::Path;
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::process::{bounded_output, hide_console};

/// The oldest Python the agent supports.
pub const MIN_VERSION: (u32, u32) = (3, 10);

const PROBE: &str = "import sys; print(sys.executable); print('%d.%d.%d' % sys.version_info[:3])";

/// A broken PATH entry or a stuck wrapper must not freeze the first Run.
const PROBE_DEADLINE: Duration = Duration::from_secs(10);

/// Big pip installs can take a while, but an answer should still come.
pub const PIP_DEADLINE: Duration = Duration::from_secs(60);

pub const NOT_FOUND: &str = "Python 3.10 or newer was not found. Install it from \
https://www.python.org/downloads/ (on Windows tick \"Add python.exe to PATH\"), then \
restart PyDE.";

/// What the app knows about the interpreter it will use.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PythonInfo {
    /// The absolute path of the interpreter.
    pub executable: String,
    /// The version, e.g. `3.12.4`.
    pub version: String,
}

type CacheEntry = (Option<String>, PythonInfo);

/// Remembers the last interpreter found for a given preferred path.
#[derive(Default, Clone)]
pub struct PythonCache {
    cached: Arc<Mutex<Option<CacheEntry>>>,
}

impl PythonCache {
    /// The interpreter to use, probing only when the answer is not known yet.
    pub fn resolve(&self, preferred: Option<&str>) -> Result<PythonInfo, String> {
        let preferred = preferred
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(String::from);
        let mut cached = self
            .cached
            .lock()
            .unwrap_or_else(|error| error.into_inner());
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

    /// Forget the remembered interpreter.
    pub fn clear(&self) {
        *self
            .cached
            .lock()
            .unwrap_or_else(|error| error.into_inner()) = None;
    }
}

/// The interpreters to try, in order.
pub fn candidates(preferred: Option<&str>) -> Vec<Vec<String>> {
    let mut list = Vec::new();
    if let Some(path) = preferred {
        list.push(vec![path.to_string()]);
    }
    if let Ok(path) = std::env::var("PYDE_PYTHON")
        && !path.trim().is_empty()
    {
        list.push(vec![path]);
    }
    // The Python that came with PyDE goes before the system's: it always has
    // Tk, so `turtle` works, and its packages stay in PyDE's own folder.
    if let Some(path) = crate::bundled::interpreter() {
        list.push(vec![path.display().to_string()]);
    }
    let defaults: &[&[&str]] = if cfg!(windows) {
        &[&["py", "-3"], &["python"], &["python3"]]
    } else {
        &[&["python3"], &["python"]]
    };
    list.extend(
        defaults
            .iter()
            .map(|command| command.iter().map(|s| s.to_string()).collect()),
    );
    list
}

/// Ask one candidate for its path and version.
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

/// Read the two lines the probe prints and check the minimum version.
pub fn parse_probe(stdout: &str) -> Result<PythonInfo, String> {
    let mut lines = stdout
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty());
    let executable = lines.next().ok_or("no output")?.to_string();
    let version = lines.next().ok_or("no version")?.to_string();
    let mut parts = version.split('.').map(|part| part.parse::<u32>());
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

/// Try every candidate until one answers.
pub fn find_python(preferred: Option<&str>) -> Result<PythonInfo, String> {
    let mut problems = Vec::new();
    for command in candidates(preferred) {
        match probe(&command) {
            Ok(info) => return Ok(info),
            Err(problem) => problems.push(format!("{}: {problem}", command.join(" "))),
        }
    }
    eprintln!("python discovery failed: {}", problems.join("; "));
    Err(NOT_FOUND.to_string())
}

/// How Configure Interpreter names a Python that works. The bundled one sits
/// in a long data-folder path that means nothing to a learner.
pub fn describe(info: &PythonInfo) -> String {
    if crate::bundled::is_bundled(&info.executable) {
        format!(
            "Works: Python {}, the one that came with PyDE.",
            info.version
        )
    } else {
        format!("Works: Python {} at {}.", info.version, info.executable)
    }
}

/// The installed packages of one interpreter.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct PackageInfo {
    pub name: String,
    pub version: String,
}

/// The packages the interpreter knows about.
pub fn pip_list(python: &PythonInfo) -> Result<Vec<PackageInfo>, String> {
    let mut command = Command::new(&python.executable);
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
    hide_console(&mut command);
    let output = bounded_output(&mut command, PIP_DEADLINE).map_err(|error| {
        if error.starts_with("gave up") {
            "pip did not answer within 60 s. Try Reload again in a moment, or pick a different \
             interpreter under Run > Configure interpreter."
                .to_string()
        } else {
            "This interpreter could not be started. Check Run > Configure interpreter.".to_string()
        }
    })?;
    if !output.status.success() {
        return Err(error_tail(&String::from_utf8_lossy(&output.stderr)));
    }
    serde_json::from_slice(&output.stdout).map_err(|error| error.to_string())
}

/// The last 160 bytes of a complaint, on a character boundary.
pub fn error_tail(text: &str) -> String {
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
    fn reads_the_probe_output() {
        let info = parse_probe("/usr/bin/python3\n3.12.4\n").expect("parses");
        assert_eq!(info.executable, "/usr/bin/python3");
        assert_eq!(info.version, "3.12.4");
    }

    #[test]
    fn reads_the_probe_output_with_windows_line_endings() {
        let info = parse_probe("C:\\Python312\\python.exe\r\n3.12.4\r\n").expect("parses");
        assert_eq!(info.executable, "C:\\Python312\\python.exe");
        assert_eq!(info.version, "3.12.4");
    }

    #[test]
    fn refuses_an_old_python() {
        let error = parse_probe("/usr/bin/python3\n3.9.1\n").expect_err("too old");
        assert!(error.contains("too old"), "{error}");
    }

    #[test]
    fn the_preferred_path_comes_first() {
        let list = candidates(Some("/opt/python/bin/python3"));
        assert_eq!(list[0], vec!["/opt/python/bin/python3".to_string()]);
    }

    #[test]
    fn another_python_is_named_by_its_path() {
        let info = PythonInfo {
            executable: "/usr/bin/python3".into(),
            version: "3.12.4".into(),
        };
        assert_eq!(describe(&info), "Works: Python 3.12.4 at /usr/bin/python3.");
    }

    #[test]
    fn the_error_tail_keeps_the_end_of_the_text() {
        let text = "x".repeat(400);
        let tail = error_tail(&text);
        assert!(tail.ends_with(&text[240..]), "{tail}");
        assert!(tail.len() <= 170, "{}", tail.len());
    }
}
