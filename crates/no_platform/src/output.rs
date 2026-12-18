use std::time::Duration;

use crate::capture;

/// Everything an output source may read.
pub struct OutputRequest<'a> {
    pub script: &'a str,
    pub parts: &'a [String],
    pub shell: &'a str,
    pub timeout: Duration,
    pub slow_timeout: Duration,
    pub slow_commands: &'a [String],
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
        let (program, flag) = default_invocation();
        capture(program, &[flag, request.script], request.timeout)
            .ok()
            .flatten()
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
    use std::time::Duration;

    use super::{OutputChain, OutputRequest, OutputSource, provided};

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
            timeout: Duration::from_secs(1),
        }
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
