//! Removes a trailing cedilla.

use no_core::{Command, Context, RuleDef};

/// The rule definition.
pub const RULE: RuleDef = RuleDef::new(
    "remove_trailing_cedilla",
    1000,
    true,
    true,
    matches,
    corrections,
);

fn matches(command: &Command, _: &Context) -> bool {
    command.script.ends_with('ç')
}

fn corrections(command: &Command, _: &Context) -> Vec<String> {
    vec![
        command
            .script
            .strip_suffix('ç')
            .unwrap_or(&command.script)
            .to_string(),
    ]
}

#[cfg(test)]
mod tests {
    use super::{corrections, matches};
    use crate::test_support::{command, with_context};

    #[test]
    fn matches_a_trailing_cedilla() {
        with_context(|context| {
            assert!(matches(&command("git statusç", ""), context));
            assert!(!matches(&command("git status", ""), context));
        });
    }

    #[test]
    fn removes_it() {
        with_context(|context| {
            assert_eq!(
                corrections(&command("git statusç", ""), context),
                vec!["git status"]
            );
        });
    }
}
