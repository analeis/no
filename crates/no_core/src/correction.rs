/// One suggested replacement for a failed command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Correction {
    /// The corrected command.
    pub script: String,
    /// Lower values are shown first.
    pub priority: i32,
    /// The rule that produced the correction.
    pub rule: &'static str,
}

impl Correction {
    /// Creates a correction for `rule` with the given priority.
    pub fn new(script: impl Into<String>, priority: i32, rule: &'static str) -> Self {
        Self {
            script: script.into(),
            priority,
            rule,
        }
    }
}
