//! Removes the branch created by `git branch list`.

use no_core::{Command, Context, RuleDef};

use crate::support::git::git_support;

/// The rule definition.
pub const RULE: RuleDef = RuleDef::new("git_branch_list", 1000, true, true, matches, corrections);

fn matches(command: &Command, context: &Context) -> bool {
    let Some(command) = git_support(command, context) else {
        return false;
    };
    command.parts.len() == 3 && command.parts[1] == "branch" && command.parts[2] == "list"
}

fn corrections(_: &Command, context: &Context) -> Vec<String> {
    vec![context.shell.and("git branch --delete list", "git branch")]
}

#[cfg(test)]
mod tests {
    use super::{corrections, matches};
    use crate::test_support::{command, with_context};

    #[test]
    fn matches_the_list_subcommand() {
        with_context(|context| {
            assert!(matches(&command("git branch list", ""), context));
        });
    }

    #[test]
    fn ignores_other_commands() {
        with_context(|context| {
            assert!(!matches(&command("", ""), context));
            assert!(!matches(&command("git commit", ""), context));
            assert!(!matches(&command("git branch", ""), context));
            assert!(!matches(&command("git stash list", ""), context));
        });
    }

    #[test]
    fn deletes_the_created_branch() {
        with_context(|context| {
            assert_eq!(
                corrections(&command("git branch list", ""), context),
                vec!["git branch --delete list && git branch"]
            );
        });
    }
}
