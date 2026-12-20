//! Turns `sl` into `ls`.

use no_core::{Command, Context, RuleDef};

/// The rule definition.
pub const RULE: RuleDef = RuleDef::new("sl_ls", 1000, true, true, matches, corrections);

fn matches(command: &Command, _: &Context) -> bool {
    command.script == "sl"
}

fn corrections(_: &Command, _: &Context) -> Vec<String> {
    vec![String::from("ls")]
}

#[cfg(test)]
mod tests {
    use super::{corrections, matches};
    use crate::test_support::{command, with_context};

    #[test]
    fn matches_the_mistyped_listing() {
        with_context(|context| {
            assert!(matches(&command("sl", ""), context));
            assert!(!matches(&command("ls", ""), context));
        });
    }

    #[test]
    fn swaps_to_ls() {
        with_context(|context| {
            assert_eq!(corrections(&command("sl", ""), context), vec!["ls"]);
        });
    }
}
