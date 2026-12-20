//! Adds the missing space in `cd..`.

use no_core::{Command, Context, RuleDef};

/// The rule definition.
pub const RULE: RuleDef = RuleDef::new("cd_parent", 1000, true, true, matches, corrections);

fn matches(command: &Command, _: &Context) -> bool {
    command.script == "cd.."
}

fn corrections(_: &Command, _: &Context) -> Vec<String> {
    vec![String::from("cd ..")]
}

#[cfg(test)]
mod tests {
    use super::{corrections, matches};
    use crate::test_support::{command, with_context};

    #[test]
    fn matches_the_joined_form() {
        with_context(|context| {
            assert!(matches(
                &command("cd..", "cd..: command not found"),
                context
            ));
            assert!(!matches(&command("", ""), context));
            assert!(!matches(&command("cd ..", ""), context));
        });
    }

    #[test]
    fn adds_the_missing_space() {
        with_context(|context| {
            assert_eq!(corrections(&command("cd..", ""), context), vec!["cd .."]);
        });
    }
}
