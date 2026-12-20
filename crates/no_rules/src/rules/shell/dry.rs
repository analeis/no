//! Removes a repeated first word.

use no_core::{Command, Context, RuleDef};

/// The rule definition.
pub const RULE: RuleDef = RuleDef::new("dry", 900, true, true, matches, corrections);

fn matches(command: &Command, _: &Context) -> bool {
    command.parts.len() >= 2 && command.parts[0] == command.parts[1]
}

fn corrections(command: &Command, _: &Context) -> Vec<String> {
    vec![command.parts[1..].join(" ")]
}

#[cfg(test)]
mod tests {
    use super::{corrections, matches};
    use crate::test_support::{command, with_context};

    #[test]
    fn matches_a_repeated_word() {
        with_context(|context| {
            assert!(matches(&command("cd cd foo", ""), context));
            assert!(matches(&command("git git push origin/master", ""), context));
            assert!(!matches(&command("git push", ""), context));
        });
    }

    #[test]
    fn removes_the_repetition() {
        with_context(|context| {
            assert_eq!(
                corrections(&command("cd cd foo", ""), context),
                vec!["cd foo"]
            );
            assert_eq!(
                corrections(&command("git git push origin/master", ""), context),
                vec!["git push origin/master"]
            );
        });
    }
}
