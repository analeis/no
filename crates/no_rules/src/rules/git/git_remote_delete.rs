//! Uses `git remote remove` instead of `delete`.

use no_core::{Command, Context, RuleDef};

use crate::support::git::git_support;

/// The rule definition.
pub const RULE: RuleDef = RuleDef::new("git_remote_delete", 1000, true, true, matches, corrections);

fn matches(command: &Command, context: &Context) -> bool {
    git_support(command, context).is_some_and(|command| command.script.contains("remote delete"))
}

fn corrections(command: &Command, context: &Context) -> Vec<String> {
    let Some(command) = git_support(command, context) else {
        return Vec::new();
    };
    vec![command.script.replacen("delete", "remove", 1)]
}

#[cfg(test)]
mod tests {
    use super::{corrections, matches};
    use crate::test_support::{command, with_context};

    #[test]
    fn matches_the_delete_subcommand() {
        with_context(|context| {
            assert!(matches(&command("git remote delete foo", ""), context));
        });
    }

    #[test]
    fn ignores_other_commands() {
        with_context(|context| {
            assert!(!matches(&command("git remote remove foo", ""), context));
            assert!(!matches(&command("git remote add foo", ""), context));
            assert!(!matches(&command("git commit", ""), context));
        });
    }

    #[test]
    fn uses_remove() {
        with_context(|context| {
            assert_eq!(
                corrections(&command("git remote delete foo", ""), context),
                vec!["git remote remove foo"]
            );
            assert_eq!(
                corrections(&command("git remote delete delete", ""), context),
                vec!["git remote remove delete"]
            );
        });
    }
}
