/// A command that failed, with its captured output and parsed parts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Command {
    pub script: String,
    pub output: Option<String>,
    pub parts: Vec<String>,
}

impl Command {
    pub fn new(script: impl Into<String>, output: Option<String>, parts: Vec<String>) -> Self {
        Self {
            script: script.into(),
            output,
            parts,
        }
    }

    #[must_use]
    pub const fn has_output(&self) -> bool {
        self.output.is_some()
    }

    pub fn first_part(&self) -> Option<&str> {
        self.parts.first().map(String::as_str)
    }

    #[must_use]
    pub fn with_script(&self, script: impl Into<String>, parts: Vec<String>) -> Self {
        Self {
            script: script.into(),
            output: self.output.clone(),
            parts,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Command;

    #[test]
    fn exposes_the_script_and_parts() {
        let command = Command::new("git psuh", None, vec!["git".into(), "psuh".into()]);
        assert_eq!(command.first_part(), Some("git"));
        assert!(!command.has_output());
    }

    #[test]
    fn keeps_the_output_when_the_script_changes() {
        let command = Command::new("cd..", Some("not found".into()), vec!["cd..".into()]);
        let updated = command.with_script("cd ..", vec!["cd".into(), "..".into()]);
        assert_eq!(updated.script, "cd ..");
        assert_eq!(updated.output.as_deref(), Some("not found"));
    }
}
