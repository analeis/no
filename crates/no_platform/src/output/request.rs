use std::time::Duration;

/// How long a command may run before it is killed.
#[derive(Debug, Clone, Copy)]
pub struct Timeouts {
    /// Timeout for ordinary commands.
    pub command: Duration,
    /// Timeout for commands marked as slow.
    pub slow_command: Duration,
}

/// Which commands get special treatment.
#[derive(Debug, Clone, Copy)]
pub struct CommandPolicy<'a> {
    /// Commands that get the slow timeout.
    pub slow_commands: &'a [String],
    /// Commands that are never rerun.
    pub blocking_commands: &'a [String],
}

/// Everything an output source may read.
pub struct OutputRequest<'a> {
    /// The command that failed.
    pub script: &'a str,
    /// The command split into parts.
    pub parts: &'a [String],
    /// Name of the shell that ran the command.
    pub shell: &'a str,
    /// How long the rerun may take.
    pub timeouts: Timeouts,
    /// Special treatment for slow and blocking commands.
    pub policy: CommandPolicy<'a>,
    /// The prompt prefix, when the shell provided one.
    pub prefix: Option<&'a str>,
    /// Extra environment variables for the rerun.
    pub env: &'a [(String, String)],
}
