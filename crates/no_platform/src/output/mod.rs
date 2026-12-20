mod policy;
mod provided;
mod request;
mod rerun;
mod source;

pub use provided::Provided;
pub use request::{CommandPolicy, OutputRequest, Timeouts};
pub use rerun::Rerun;
pub use source::{OutputChain, OutputSource};

#[cfg(test)]
pub(crate) mod test_support {
    use std::time::Duration;

    use super::{CommandPolicy, OutputRequest, Timeouts};

    pub fn request() -> OutputRequest<'static> {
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
}
