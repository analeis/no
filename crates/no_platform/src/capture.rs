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

    let mut child = command.spawn()?;
    drop(command);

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
