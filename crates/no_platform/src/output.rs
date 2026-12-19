use std::time::Duration;

use crate::capture_with_env;

/// How long a command may run before it is killed.
#[derive(Debug, Clone, Copy)]
pub struct Timeouts {
    pub command: Duration,
    pub slow_command: Duration,
}

/// Which commands get special treatment.
#[derive(Debug, Clone, Copy)]
pub struct CommandPolicy<'a> {
    pub slow_commands: &'a [String],
    pub blocking_commands: &'a [String],
}

/// Everything an output source may read.
pub struct OutputRequest<'a> {
    pub script: &'a str,
    pub parts: &'a [String],
    pub shell: &'a str,
    pub timeouts: Timeouts,
    pub policy: CommandPolicy<'a>,
    pub prefix: Option<&'a str>,
    pub env: &'a [(String, String)],
}

/// A way of obtaining the output of a command that failed.
pub trait OutputSource {
    #[must_use]
    fn output(&self, request: &OutputRequest) -> Option<String>;
}

/// Tries each source in order and returns the first output.
pub struct OutputChain {
    sources: Vec<Box<dyn OutputSource>>,
}

impl OutputChain {
    #[must_use]
    pub fn new(sources: Vec<Box<dyn OutputSource>>) -> Self {
        Self { sources }
    }

    #[must_use]
    pub fn output(&self, request: &OutputRequest) -> Option<String> {
        self.sources
            .iter()
            .find_map(|source| source.output(request))
    }
}

/// Uses an error message that the shell already captured.
pub struct Provided;

impl OutputSource for Provided {
    fn output(&self, _: &OutputRequest) -> Option<String> {
        provided(std::env::var("NO_ERROR_MSG").ok())
    }
}

fn provided(value: Option<String>) -> Option<String> {
    value.filter(|value| !value.trim().is_empty())
}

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

fn is_slow(parts: &[String], slow_commands: &[String]) -> bool {
    parts
        .first()
        .is_some_and(|part| slow_commands.iter().any(|command| command == part))
}

const ALWAYS_BLOCKING: &[&str] = &[
    "vim", "nvim", "nano", "emacs", "less", "more", "top", "htop", "btop", "watch", "fzf", "tmux",
    "screen", "zellij", "ssh", "telnet", "su", "passwd", "visudo", "man",
];

const INTERACTIVE_WITHOUT_ARGS: &[&str] = &[
    "python", "python3", "node", "ruby", "irb", "lua", "sqlite3", "psql", "mysql", "bash", "zsh",
    "fish", "sh",
];

fn is_blocking(parts: &[String], blocking_commands: &[String]) -> bool {
    let Some(executable) = parts.first().map(String::as_str) else {
        return false;
    };
    if blocking_commands
        .iter()
        .any(|command| command == executable)
    {
        return true;
    }
    ALWAYS_BLOCKING.contains(&executable)
        || (parts.len() == 1 && INTERACTIVE_WITHOUT_ARGS.contains(&executable))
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
    use std::time::Duration;

    use super::{
        CommandPolicy, OutputChain, OutputRequest, OutputSource, Rerun, Timeouts,
        capture_with_fallback, invocation, is_blocking, is_slow, provided,
    };

    struct Fixed(Option<&'static str>);

    impl OutputSource for Fixed {
        fn output(&self, _: &OutputRequest) -> Option<String> {
            self.0.map(String::from)
        }
    }

    fn request() -> OutputRequest<'static> {
        OutputRequest {
            script: "git psuh",
            parts: &[],
            shell: "bash",
            timeouts: Timeouts {
                command: Duration::from_secs(1),
                slow_command: Duration::from_secs(2),
            },
            policy: CommandPolicy {
                slow_commands: &[],
                blocking_commands: &[],
            },
            prefix: None,
            env: &[],
        }
    }

    #[test]
    fn uses_the_user_shell_when_known() {
        assert_eq!(invocation("bash"), ("bash", "-c"));
        assert_eq!(invocation("zsh"), ("zsh", "-c"));
    }

    #[test]
    fn detects_slow_commands() {
        let slow = vec![String::from("gradle")];
        let parts = vec![String::from("gradle"), String::from("build")];
        assert!(is_slow(&parts, &slow));
        assert!(!is_slow(&[String::from("ls")], &slow));
        assert!(!is_slow(&[], &slow));
    }

    #[test]
    fn detects_blocking_commands() {
        assert!(is_blocking(&[String::from("vim")], &[]));
        assert!(is_blocking(&[String::from("python")], &[]));
        assert!(!is_blocking(
            &[String::from("python"), String::from("script.py")],
            &[]
        ));
        assert!(is_blocking(
            &[String::from("my-editor")],
            &[String::from("my-editor")]
        ));
        assert!(!is_blocking(&[], &[]));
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

    #[test]
    fn provided_ignores_blank_values() {
        assert_eq!(provided(Some(String::from("  "))), None);
        assert_eq!(provided(None), None);
        assert_eq!(
            provided(Some(String::from("permission denied"))),
            Some(String::from("permission denied"))
        );
    }

    #[test]
    fn chain_returns_the_first_output() {
        let chain = OutputChain::new(vec![
            Box::new(Fixed(None)),
            Box::new(Fixed(Some("first"))),
            Box::new(Fixed(Some("second"))),
        ]);
        assert_eq!(chain.output(&request()), Some(String::from("first")));
    }

    #[test]
    fn chain_can_be_empty() {
        let chain = OutputChain::new(vec![Box::new(Fixed(None))]);
        assert_eq!(chain.output(&request()), None);
    }
}
