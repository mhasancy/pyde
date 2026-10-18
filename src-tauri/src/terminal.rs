//! Open things in real console windows (Run > Run in terminal, Tools > Manage
//! packages, Tools > Open system shell). The window is opened detached: PyDE
//! does not wait for what the learner does there, and the window stays open
//! after the command finishes so the learner can read the result.

use std::path::{Path, PathBuf};
use tauri::Manager;

/// A bare word like `py` or `python` comes from PATH; only a full path must exist.
fn check_interpreter(python: &str) -> Result<(), String> {
    let is_bare = !python.contains('\\') && !python.contains('/');
    if !is_bare && !Path::new(python).is_file() {
        return Err(
            "The Python interpreter was not found. Pick one under Run > Configure interpreter."
                .to_string(),
        );
    }
    Ok(())
}

/// Spawn one detached console window running `words` with the working folder
/// set to `cwd`. Empty `words` just opens the shell in `cwd`. The child
/// outlives this call on purpose, so the learner can read and close the result.
fn launch_console(cwd: &Path, words: &[String]) -> Result<(), String> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let mut command = std::process::Command::new("cmd");
        command
            .env("PYTHONIOENCODING", "utf-8")
            .env("PYTHONUTF8", "1")
            .args(["/K"])
            .args(words)
            .current_dir(cwd);
        // CREATE_NEW_CONSOLE: the command gets its own window, independent of PyDE.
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
        let run_line = format!("tell application \"Terminal\"\n  do script \"{inside}\"\nend tell");
        std::process::Command::new("osascript")
            .args(["-e", &run_line])
            .spawn()
            .map(|_| ())
            .map_err(|_| "Terminal could not be opened.".to_string())
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        // Different desktops ship different terminals; use the first that starts.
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
        for (program, _flags) in candidates {
            let mut command = std::process::Command::new(program);
            if !words.is_empty() {
                command.arg(&line);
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

/// Put a path or word in single quotes so the shell keeps it as one word.
#[cfg(target_family = "unix")]
fn shell_quote(word: &str) -> String {
    let text = word.replace('\\', "\\\\").replace('\'', "\\'");
    format!("'{text}'")
}

#[tauri::command]
pub async fn run_in_terminal(
    app: tauri::AppHandle,
    python: Option<String>,
    script: String,
) -> Result<(), String> {
    let home = app.path().home_dir().ok();
    tauri::async_runtime::spawn_blocking(move || {
        let python = python.unwrap_or_else(|| "python".to_string());
        let script_path = PathBuf::from(&script);
        if !script_path.is_file() {
            return Err(format!(
                "{} does not exist. Save the file first.",
                script_path.display()
            ));
        }
        check_interpreter(&python)?;
        // Run where the file lives, like a normal Run does.
        let cwd = script_path
            .parent()
            .map(Path::to_path_buf)
            .filter(|dir| dir.is_dir())
            .unwrap_or_else(|| home.unwrap_or_else(|| PathBuf::from(".")));
        launch_console(&cwd, &[python, script])
    })
    .await
    .map_err(|error| error.to_string())?
}

/// Tools > Open system shell: the operating system's shell, ready for
/// `python -m pip` and friends, outside PyDE.
#[tauri::command]
pub async fn open_system_terminal(app: tauri::AppHandle) -> Result<(), String> {
    let home = app.path().home_dir().ok();
    tauri::async_runtime::spawn_blocking(move || {
        launch_console(&home.unwrap_or_else(|| PathBuf::from(".")), &[])
    })
    .await
    .map_err(|error| error.to_string())?
}

/// Tools > Manage packages: install or uninstall in its own console window,
/// where pip's progress and result stay visible to the learner.
#[tauri::command]
pub async fn pip_change(
    app: tauri::AppHandle,
    python: Option<String>,
    action: String,
    package: String,
) -> Result<(), String> {
    let home = app.path().home_dir().ok();
    tauri::async_runtime::spawn_blocking(move || {
        let package = package.trim().to_string();
        let pip_y = action == "uninstall";
        check_package_name(&package)?;
        check_pip_action(&action)?;
        let python = python.unwrap_or_else(|| "python".to_string());
        check_interpreter(&python)?;
        let mut words = vec![python, "-m".into(), "pip".into(), action];
        if pip_y {
            // pip asks yes/no in the console; -y keeps the learner reading pip, not prompts.
            words.push("-y".into());
        }
        words.push(package);
        launch_console(&home.unwrap_or_else(|| PathBuf::from(".")), &words)
    })
    .await
    .map_err(|error| error.to_string())?
}

/// Only pip's two verbs that make sense in a menu button.
fn check_pip_action(action: &str) -> Result<(), String> {
    match action {
        "install" | "uninstall" => Ok(()),
        _ => Err("Only install or uninstall is possible.".to_string()),
    }
}

/// pip reads the rest of its command line as arguments, so a word starting
/// with `-` would become a flag. The rest matches what pip accepts as names.
fn check_package_name(package: &str) -> Result<(), String> {
    let ok = !package.is_empty()
        && !package.starts_with('-')
        && package
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '_' || c == '-');
    if ok {
        return Ok(());
    }
    Err(format!(
        "\"{package}\" is not a package name pip can use. Use letters, numbers, dots, dashes or underscores."
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn package_names_match_pip() {
        assert!(check_package_name("pygame").is_ok());
        assert!(check_package_name("beautifulsoup4").is_ok());
        assert!(check_package_name("python-dateutil").is_ok());
        assert!(check_package_name("").is_err());
        assert!(check_package_name("-r requirements.txt").is_err());
        assert!(check_package_name("pkg;rm -rf").is_err());
        assert!(check_package_name("src test/app").is_err());
    }

    #[test]
    fn pip_verbs_are_checked() {
        assert!(check_pip_action("install").is_ok());
        assert!(check_pip_action("uninstall").is_ok());
        assert!(check_pip_action("upgrade-package --index-url http://x").is_err());
        assert!(check_pip_action("download").is_err());
    }
}
