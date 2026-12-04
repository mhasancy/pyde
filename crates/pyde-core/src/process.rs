//! Starting, watching and killing child processes.
//!
//! The learner's program must never outlive PyDE, and Stop must end it even
//! when it started children of its own. That is what the job object on
//! Windows and the process group on Unix are for.

use std::io::{self, Read};
use std::process::{Child, Command, Output, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

/// Hide the console window a child would otherwise flash on Windows.
pub fn hide_console(command: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    #[cfg(not(windows))]
    let _ = command;
}

/// Give the child its own process group, so the whole group can be killed.
pub fn new_process_group(command: &mut Command) {
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    #[cfg(not(unix))]
    let _ = command;
}

/// Ask the OS to kill the child if PyDE dies without a chance to clean up.
///
/// Linux only; on Windows [`attach_to_parent_job`] does this job. Best effort:
/// where the OS has no hook, nothing happens.
pub fn die_with_parent(command: &mut Command) {
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::process::CommandExt;
        let parent = std::process::id();
        // SAFETY: `prctl`, `getppid` and `_exit` are async-signal-safe and touch
        // no memory, which is all a `pre_exec` closure is allowed to call.
        unsafe {
            command.pre_exec(move || {
                libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL);
                if libc::getppid() as u32 != parent {
                    // PyDE died between the fork and here, so the signal would
                    // never come.
                    libc::_exit(1);
                }
                Ok(())
            });
        }
    }
    #[cfg(not(target_os = "linux"))]
    let _ = command;
}

/// Start a child, keeping Linux's parent-death signal meaningful.
///
/// `PR_SET_PDEATHSIG` is a *per-thread* property: the signal is delivered when
/// the thread that called `fork` exits, not when the process exits. Runs are
/// started from short-lived threads, so on Linux every spawn goes through one
/// long-lived thread instead.
pub fn spawn_child(command: Command) -> io::Result<Child> {
    #[cfg(target_os = "linux")]
    {
        use std::sync::OnceLock;
        type Request = (Command, mpsc::SyncSender<io::Result<Child>>);
        static SPAWNER: OnceLock<mpsc::Sender<Request>> = OnceLock::new();
        let spawner = SPAWNER.get_or_init(|| {
            let (sender, requests) = mpsc::channel::<Request>();
            // This thread stays alive for the whole app, so the parent-death
            // signal keeps its meaning.
            thread::spawn(move || {
                for (mut command, answer) in requests {
                    let _ = answer.send(command.spawn());
                }
            });
            sender
        });
        let (answer, result) = mpsc::sync_channel(1);
        spawner
            .send((command, answer))
            .map_err(|error| io::Error::other(error.to_string()))?;
        result
            .recv()
            .map_err(|error| io::Error::other(error.to_string()))?
    }
    #[cfg(not(target_os = "linux"))]
    {
        let mut command = command;
        command.spawn()
    }
}

/// Windows: every child joins one job object with `KILL_ON_JOB_CLOSE`.
///
/// When PyDE dies, the OS closes the job handle and kills whatever is still
/// running. The handle is held for the life of the app. Nested jobs (inside
/// CI, for example) may refuse the assignment, which is fine.
pub fn attach_to_parent_job(pid: u32) {
    #[cfg(windows)]
    {
        use std::ffi::c_void;
        use std::ptr;
        use std::sync::OnceLock;
        use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
        use windows_sys::Win32::System::JobObjects::{
            AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
            JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation,
            SetInformationJobObject,
        };
        use windows_sys::Win32::System::Threading::{
            OpenProcess, PROCESS_SET_QUOTA, PROCESS_TERMINATE,
        };

        struct Job(HANDLE);
        // SAFETY: a job HANDLE is a plain kernel handle, safe to share.
        unsafe impl Send for Job {}
        unsafe impl Sync for Job {}

        static JOB: OnceLock<Option<Job>> = OnceLock::new();
        let job = JOB.get_or_init(|| unsafe {
            let handle = CreateJobObjectW(ptr::null(), ptr::null());
            if handle.is_null() {
                return None;
            }
            let mut info = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
            info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            let size = u32::try_from(std::mem::size_of_val(&info)).unwrap_or(0);
            if SetInformationJobObject(
                handle,
                JobObjectExtendedLimitInformation,
                ptr::from_ref(&info).cast::<c_void>(),
                size,
            ) == 0
            {
                CloseHandle(handle);
                return None;
            }
            Some(Job(handle))
        });
        let Some(job) = job else { return };
        // SAFETY: standard kernel calls on the process id we just spawned.
        unsafe {
            let process = OpenProcess(PROCESS_SET_QUOTA | PROCESS_TERMINATE, 0, pid);
            if process.is_null() {
                return;
            }
            AssignProcessToJobObject(job.0, process);
            CloseHandle(process);
        }
    }
    #[cfg(not(windows))]
    let _ = pid;
}

/// Is this process still running?
pub fn process_alive(pid: u32) -> bool {
    #[cfg(unix)]
    {
        let Ok(pid) = libc::pid_t::try_from(pid) else {
            return false;
        };
        // SAFETY: signal 0 never reaches the target; it only reports whether
        // the process exists.
        unsafe {
            libc::kill(pid, 0) == 0
                || std::io::Error::last_os_error().raw_os_error() == Some(libc::EPERM)
        }
    }
    #[cfg(windows)]
    {
        use windows_sys::Win32::Foundation::{
            CloseHandle, ERROR_ACCESS_DENIED, GetLastError, STILL_ACTIVE,
        };
        use windows_sys::Win32::System::Threading::{
            GetExitCodeProcess, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
        };
        // SAFETY: standard kernel calls; a dead pid fails, a live one opens or
        // denies access.
        unsafe {
            let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if process.is_null() {
                return GetLastError() == ERROR_ACCESS_DENIED;
            }
            // A terminated process can still be openable (Task Manager, a crash
            // reporter).
            let mut code = 0u32;
            let alive = GetExitCodeProcess(process, &mut code) != 0 && code == STILL_ACTIVE as u32;
            CloseHandle(process);
            alive
        }
    }
}

/// Kill a process and its children.
///
/// `Ok` when nothing is left alive, `Err` when the kill did not take so the
/// learner can be told. `process_alive` is the truth, not the killer's exit
/// codes.
pub fn kill_tree(pid: u32) -> Result<(), String> {
    #[cfg(unix)]
    {
        let Ok(pid) = libc::pid_t::try_from(pid) else {
            return Ok(()); // a pid this large cannot be running
        };
        // SAFETY: `kill` has no memory-safety preconditions. A negative pid
        // targets the process group created by `new_process_group`.
        unsafe {
            libc::kill(-pid, libc::SIGKILL);
        }
    }
    #[cfg(windows)]
    {
        let mut command = Command::new("taskkill");
        command.args(["/PID", &pid.to_string(), "/T", "/F"]);
        hide_console(&mut command);
        let _ = command.output(); // taskkill's text is noise; the check below is the truth
    }
    if process_alive(pid) {
        thread::sleep(Duration::from_millis(100));
        if process_alive(pid) {
            return Err(
                "The stop did not fully work - the program is still running. Try again; it ends \
                 for sure when PyDE closes."
                    .to_string(),
            );
        }
    }
    Ok(())
}

/// One output pipe read on its own thread.
///
/// `Command::output()` reads stdout and stderr one after the other, so a child
/// that fills one pipe while the parent reads the other deadlocks. Each pipe
/// needs its own reader.
fn drain_pipe(
    pipe: impl Read + Send + 'static,
    is_stdout: bool,
    sender: mpsc::Sender<(bool, Vec<u8>)>,
) {
    thread::spawn(move || {
        let mut pipe = pipe;
        let mut bytes = Vec::new();
        let _ = pipe.read_to_end(&mut bytes);
        let _ = sender.send((is_stdout, bytes));
    });
}

/// `Command::output()`, but the wait has a deadline.
///
/// Some interpreters on a broken PATH, or a hung pip, never exit. Without a
/// deadline PyDE would freeze forever instead of showing an error. The timeout
/// error starts with "gave up", which the callers branch on.
pub fn bounded_output(command: &mut Command, limit: Duration) -> Result<Output, String> {
    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = command.spawn().map_err(|error| error.to_string())?;
    let (sender, answers) = mpsc::channel::<(bool, Vec<u8>)>();
    drain_pipe(
        child.stdout.take().expect("stdout piped"),
        true,
        sender.clone(),
    );
    drain_pipe(child.stderr.take().expect("stderr piped"), false, sender);

    let started = Instant::now();
    loop {
        match child.try_wait().map_err(|error| error.to_string())? {
            Some(status) => {
                // The child is gone, so the pipes run dry; collect what they carry.
                let mut stdout = Vec::new();
                let mut stderr = Vec::new();
                for _ in 0..2 {
                    if let Ok((is_stdout, bytes)) = answers.recv_timeout(Duration::from_secs(1)) {
                        if is_stdout {
                            stdout = bytes;
                        } else {
                            stderr = bytes;
                        }
                    }
                }
                return Ok(Output {
                    status,
                    stdout,
                    stderr,
                });
            }
            None if started.elapsed() < limit => thread::sleep(Duration::from_millis(20)),
            None => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!(
                    "gave up after {} s without an answer",
                    limit.as_secs()
                ));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dead_pid_is_not_alive() {
        // A pid that cannot be running: it is far above the usual range.
        assert!(!process_alive(0x7FFF_FFFE));
    }

    #[test]
    fn bounded_output_reads_both_pipes() {
        let mut command = Command::new(if cfg!(windows) { "cmd" } else { "sh" });
        if cfg!(windows) {
            command.args(["/C", "echo out & echo err 1>&2"]);
        } else {
            command.args(["-c", "echo out; echo err 1>&2"]);
        }
        hide_console(&mut command);
        let output = bounded_output(&mut command, Duration::from_secs(10)).expect("runs");
        assert!(output.status.success());
        assert!(String::from_utf8_lossy(&output.stdout).contains("out"));
        assert!(String::from_utf8_lossy(&output.stderr).contains("err"));
    }

    #[test]
    fn bounded_output_gives_up() {
        let mut command = Command::new(if cfg!(windows) { "cmd" } else { "sh" });
        if cfg!(windows) {
            command.args(["/C", "ping -n 30 127.0.0.1 > nul"]);
        } else {
            command.args(["-c", "sleep 30"]);
        }
        hide_console(&mut command);
        let error = bounded_output(&mut command, Duration::from_secs(1)).expect_err("times out");
        assert!(error.starts_with("gave up"), "{error}");
    }
}
