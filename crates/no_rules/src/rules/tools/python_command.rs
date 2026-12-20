//! Runs a script with `python` when it cannot execute.

use no_core::{Command, Context, RuleDef};

use crate::support::{restore_sudo, strip_sudo};

/// The rule definition.
pub const RULE: RuleDef = RuleDef::new("python_command", 1000, true, true, matches, corrections);

fn matches(command: &Command, context: &Context) -> bool {
    let (command, _) = strip_sudo(command, context);
    command.first_part().is_some_and(|part| {
        std::path::Path::new(part)
            .extension()
            .is_some_and(|extension| extension == "py")
    }) && command.output.as_deref().is_some_and(|output| {
        output.contains("Permission denied") || output.contains("command not found")
    })
}

fn corrections(command: &Command, context: &Context) -> Vec<String> {
    let (command, had_sudo) = strip_sudo(command, context);
    restore_sudo(vec![format!("python {}", command.script)], had_sudo)
}

#[cfg(test)]
mod tests {
    use super::{corrections, matches};
    use crate::test_support::{command, with_context};

    #[test]
    fn matches_a_script_that_cannot_run() {
        with_context(|context| {
            assert!(matches(&command("foo.py", "Permission denied"), context));
            assert!(matches(&command("foo.py", "command not found"), context));
        });
    }

    #[test]
    fn does_not_match_other_files() {
        with_context(|context| {
            assert!(!matches(&command("foo.py", ""), context));
            assert!(!matches(&command("foo.txt", "Permission denied"), context));
        });
    }

    #[test]
    fn runs_it_with_python() {
        with_context(|context| {
            assert_eq!(
                corrections(&command("foo.py", "Permission denied"), context),
                vec!["python foo.py"]
            );
            assert_eq!(
                corrections(&command("sudo foo.py", "Permission denied"), context),
                vec!["sudo python foo.py"]
            );
        });
    }
}
