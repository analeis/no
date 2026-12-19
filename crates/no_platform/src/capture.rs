use std::io::Read;
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

/// Runs `program` with `args` and returns the combined output, or `None` when
/// the command exceeded `timeout` and was killed.
///
/// # Errors
///
/// Returns an error when the program cannot be spawned or the child cannot be
/// waited on.
pub fn capture(program: &str, args: &[&str], timeout: Duration) -> std::io::Result<Option<String>> {
    capture_with_env(program, args, timeout, &[])
}

/// Runs `program` with `args` and `env` and returns the combined output, or
/// `None` when the command exceeded `timeout` and was killed.
///
/// # Errors
///
/// Returns an error when the program cannot be spawned or the child cannot be
/// waited on.
pub fn capture_with_env(
    program: &str,
    args: &[&str],
    timeout: Duration,
    env: &[(String, String)],
) -> std::io::Result<Option<String>> {
    let mut command = Command::new(program);
    command
        .args(args)
        .envs(
            env.iter()
                .map(|(key, value)| (key.as_str(), value.as_str())),
        )
        .stdin(Stdio::null());

    #[cfg(unix)]
    let read_end = {
        let (read_end, write_end) = nix::unistd::pipe()?;
        let write_clone = write_end.try_clone()?;
        command.stdout(Stdio::from(write_end));
        command.stderr(Stdio::from(write_clone));
        read_end
    };

    #[cfg(not(unix))]
    command.stdout(Stdio::piped()).stderr(Stdio::piped());

    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }

    #[cfg(windows)]
    let job = job::Job::create();

    let mut child = command.spawn()?;
    drop(command);

    #[cfg(windows)]
    if let Some(job) = &job {
        job.assign(&child);
    }

    #[cfg(unix)]
    let read = {
        let read_end = std::fs::File::from(read_end);
        thread::spawn(move || read_all(read_end))
    };

    #[cfg(not(unix))]
    let (read_stdout, read_stderr) = {
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| std::io::Error::other("stdout is not piped"))?;
        let stderr = child
            .stderr
            .take()
            .ok_or_else(|| std::io::Error::other("stderr is not piped"))?;
        (
            thread::spawn(move || read_all(stdout)),
            thread::spawn(move || read_all(stderr)),
        )
    };

    let deadline = Instant::now() + timeout;
    let finished = loop {
        if child.try_wait()?.is_some() {
            break true;
        }
        if Instant::now() >= deadline {
            break false;
        }
        thread::sleep(Duration::from_millis(10));
    };

    if !finished {
        #[cfg(windows)]
        if let Some(job) = &job {
            job.terminate();
        }
        terminate(&mut child);
    }
    let _ = child.wait();

    #[cfg(unix)]
    let output = join(read);
    #[cfg(not(unix))]
    let output = format!("{}{}", join(read_stdout), join(read_stderr));

    Ok(finished.then_some(output))
}

fn read_all(mut pipe: impl Read) -> String {
    let mut bytes = Vec::new();
    let _ = pipe.read_to_end(&mut bytes);
    String::from_utf8_lossy(&bytes).into_owned()
}

fn join(handle: thread::JoinHandle<String>) -> String {
    handle.join().unwrap_or_default()
}

#[cfg(unix)]
fn terminate(child: &mut Child) {
    use nix::sys::signal::{Signal, killpg};
    use nix::unistd::Pid;

    if let Ok(pid) = i32::try_from(child.id()) {
        let _ = killpg(Pid::from_raw(pid), Signal::SIGKILL);
    }
    let _ = child.kill();
}

#[cfg(not(unix))]
fn terminate(child: &mut Child) {
    let _ = child.kill();
}

#[cfg(windows)]
#[allow(unsafe_code)]
mod job {
    use std::process::Child;

    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
        JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation,
        SetInformationJobObject, TerminateJobObject,
    };
    use windows_sys::Win32::System::Threading::{
        OpenProcess, PROCESS_SET_QUOTA, PROCESS_TERMINATE,
    };

    /// A Job Object that kills every process in it when the handle closes.
    pub struct Job(HANDLE);

    impl Job {
        pub fn create() -> Option<Self> {
            // SAFETY: the returned handle is owned by this value and closed on
            // drop. The information struct is a plain FFI value.
            unsafe {
                let handle = CreateJobObjectW(std::ptr::null(), std::ptr::null());
                if handle.is_null() {
                    return None;
                }

                let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
                info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
                let size =
                    u32::try_from(std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>())
                        .ok()?;
                let result = SetInformationJobObject(
                    handle,
                    JobObjectExtendedLimitInformation,
                    (&raw const info).cast(),
                    size,
                );
                if result == 0 {
                    CloseHandle(handle);
                    return None;
                }

                Some(Self(handle))
            }
        }

        pub fn assign(&self, child: &Child) -> bool {
            // SAFETY: the job handle is valid and the process handle is closed
            // before returning.
            unsafe {
                let process = OpenProcess(PROCESS_SET_QUOTA | PROCESS_TERMINATE, 0, child.id());
                if process.is_null() {
                    return false;
                }
                let result = AssignProcessToJobObject(self.0, process);
                CloseHandle(process);
                result != 0
            }
        }

        pub fn terminate(&self) {
            // SAFETY: the job handle is valid.
            unsafe {
                TerminateJobObject(self.0, 1);
            }
        }
    }

    impl Drop for Job {
        fn drop(&mut self) {
            // SAFETY: the handle is closed exactly once.
            unsafe {
                CloseHandle(self.0);
            }
        }
    }
}

#[cfg(all(test, windows))]
mod windows_tests {
    use super::capture;
    use std::time::{Duration, Instant};

    #[test]
    fn kills_the_process_tree_on_timeout() {
        let started = Instant::now();
        let output = capture(
            "cmd",
            &["/C", "ping -n 30 127.0.0.1"],
            Duration::from_millis(300),
        )
        .unwrap();
        assert!(output.is_none());
        assert!(started.elapsed() < Duration::from_secs(10));
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::capture;
    use std::time::{Duration, Instant};

    #[test]
    fn captures_the_combined_output() {
        let output = capture(
            "sh",
            &["-c", "echo out; echo err 1>&2"],
            Duration::from_secs(5),
        )
        .unwrap()
        .unwrap();
        assert!(output.contains("out"));
        assert!(output.contains("err"));
    }

    #[test]
    fn keeps_the_stream_order() {
        let output = capture(
            "sh",
            &["-c", "echo out; echo err 1>&2; echo out2"],
            Duration::from_secs(5),
        )
        .unwrap()
        .unwrap();
        let lines: Vec<&str> = output.lines().collect();
        assert_eq!(lines, vec!["out", "err", "out2"]);
    }

    #[test]
    fn kills_the_process_group_on_timeout() {
        let started = Instant::now();
        let output = capture("sh", &["-c", "sleep 30"], Duration::from_millis(200)).unwrap();
        assert!(output.is_none());
        assert!(started.elapsed() < Duration::from_secs(5));
    }
}
