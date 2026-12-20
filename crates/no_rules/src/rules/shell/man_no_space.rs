//! Adds the missing space in `mandiff`.

use no_core::{Command, Context, RuleDef};

/// The rule definition.
pub const RULE: RuleDef = RuleDef::new("man_no_space", 2000, true, true, matches, corrections);

fn matches(command: &Command, _: &Context) -> bool {
    command.script.starts_with("man")
        && command
            .output
            .as_deref()
            .is_some_and(|output| output.to_lowercase().contains("command not found"))
}

fn corrections(command: &Command, _: &Context) -> Vec<String> {
    vec![format!("man {}", &command.script[3..])]
}

#[cfg(test)]
mod tests {
    use super::{corrections, matches};
    use crate::test_support::{command, with_context};

    #[test]
    fn matches_a_joined_man_page() {
        with_context(|context| {
            assert!(matches(
                &command("mandiff", "mandiff: command not found"),
                context
            ));
            assert!(!matches(&command("man diff", "No manual entry"), context));
            assert!(!matches(&command("ls", "command not found"), context));
        });
    }

    #[test]
    fn inserts_the_space() {
        with_context(|context| {
            assert_eq!(
                corrections(&command("mandiff", ""), context),
                vec!["man diff"]
            );
        });
    }
}
