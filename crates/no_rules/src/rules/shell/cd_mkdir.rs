//! Creates the directory a failed `cd` wanted.

use no_core::{Command, Context, RuleDef};

use crate::support::{is_app, restore_sudo, strip_sudo};

/// The rule definition.
pub const RULE: RuleDef = RuleDef::new("cd_mkdir", 1000, true, true, matches, corrections);

fn matches(command: &Command, context: &Context) -> bool {
    let (command, _) = strip_sudo(command, context);
    is_app(&command, &["cd"])
        && command.script.starts_with("cd ")
        && command.output.as_deref().is_some_and(|output| {
            let output = output.to_lowercase();
            output.contains("no such file or directory")
                || output.contains("cd: can't cd to")
                || output.contains("does not exist")
        })
}

pub(crate) fn corrections(command: &Command, context: &Context) -> Vec<String> {
    let (command, had_sudo) = strip_sudo(command, context);
    let Some(destination) = command.script.strip_prefix("cd ") else {
        return Vec::new();
    };
    let corrections = vec![context.shell.and(
        &format!("mkdir -p {destination}"),
        &format!("cd {destination}"),
    )];
    restore_sudo(corrections, had_sudo)
}

#[cfg(test)]
mod tests {
    use super::{corrections, matches};
    use crate::test_support::{command, with_context};

    #[test]
    fn matches_a_missing_directory() {
        with_context(|context| {
            assert!(matches(
                &command("cd foo", "cd: no such file or directory: foo"),
                context
            ));
            assert!(matches(&command("cd foo", "cd: can't cd to foo"), context));
            assert!(matches(&command("cd foo", "foo does not exist"), context));
        });
    }

    #[test]
    fn does_not_match_other_commands() {
        with_context(|context| {
            assert!(!matches(&command("cd foo", "other error"), context));
            assert!(!matches(
                &command("ls foo", "no such file or directory"),
                context
            ));
        });
    }

    #[test]
    fn creates_the_directory_first() {
        with_context(|context| {
            assert_eq!(
                corrections(&command("cd foo", "no such file or directory"), context),
                vec!["mkdir -p foo && cd foo"]
            );
        });
    }

    #[test]
    fn keeps_sudo() {
        with_context(|context| {
            assert_eq!(
                corrections(
                    &command("sudo cd foo", "no such file or directory"),
                    context
                ),
                vec!["sudo mkdir -p foo && cd foo"]
            );
        });
    }
}
