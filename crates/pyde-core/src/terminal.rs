//! Running things outside the app: a terminal window, and pip.

use std::path::Path;
use std::process::Command;

use crate::process::hide_console;

/// The interpreter a run would use.
///
/// A bare `python` is missing on most Linux and macOS systems, and a store stub
/// on many Windows ones, so it is never the last choice.
pub fn interpreter(
    cache: &crate::python::PythonCache,
    preferred: Option<&str>,
) -> Result<String, String> {
    cache.resolve(preferred).map(|info| info.executable)
}

/// Quote a word for a Unix shell.
#[cfg(unix)]
fn shell_quote(word: &str) -> String {
    format!("'{}'", word.replace('\'', "'\\''"))
}

/// Open a terminal window and run the words in it.
pub fn launch_console(cwd: &Path, words: &[String]) -> Result<(), String> {
    #[cfg(windows)]
    {
        let mut command = Command::new("cmd");
        command
            .env("PYTHONIOENCODING", "utf-8")
            .env("PYTHONUTF8", "1")
            .arg("/K")
            .current_dir(cwd);
        if !words.is_empty() {
            // cmd strips the outer quotes of what follows /K, and the ordinary
            // quoting breaks when both the interpreter and the path have
            // spaces. So every word is quoted, and the whole line is quoted
            // once more for cmd to strip.
            let line = words
                .iter()
                .map(|word| format!("\"{word}\""))
                .collect::<Vec<_>>()
                .join(" ");
            command.raw_arg(format!("\"{line}\""));
        }
        // CREATE_NEW_CONSOLE: the command gets its own window.
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0000_0010);
        command
            .spawn()
            .map(|_| ())
            .map_err(|_| "Windows did not open a console window.".to_string())
    }
    #[cfg(target_os = "macos")]
    {
        let dir = shell_quote(&cwd.display().to_string());
        let line = words
            .iter()
            .map(|word| shell_quote(word))
            .collect::<Vec<_>>()
            .join(" ");
        let inside = if line.is_empty() {
            format!("cd {dir}")
        } else {
            format!("cd {dir}; {line}")
        };
        // The shell line sits inside an AppleScript string, which has its own
        // escapes.
        let inside = inside.replace('\\', "\\\\").replace('"', "\\\"");
        let run_line = format!("tell application \"Terminal\"\n  do script \"{inside}\"\nend tell");
        Command::new("osascript")
            .args(["-e", &run_line])
            .spawn()
            .map(|_| ())
            .map_err(|_| "Terminal could not be opened.".to_string())
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let line = words
            .iter()
            .map(|word| shell_quote(word))
            .collect::<Vec<_>>()
            .join(" ");
        let candidates = [
            ("x-terminal-emulator", vec!["-e"]),
            ("gnome-terminal", vec!["--"]),
            ("xfce4-terminal", vec!["-x"]),
            ("konsole", vec!["-e"]),
        ];
        // The terminal closes when its command ends, so wait for Enter to keep
        // the result readable.
        let script = format!("{line}; echo; printf 'Press Enter to close this window. '; read _");
        for (program, flags) in candidates {
            let mut command = Command::new(program);
            if !words.is_empty() {
                command.args(flags).args(["sh", "-c", &script]);
            }
            command.current_dir(cwd);
            match command.spawn() {
                Ok(_) => return Ok(()),
                Err(_) => continue,
            }
        }
        Err("No terminal program was found on this system.".to_string())
    }
}

/// Run a saved file in a terminal window.
pub fn run_in_terminal(
    cache: &crate::python::PythonCache,
    preferred: Option<&str>,
    script: &Path,
    home: Option<&Path>,
) -> Result<(), String> {
    if !script.is_file() {
        return Err(format!(
            "{} does not exist. Save the file first.",
            script.display()
        ));
    }
    let python = interpreter(cache, preferred)?;
    let cwd = script
        .parent()
        .filter(|dir| dir.is_dir())
        .map(Path::to_path_buf)
        .unwrap_or_else(|| {
            home.map(Path::to_path_buf)
                .unwrap_or_else(|| PathBuf::from("."))
        });
    launch_console(&cwd, &[python, script.display().to_string()])
}

/// Open the system's own shell.
pub fn open_system_terminal(home: &Path) -> Result<(), String> {
    launch_console(home, &[])
}

/// Install or remove a package.
pub fn pip_change(
    cache: &crate::python::PythonCache,
    preferred: Option<&str>,
    action: &str,
    package: &str,
    home: &Path,
) -> Result<(), String> {
    let package = package.trim().to_string();
    check_pip_action(action)?;
    check_package_name(&package)?;
    let python = interpreter(cache, preferred)?;
    let mut words = vec![python, "-m".into(), "pip".into(), action.to_string()];
    if action == "uninstall" {
        // pip asks yes or no; -y keeps the learner reading pip, not prompts.
        words.push("-y".into());
    }
    words.push(package);
    launch_console(home, &words)
}

/// Only pip's two verbs that make sense in a menu button.
pub fn check_pip_action(action: &str) -> Result<(), String> {
    match action {
        "install" | "uninstall" => Ok(()),
        _ => Err("Only install or uninstall is possible.".to_string()),
    }
}

/// Check that the word is something pip can use as a package name.
///
/// pip reads the rest of its command line as arguments, so a word starting
/// with `-` would become a flag.
pub fn check_package_name(package: &str) -> Result<(), String> {
    let ok = !package.is_empty()
        && !package.starts_with('-')
        && package
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '_' || c == '-');
    if ok {
        return Ok(());
    }
    Err(format!(
        "\"{package}\" is not a package name pip can use. Use letters, numbers, dots, dashes or \
         underscores."
    ))
}

/// The platform's own file manager, with the app's folder open.
pub fn reveal_path(path: &Path) -> Result<(), String> {
    let program = if cfg!(windows) {
        "explorer"
    } else {
        "xdg-open"
    };
    let mut command = Command::new(program);
    // Explorer wants quotes around the path alone, not around the whole
    // argument as Rust would put them for a path with spaces.
    #[cfg(windows)]
    std::os::windows::process::CommandExt::raw_arg(
        &mut command,
        format!("/select,\"{}\"", path.display()),
    );
    #[cfg(not(windows))]
    command.arg(path);
    hide_console(&mut command);
    command
        .spawn()
        .map(|_| ())
        .map_err(|_| "The file manager could not be opened.".to_string())
}

use std::path::PathBuf;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_two_pip_verbs_are_allowed() {
        assert!(check_pip_action("install").is_ok());
        assert!(check_pip_action("uninstall").is_ok());
        assert!(check_pip_action("download").is_err());
    }

    #[test]
    fn only_sensible_package_names_are_allowed() {
        assert!(check_package_name("requests").is_ok());
        assert!(check_package_name("py-labs").is_ok());
        assert!(check_package_name("a.b_c").is_ok());
        assert!(check_package_name("").is_err());
        assert!(check_package_name("-r").is_err());
        assert!(check_package_name("a b").is_err());
        assert!(check_package_name("a;rm").is_err());
        assert!(check_package_name("café").is_err());
    }
}
