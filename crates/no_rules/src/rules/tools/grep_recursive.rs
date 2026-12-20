//! Adds `-r` when grep hits a directory.

use no_core::{Command, Context, RuleDef};

use crate::support::is_app;

/// The rule definition.
pub const RULE: RuleDef = RuleDef::new("grep_recursive", 1000, true, true, matches, corrections);

fn matches(command: &Command, _: &Context) -> bool {
    is_app(command, &["grep"])
        && command
            .output
            .as_deref()
            .is_some_and(|output| output.to_lowercase().contains("is a directory"))
}

fn corrections(command: &Command, _: &Context) -> Vec<String> {
    command
        .script
        .strip_prefix("grep ")
        .map_or_else(Vec::new, |rest| vec![format!("grep -r {rest}")])
}

#[cfg(test)]
mod tests {
    use super::{corrections, matches};
    use crate::test_support::{command, with_context};

    #[test]
    fn matches_a_directory() {
        with_context(|context| {
            assert!(matches(
                &command("grep blah .", "grep: .: Is a directory"),
                context
            ));
            assert!(matches(
                &command("grep café .", "grep: .: Is a directory"),
                context
            ));
            assert!(!matches(&command("", ""), context));
        });
    }

    #[test]
    fn adds_the_recursive_flag() {
        with_context(|context| {
            assert_eq!(
                corrections(&command("grep blah .", ""), context),
                vec!["grep -r blah ."]
            );
            assert_eq!(
                corrections(&command("grep café .", ""), context),
                vec!["grep -r café ."]
            );
        });
    }
}
