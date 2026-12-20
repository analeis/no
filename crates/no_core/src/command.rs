use crate::shell::Shell;

/// A command that failed, with its captured output and parsed parts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Command {
    /// The command as typed.
    pub script: String,
    /// The captured output, when it was obtained.
    pub output: Option<String>,
    /// The command split into arguments.
    pub parts: Vec<String>,
}

impl Command {
    /// Creates a command from its script, output and parts.
    pub fn new(script: impl Into<String>, output: Option<String>, parts: Vec<String>) -> Self {
        Self {
            script: script.into(),
            output,
            parts,
        }
    }

    #[must_use]
    /// Returns true when output was captured.
    pub const fn has_output(&self) -> bool {
        self.output.is_some()
    }

    /// Returns the first argument, usually the program name.
    pub fn first_part(&self) -> Option<&str> {
        self.parts.first().map(String::as_str)
    }

    /// Returns a copy with a new script, keeping the output and re-splitting
    /// the script with `shell`.
    #[must_use]
    pub fn with_script(&self, script: impl Into<String>, shell: &dyn Shell) -> Self {
        let script = script.into();
        let parts = shell.split(&script);
        Self {
            script,
            output: self.output.clone(),
            parts,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Command;
    use crate::test_support::TestShell;

    #[test]
    fn exposes_the_script_and_parts() {
        let command = Command::new("git psuh", None, vec!["git".into(), "psuh".into()]);
        assert_eq!(command.first_part(), Some("git"));
        assert!(!command.has_output());
    }

    #[test]
    fn keeps_the_output_when_the_script_changes() {
        let command = Command::new("cd..", Some("not found".into()), vec!["cd..".into()]);
        let updated = command.with_script("cd ..", &TestShell);
        assert_eq!(updated.script, "cd ..");
        assert_eq!(updated.output.as_deref(), Some("not found"));
    }
}
