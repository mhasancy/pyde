//! The Python that comes with PyDE, and the folder the learner's packages go
//! into.
//!
//! The installers carry a full CPython, with Tk and pip, in a `python` folder
//! next to the app. That folder can be read-only (inside a Mac app) and every
//! update replaces it, so packages never go there. They go into a virtual
//! environment in PyDE's data folder instead. It borrows the bundled
//! standard library, Tk and pip, so making it starts one short process.
//!
//! A virtual environment is used rather than an environment variable such as
//! `PYTHONUSERBASE` because a variable does not reach the terminal window that
//! Manage Packages opens on a Mac: the interpreter's own path is enough.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;
use std::time::Duration;

use crate::process::{bounded_output, hide_console};

/// Making the environment writes a handful of small files. A slow disk or a
/// virus scanner can still take a while.
const MAKE_DEADLINE: Duration = Duration::from_secs(60);

static RESOURCES: OnceLock<PathBuf> = OnceLock::new();
static PREPARED: OnceLock<Option<PathBuf>> = OnceLock::new();

/// Remember where the app's resources are. Only the first call counts.
pub fn set_resources(dir: PathBuf) {
    let _ = RESOURCES.set(dir);
}

/// Find the resources of the running program, if it was installed with a
/// Python of its own.
pub fn locate() {
    let found = std::env::current_exe()
        .ok()
        .and_then(|exe| find_resources(&resource_dirs(&exe)));
    if let Some(dir) = found {
        set_resources(dir);
    }
}

/// Where an installed app may keep its resources, nearest first: next to the
/// program on Windows, `Contents/Resources` in a Mac app, and `/usr/lib/pyde`
/// for the Debian package, whose program is `/usr/bin/pyde`.
pub fn resource_dirs(exe: &Path) -> Vec<PathBuf> {
    let Some(dir) = exe.parent() else {
        return Vec::new();
    };
    let mut dirs = vec![dir.to_path_buf()];
    if let Some(up) = dir.parent() {
        dirs.push(up.join("Resources"));
        dirs.push(up.join("lib").join("pyde"));
    }
    dirs
}

/// The first of `dirs` with a Python in its `python` folder.
pub fn find_resources(dirs: &[PathBuf]) -> Option<PathBuf> {
    dirs.iter()
        .find(|dir| base_executable(&dir.join("python")).is_file())
        .cloned()
}

/// Whether this build has a Python of its own. Cheap: nothing is started.
pub fn is_available() -> bool {
    RESOURCES
        .get()
        .is_some_and(|dir| base_executable(&dir.join("python")).is_file())
}

/// Where the learner's packages go.
pub fn packages_dir() -> Option<PathBuf> {
    Some(crate::settings::data_dir()?.join("packages"))
}

/// The interpreter to run the learner's code with: the bundled Python, seen
/// through the learner's own environment. `None` when this build has no
/// bundled Python.
///
/// The environment is checked once per session. If it cannot be made, the
/// bundled Python itself still runs programs; only installing packages is
/// affected.
pub fn interpreter() -> Option<PathBuf> {
    PREPARED
        .get_or_init(|| {
            let python = RESOURCES.get()?.join("python");
            let base = base_executable(&python);
            if !base.is_file() {
                return None;
            }
            let Some(env) = packages_dir() else {
                return Some(base);
            };
            match prepare(&python, &env) {
                Ok(exe) => Some(exe),
                Err(problem) => {
                    eprintln!("the packages folder could not be prepared: {problem}");
                    Some(base)
                }
            }
        })
        .clone()
}

/// Whether `executable` is the interpreter that came with PyDE.
pub fn is_bundled(executable: &str) -> bool {
    PREPARED
        .get()
        .and_then(Option::as_ref)
        .is_some_and(|exe| same_path(exe, Path::new(executable)))
}

/// The interpreter inside a Python folder.
pub fn base_executable(python: &Path) -> PathBuf {
    if cfg!(windows) {
        python.join("python.exe")
    } else {
        python.join("bin").join("python3")
    }
}

/// The interpreter of a virtual environment.
pub fn env_executable(env: &Path) -> PathBuf {
    if cfg!(windows) {
        env.join("Scripts").join("python.exe")
    } else {
        env.join("bin").join("python3")
    }
}

/// The `home` that an environment made from this Python folder records: the
/// folder that holds the interpreter.
fn env_home(python: &Path) -> PathBuf {
    if cfg!(windows) {
        python.to_path_buf()
    } else {
        python.join("bin")
    }
}

/// The feature release of a Python folder, read from its files so that no
/// process has to start: `python314.dll` on Windows, `lib/python3.14`
/// elsewhere.
pub fn layout_version(python: &Path) -> Option<(u32, u32)> {
    let dir = if cfg!(windows) {
        python.to_path_buf()
    } else {
        python.join("lib")
    };
    std::fs::read_dir(dir)
        .ok()?
        .filter_map(Result::ok)
        .find_map(|entry| version_in_name(&entry.file_name().to_string_lossy()))
}

/// `python314.dll` and `python3.14` both name Python 3.14. The stable-ABI
/// `python3.dll` and the free-threaded `python3.14t` name no release.
pub fn version_in_name(name: &str) -> Option<(u32, u32)> {
    if let Some(minor) = name
        .strip_prefix("python3")
        .and_then(|rest| rest.strip_suffix(".dll"))
    {
        return minor.parse().ok().map(|minor| (3, minor));
    }
    let minor = name.strip_prefix("python3.")?;
    minor.parse().ok().map(|minor| (3, minor))
}

/// What an environment's `pyvenv.cfg` says about the Python it was made from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EnvConfig {
    /// The folder of the interpreter it was made from.
    pub home: PathBuf,
    /// The feature release, such as 3.14.
    pub version: Option<(u32, u32)>,
    /// Whether it sees the bundled Python's own packages, where pip is.
    pub shares_packages: bool,
}

/// Read `pyvenv.cfg`. Python 3.11 and newer write `version`; some tools write
/// `version_info`.
pub fn parse_config(text: &str) -> Option<EnvConfig> {
    let mut home = None;
    let mut version = None;
    let mut shares_packages = false;
    for line in text.lines() {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let value = value.trim();
        match key.trim() {
            "home" => home = Some(PathBuf::from(value)),
            "version" | "version_info" => version = feature_release(value),
            "include-system-site-packages" => {
                shares_packages = value.eq_ignore_ascii_case("true");
            }
            _ => {}
        }
    }
    Some(EnvConfig {
        home: home?,
        version,
        shares_packages,
    })
}

fn feature_release(version: &str) -> Option<(u32, u32)> {
    let mut parts = version.split('.');
    Some((parts.next()?.parse().ok()?, parts.next()?.parse().ok()?))
}

/// What the environment needs before it can be used.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// It matches the bundled Python.
    Ready,
    /// There is none yet.
    Create,
    /// PyDE was moved or installed somewhere else, or the environment is
    /// damaged: point it at the bundled Python again and keep its packages.
    Repoint,
    /// The bundled Python is a new feature release. Packages built for the
    /// old one may not load, so the old environment is put aside.
    Replace,
}

/// Decide what to do with an environment.
pub fn next_step(
    config: Option<&EnvConfig>,
    env_python_exists: bool,
    home: &Path,
    version: Option<(u32, u32)>,
) -> Step {
    let Some(config) = config else {
        return Step::Create;
    };
    if let (Some(old), Some(new)) = (config.version, version)
        && old != new
    {
        return Step::Replace;
    }
    // venv writes "include-system-site-packages = false" first and corrects
    // it last, so a false here is a repair that was cut short.
    if !same_path(&config.home, home) || !env_python_exists || !config.shares_packages {
        return Step::Repoint;
    }
    Step::Ready
}

/// Bring the environment `env` in line with the Python folder `python`, and
/// give the interpreter to use.
pub fn prepare(python: &Path, env: &Path) -> Result<PathBuf, String> {
    let base = base_executable(python);
    let config = std::fs::read_to_string(env.join("pyvenv.cfg"))
        .ok()
        .and_then(|text| parse_config(&text));
    let step = next_step(
        config.as_ref(),
        env_executable(env).is_file(),
        &env_home(python),
        layout_version(python),
    );
    match step {
        Step::Ready => {}
        Step::Create => create(&base, env)?,
        Step::Repoint => {
            remove_interpreter_links(env);
            make(&base, env, Some("--upgrade"))?;
        }
        Step::Replace => {
            // The old packages are kept beside the new folder, not deleted.
            let old = config.and_then(|config| config.version);
            let aside =
                old.and_then(|(major, minor)| sibling(env, &format!("-python{major}.{minor}")));
            match aside {
                Some(aside) if !aside.exists() && std::fs::rename(env, &aside).is_ok() => {
                    create(&base, env)?;
                }
                _ => make(&base, env, Some("--clear"))?,
            }
        }
    }
    let exe = env_executable(env);
    if exe.is_file() {
        Ok(exe)
    } else {
        Err(format!("{} was not made.", exe.display()))
    }
}

/// `venv --upgrade` keeps a link that is already there, even one that points
/// at the old place, so the links go first.
#[cfg(unix)]
fn remove_interpreter_links(env: &Path) {
    let Ok(entries) = std::fs::read_dir(env.join("bin")) else {
        return;
    };
    for entry in entries.filter_map(Result::ok) {
        let is_link = entry.file_type().is_ok_and(|kind| kind.is_symlink());
        if is_link && entry.file_name().to_string_lossy().starts_with("python") {
            let _ = std::fs::remove_file(entry.path());
        }
    }
}

/// On Windows the environment's interpreter is a small launcher that reads
/// `pyvenv.cfg`, so rewriting that file is enough.
#[cfg(not(unix))]
fn remove_interpreter_links(_env: &Path) {}

/// A folder next to `env`, its name with `suffix` added.
fn sibling(env: &Path, suffix: &str) -> Option<PathBuf> {
    let name = env.file_name()?.to_string_lossy().into_owned();
    Some(env.with_file_name(format!("{name}{suffix}")))
}

/// Make a new environment where the learner will never see half of one: PyDE
/// may be closed while it is made. Nothing inside an environment depends on
/// its own folder's name, so it can be moved into place when it is done.
fn create(base: &Path, env: &Path) -> Result<(), String> {
    // A folder with no readable pyvenv.cfg: venv fills it in where it is.
    if env.exists() {
        return make(base, env, None);
    }
    let partial = sibling(env, ".partial").ok_or("the packages folder has no name")?;
    // Only PyDE writes here: what is left is an earlier attempt that was cut
    // short.
    if partial.exists() {
        std::fs::remove_dir_all(&partial).map_err(|error| error.to_string())?;
    }
    make(base, &partial, None)?;
    std::fs::rename(&partial, env).map_err(|error| error.to_string())
}

fn make(base: &Path, env: &Path, flag: Option<&str>) -> Result<(), String> {
    let mut command = Command::new(base);
    // -I: the learner's own PYTHONPATH or user site must not change how the
    // environment is made. pip comes from the bundled Python, so the
    // environment needs no copy of its own.
    command.args([
        "-I",
        "-m",
        "venv",
        "--without-pip",
        "--system-site-packages",
    ]);
    if let Some(flag) = flag {
        command.arg(flag);
    }
    command.arg(env);
    hide_console(&mut command);
    let output = bounded_output(&mut command, MAKE_DEADLINE)?;
    if output.status.success() {
        Ok(())
    } else {
        Err(crate::python::error_tail(&String::from_utf8_lossy(
            &output.stderr,
        )))
    }
}

/// Paths as `pyvenv.cfg` and the probe write them: Windows ignores case, and
/// a trailing separator changes nothing.
fn same_path(a: &Path, b: &Path) -> bool {
    let plain = |path: &Path| {
        let text = path.to_string_lossy();
        let text = text.trim_end_matches(['/', '\\']);
        if cfg!(windows) {
            text.to_lowercase()
        } else {
            text.to_string()
        }
    };
    plain(a) == plain(b)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config(home: &str, version: Option<(u32, u32)>) -> EnvConfig {
        EnvConfig {
            home: PathBuf::from(home),
            version,
            shares_packages: true,
        }
    }

    #[test]
    fn reads_the_environment_config() {
        let text = "home = C:\\PyDE\\python\ninclude-system-site-packages = true\n\
                    version = 3.14.10\nexecutable = C:\\PyDE\\python\\python.exe\n";
        assert_eq!(
            parse_config(text),
            Some(config("C:\\PyDE\\python", Some((3, 14))))
        );
        let older = "home=/opt/pyde/python/bin\nversion_info=3.12.4.final.0\n";
        assert_eq!(
            parse_config(older),
            Some(EnvConfig {
                shares_packages: false,
                ..config("/opt/pyde/python/bin", Some((3, 12)))
            })
        );
        assert_eq!(parse_config("version = 3.14.10\n"), None);
    }

    #[test]
    fn reads_the_release_from_file_names() {
        assert_eq!(version_in_name("python314.dll"), Some((3, 14)));
        assert_eq!(version_in_name("python3.14"), Some((3, 14)));
        assert_eq!(version_in_name("python3.dll"), None);
        assert_eq!(version_in_name("python3.14t"), None);
        assert_eq!(version_in_name("pythonw.exe"), None);
        assert_eq!(version_in_name("tcl9.0"), None);
    }

    #[test]
    fn decides_what_the_environment_needs() {
        let home = Path::new("/pyde/python/bin");
        let ready = config("/pyde/python/bin", Some((3, 14)));
        assert_eq!(next_step(None, false, home, Some((3, 14))), Step::Create);
        assert_eq!(
            next_step(Some(&ready), true, home, Some((3, 14))),
            Step::Ready
        );
        // A new feature release puts the old packages aside.
        assert_eq!(
            next_step(Some(&ready), true, home, Some((3, 15))),
            Step::Replace
        );
        // PyDE was moved, such as a Mac app dragged out of its disk image.
        let moved = Path::new("/Applications/PyDE.app/Contents/Resources/python/bin");
        assert_eq!(
            next_step(Some(&ready), true, moved, Some((3, 14))),
            Step::Repoint
        );
        // Its own interpreter is gone.
        assert_eq!(
            next_step(Some(&ready), false, home, Some((3, 14))),
            Step::Repoint
        );
        // PyDE was closed while venv was still writing, so pip is not seen.
        let cut_short = EnvConfig {
            shares_packages: false,
            ..ready.clone()
        };
        assert_eq!(
            next_step(Some(&cut_short), true, home, Some((3, 14))),
            Step::Repoint
        );
        // A release that cannot be read is no reason to throw packages away.
        assert_eq!(next_step(Some(&ready), true, home, None), Step::Ready);
    }

    #[test]
    fn a_trailing_separator_is_the_same_path() {
        assert!(same_path(
            Path::new("/pyde/python/"),
            Path::new("/pyde/python")
        ));
        assert!(!same_path(
            Path::new("/pyde/python"),
            Path::new("/pyde/other")
        ));
    }

    #[cfg(windows)]
    #[test]
    fn windows_paths_ignore_case() {
        assert!(same_path(
            Path::new("C:\\Users\\Ada\\PyDE\\python"),
            Path::new("c:\\users\\ada\\pyde\\PYTHON\\")
        ));
    }

    #[test]
    fn finds_the_resources_of_each_installed_layout() {
        let root = tempfile::tempdir().expect("temp dir");
        let mac = root.path().join("PyDE.app").join("Contents");
        let python = mac.join("Resources").join("python");
        let exe = base_executable(&python);
        std::fs::create_dir_all(exe.parent().expect("parent")).expect("dirs");
        std::fs::write(&exe, b"").expect("interpreter");
        let program = mac.join("MacOS").join("PyDE");
        assert_eq!(
            find_resources(&resource_dirs(&program)),
            Some(mac.join("Resources"))
        );
        // A development build has none, so the system's Python is used.
        let dev = root.path().join("target").join("release").join("pyde-app");
        assert_eq!(find_resources(&resource_dirs(&dev)), None);
    }

    #[test]
    fn the_debian_layout_keeps_python_under_usr_lib() {
        let dirs = resource_dirs(Path::new("/usr/bin/pyde"));
        assert!(dirs.contains(&PathBuf::from("/usr/lib/pyde")), "{dirs:?}");
    }

    #[test]
    fn reads_the_release_of_a_python_folder() {
        let root = tempfile::tempdir().expect("temp dir");
        let python = root.path().join("python");
        if cfg!(windows) {
            std::fs::create_dir_all(&python).expect("dirs");
            std::fs::write(python.join("python3.dll"), b"").expect("dll");
            std::fs::write(python.join("python314.dll"), b"").expect("dll");
        } else {
            std::fs::create_dir_all(python.join("lib").join("python3.14")).expect("dirs");
        }
        assert_eq!(layout_version(&python), Some((3, 14)));
        assert_eq!(layout_version(&root.path().join("missing")), None);
    }
}
