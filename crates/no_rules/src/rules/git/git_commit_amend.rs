//! Amends the previous commit.

use no_core::{Command, Context, RuleDef};

use crate::support::git::git_support;

/// The rule definition.
pub const RULE: RuleDef = RuleDef::new("git_commit_amend", 1000, true, true, matches, corrections);

fn matches(command: &Command, context: &Context) -> bool {
    let Some(command) = git_support(command, context) else {
        return false;
    };
    command.parts.iter().any(|part| part == "commit")
}

fn corrections(_: &Command, _: &Context) -> Vec<String> {
    vec![String::from("git commit --amend")]
}

#[cfg(test)]
mod tests {
    use super::{corrections, matches};
    use crate::test_support::{command, with_context};

    #[test]
    fn matches_commit_commands() {
        with_context(|context| {
            assert!(matches(
                &command("git commit -m \"test\"", "test output"),
                context
            ));
            assert!(matches(&command("git commit", ""), context));
        });
    }

    #[test]
    fn ignores_other_commands() {
        with_context(|context| {
            assert!(!matches(&command("git branch foo", ""), context));
            assert!(!matches(
                &command("git checkout feature/test_commit", ""),
                context
            ));
            assert!(!matches(&command("git push", ""), context));
        });
    }

    #[test]
    fn amends_the_commit() {
        with_context(|context| {
            assert_eq!(
                corrections(&command("git commit -m \"test commit\"", ""), context),
                vec!["git commit --amend"]
            );
        });
    }
}
