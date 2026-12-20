use std::time::Duration;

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
