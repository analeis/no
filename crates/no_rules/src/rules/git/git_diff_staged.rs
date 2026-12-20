//! Adds `--staged` to `git diff`.

use no_core::{Command, Context, RuleDef};

use crate::support::git::git_support;
use crate::support::replace_argument;

/// The rule definition.
pub const RULE: RuleDef = RuleDef::new("git_diff_staged", 1000, true, true, matches, corrections);

fn matches(command: &Command, context: &Context) -> bool {
    let Some(command) = git_support(command, context) else {
        return false;
    };
    command.script.contains("diff") && !command.script.contains("--staged")
}

fn corrections(command: &Command, context: &Context) -> Vec<String> {
    let Some(command) = git_support(command, context) else {
        return Vec::new();
    };
    vec![replace_argument(&command.script, "diff", "diff --staged")]
}

#[cfg(test)]
mod tests {
    use super::{corrections, matches};
    use crate::test_support::{command, with_context};

    #[test]
    fn matches_unstaged_diffs() {
        with_context(|context| {
            assert!(matches(&command("git diff foo", ""), context));
            assert!(matches(&command("git diff", ""), context));
        });
    }

    #[test]
    fn ignores_staged_diffs_and_other_commands() {
        with_context(|context| {
            assert!(!matches(&command("git diff --staged", ""), context));
            assert!(!matches(&command("git tag", ""), context));
            assert!(!matches(&command("git log", ""), context));
        });
    }

    #[test]
    fn adds_the_staged_flag() {
        with_context(|context| {
            assert_eq!(
                corrections(&command("git diff", ""), context),
                vec!["git diff --staged"]
            );
            assert_eq!(
                corrections(&command("git diff foo", ""), context),
                vec!["git diff --staged foo"]
            );
        });
    }
}
