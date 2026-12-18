/// One suggested replacement for a failed command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Correction {
    pub script: String,
    pub priority: i32,
}

impl Correction {
    pub fn new(script: impl Into<String>, priority: i32) -> Self {
        Self {
            script: script.into(),
            priority,
        }
    }
}
