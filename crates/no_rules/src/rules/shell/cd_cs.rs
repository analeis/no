//! Turns the `cs` typo into `cd`.

use no_core::{Command, Context, RuleDef};

/// The rule definition.
pub const RULE: RuleDef = RuleDef::new("cd_cs", 900, true, true, matches, corrections);

fn matches(command: &Command, _: &Context) -> bool {
    command.first_part() == Some("cs")
}

fn corrections(command: &Command, _: &Context) -> Vec<String> {
    vec![format!("cd{}", &command.script[2..])]
}

#[cfg(test)]
mod tests {
    use super::{corrections, matches};
    use crate::test_support::{command, with_context};

    #[test]
    fn matches_the_typo() {
        with_context(|context| {
            assert!(matches(
                &command("cs /etc", "cs: command not found"),
                context
            ));
            assert!(!matches(&command("cd /etc", ""), context));
            assert!(!matches(&command("", ""), context));
        });
    }

    #[test]
    fn becomes_cd() {
        with_context(|context| {
            assert_eq!(
                corrections(&command("cs /etc", ""), context),
                vec!["cd /etc"]
            );
            assert_eq!(corrections(&command("cs", ""), context), vec!["cd"]);
        });
    }
}
