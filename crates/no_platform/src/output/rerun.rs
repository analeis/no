use std::time::Duration;

use crate::capture_with_env;

use super::policy::{is_blocking, is_slow};
use super::request::OutputRequest;
use super::source::OutputSource;

/// Runs the command again and reads its output.
pub struct Rerun;

impl OutputSource for Rerun {
    fn output(&self, request: &OutputRequest) -> Option<String> {
        if is_blocking(request.parts, request.policy.blocking_commands) {
            return None;
        }

        let (program, flag) = invocation(request.shell);
        let timeout = if is_slow(request.parts, request.policy.slow_commands) {
            request.timeouts.slow_command
        } else {
            request.timeouts.command
        };
        capture_with_fallback(
            (program, flag),
            default_invocation(),
            request.script,
            timeout,
            request.env,
        )
    }
}

fn capture_with_fallback(
    primary: (&str, &str),
    fallback: (&str, &str),
    script: &str,
    timeout: Duration,
    env: &[(String, String)],
) -> Option<String> {
    match capture_with_env(primary.0, &[primary.1, script], timeout, env) {
        Ok(output) => output,
        Err(_) => capture_with_env(fallback.0, &[fallback.1, script], timeout, env)
            .ok()
            .flatten(),
    }
}

fn invocation(shell: &str) -> (&str, &'static str) {
    match shell {
        "bash" => ("bash", "-c"),
        "zsh" => ("zsh", "-c"),
        _ => default_invocation(),
    }
}

fn default_invocation() -> (&'static str, &'static str) {
    #[cfg(windows)]
    {
        ("cmd", "/C")
    }
    #[cfg(not(windows))]
    {
        ("sh", "-c")
    }
}

#[cfg(test)]
mod tests {
    #[cfg(unix)]
    use std::time::Duration;

    #[cfg(unix)]
    use super::capture_with_fallback;
    use super::{Rerun, invocation};
    use crate::output::test_support::request;
    use crate::output::{OutputRequest, OutputSource};

    #[test]
    fn uses_the_user_shell_when_known() {
        assert_eq!(invocation("bash"), ("bash", "-c"));
        assert_eq!(invocation("zsh"), ("zsh", "-c"));
    }

    #[test]
    fn rerun_captures_the_output() {
        let parts = vec![String::from("echo")];
        let request = OutputRequest {
            script: "echo hi",
            parts: &parts,
            shell: "unknown",
            ..request()
        };
        assert!(
            Rerun
                .output(&request)
                .is_some_and(|output| output.contains("hi"))
        );
    }

    #[cfg(unix)]
    #[test]
    fn rerun_passes_the_environment() {
        let env = vec![(String::from("NO_TEST_VALUE"), String::from("seen"))];
        let parts = vec![String::from("printf")];
        let request = OutputRequest {
            script: "printf %s \"$NO_TEST_VALUE\"",
            parts: &parts,
            shell: "unknown",
            env: &env,
            ..request()
        };
        assert_eq!(Rerun.output(&request).as_deref(), Some("seen"));
    }

    #[cfg(unix)]
    #[test]
    fn falls_back_when_the_shell_is_missing() {
        let output = capture_with_fallback(
            ("definitely_missing_shell", "-c"),
            ("sh", "-c"),
            "echo hi",
            Duration::from_secs(2),
            &[],
        );
        assert!(output.is_some_and(|output| output.contains("hi")));
    }

    #[test]
    fn rerun_skips_blocking_commands() {
        let marker = std::env::temp_dir().join(format!("no_blocking_{}", std::process::id()));
        let script = format!("touch {}", marker.display());
        let parts = vec![String::from("vim")];
        let request = OutputRequest {
            script: &script,
            parts: &parts,
            ..request()
        };
        assert_eq!(Rerun.output(&request), None);
        assert!(!marker.exists());
    }
}
