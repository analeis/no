//! Stages changes before an empty commit.

use no_core::{Command, Context, RuleDef};

use crate::support::git::git_support;
use crate::support::replace_argument;

/// The rule definition.
pub const RULE: RuleDef = RuleDef::new("git_commit_add", 1000, true, true, matches, corrections);

fn matches(command: &Command, context: &Context) -> bool {
    let Some(command) = git_support(command, context) else {
        return false;
    };
    command.parts.iter().any(|part| part == "commit")
        && command
            .output
            .as_deref()
            .is_some_and(|output| output.contains("no changes added to commit"))
}

fn corrections(command: &Command, context: &Context) -> Vec<String> {
    let Some(command) = git_support(command, context) else {
        return Vec::new();
    };
    ["-a", "-p"]
        .iter()
        .map(|option| replace_argument(&command.script, "commit", &format!("commit {option}")))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{corrections, matches};
    use crate::test_support::{command, with_context};

    const OUTPUT: &str = "no changes added to commit (use \"git add\" and/or \"git commit -a\")";

    #[test]
    fn matches_an_empty_commit() {
        with_context(|context| {
            assert!(matches(&command("git commit -m test", OUTPUT), context));
            assert!(!matches(&command("git commit -m test", ""), context));
            assert!(!matches(&command("git status", OUTPUT), context));
        });
    }

    #[test]
    fn offers_all_and_patch() {
        with_context(|context| {
            assert_eq!(
                corrections(&command("git commit -m test", OUTPUT), context),
                vec!["git commit -a -m test", "git commit -p -m test"]
            );
        });
    }
}
