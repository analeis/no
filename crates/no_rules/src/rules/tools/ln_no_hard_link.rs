//! Suggests creating a symbolic link when hard links are not allowed.

use no_core::{Command, Context, RuleDef};

use crate::support::{restore_sudo, strip_sudo};

/// The rule definition.
pub const RULE: RuleDef = RuleDef::new("ln_no_hard_link", 1000, true, true, matches, corrections);

fn is_ln(command: &Command) -> bool {
    command.parts.first().is_some_and(|part| part == "ln")
}

fn matches(command: &Command, context: &Context) -> bool {
    let (command, _) = strip_sudo(command, context);
    is_ln(&command)
        && command
            .output
            .as_deref()
            .is_some_and(|output| output.ends_with("hard link not allowed for directory"))
}

fn corrections(command: &Command, context: &Context) -> Vec<String> {
    let (command, had_sudo) = strip_sudo(command, context);
    let corrected = command
        .script
        .strip_prefix("ln ")
        .map_or_else(|| command.script.clone(), |rest| format!("ln -s {rest}"));
    restore_sudo(vec![corrected], had_sudo)
}

#[cfg(test)]
mod tests {
    use super::{corrections, matches};
    use crate::test_support::{command, with_context};

    #[test]
    fn matches_a_hard_link_error() {
        with_context(|context| {
            assert!(matches(
                &command(
                    "ln barDir barLink",
                    "ln: ‘barDir’: hard link not allowed for directory"
                ),
                context
            ));
            assert!(matches(
                &command(
                    "sudo ln a b",
                    "ln: ‘a’: hard link not allowed for directory"
                ),
                context
            ));
        });
    }

    #[test]
    fn does_not_match_other_output() {
        with_context(|context| {
            assert!(!matches(&command("ln a b", "... hard link"), context));
            assert!(!matches(
                &command("a b", "hard link not allowed for directory"),
                context
            ));
        });
    }

    #[test]
    fn creates_a_symbolic_link() {
        with_context(|context| {
            assert_eq!(
                corrections(&command("ln barDir barLink", ""), context),
                vec!["ln -s barDir barLink".to_string()]
            );
            assert_eq!(
                corrections(&command("sudo ln -nbi a b", ""), context),
                vec!["sudo ln -s -nbi a b".to_string()]
            );
        });
    }
}
