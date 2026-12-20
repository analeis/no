//! Replaces a non breaking space with a normal one.

use no_core::{Command, Context, RuleDef};

use crate::support::{restore_sudo, strip_sudo};

const NO_BREAK_SPACE: char = '\u{a0}';

/// The rule definition.
pub const RULE: RuleDef = RuleDef::new("fix_alt_space", 1000, true, true, matches, corrections);

fn matches(command: &Command, context: &Context) -> bool {
    let (command, _) = strip_sudo(command, context);
    command.script.contains(NO_BREAK_SPACE)
        && command
            .output
            .as_deref()
            .is_some_and(|output| output.to_lowercase().contains("command not found"))
}

fn corrections(command: &Command, context: &Context) -> Vec<String> {
    let (command, had_sudo) = strip_sudo(command, context);
    restore_sudo(vec![command.script.replace(NO_BREAK_SPACE, " ")], had_sudo)
}

#[cfg(test)]
mod tests {
    use super::{corrections, matches};
    use crate::test_support::{command, with_context};

    #[test]
    fn matches_a_non_breaking_space() {
        with_context(|context| {
            assert!(matches(
                &command("git\u{a0}status", "git: command not found"),
                context
            ));
            assert!(!matches(
                &command("git status", "git: command not found"),
                context
            ));
        });
    }

    #[test]
    fn replaces_it_with_a_space() {
        with_context(|context| {
            assert_eq!(
                corrections(&command("git\u{a0}status", "command not found"), context),
                vec!["git status"]
            );
        });
    }
}
