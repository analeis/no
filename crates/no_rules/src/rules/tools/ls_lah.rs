//! Adds `-lah` to a plain `ls`.

use no_core::{Command, Context, RuleDef};

use crate::support::is_app;

/// The rule definition.
pub const RULE: RuleDef = RuleDef::new("ls_lah", 1000, true, true, matches, corrections);

fn matches(command: &Command, _: &Context) -> bool {
    is_app(command, &["ls"]) && !command.parts.is_empty() && !command.script.contains("ls -")
}

fn corrections(command: &Command, _: &Context) -> Vec<String> {
    let mut parts = command.parts.clone();
    parts[0] = String::from("ls -lah");
    vec![parts.join(" ")]
}

#[cfg(test)]
mod tests {
    use super::{corrections, matches};
    use crate::test_support::{command, with_context};

    #[test]
    fn matches_plain_ls() {
        with_context(|context| {
            assert!(matches(&command("ls", ""), context));
            assert!(matches(&command("ls foo", ""), context));
            assert!(!matches(&command("ls -la", ""), context));
            assert!(!matches(&command("cat foo", ""), context));
        });
    }

    #[test]
    fn adds_the_flags() {
        with_context(|context| {
            assert_eq!(
                corrections(&command("ls foo", ""), context),
                vec!["ls -lah foo"]
            );
        });
    }
}
