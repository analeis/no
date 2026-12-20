//! Restores a missing second dash in a flag.

use no_core::{Command, Context, RuleDef};

use crate::support::git::git_support;
use crate::support::replace_argument;

/// The rule definition.
pub const RULE: RuleDef = RuleDef::new("git_two_dashes", 1000, true, true, matches, corrections);

fn matches(command: &Command, context: &Context) -> bool {
    let Some(command) = git_support(command, context) else {
        return false;
    };
    command.output.as_deref().is_some_and(|output| {
        output.contains("error: did you mean `") && output.contains("` (with two dashes ?)")
    })
}

fn corrections(command: &Command, context: &Context) -> Vec<String> {
    let Some(command) = git_support(command, context) else {
        return Vec::new();
    };
    let Some(output) = command.output.as_deref() else {
        return Vec::new();
    };
    let Some(to) = output.split('`').nth(1) else {
        return Vec::new();
    };
    let Some(from) = to.get(1..) else {
        return Vec::new();
    };

    vec![replace_argument(&command.script, from, to)]
}

#[cfg(test)]
mod tests {
    use super::{corrections, matches};
    use crate::test_support::{command, with_context};

    fn output(value: &str) -> String {
        format!("error: did you mean `{value}` (with two dashes ?)")
    }

    #[test]
    fn matches_the_hint() {
        with_context(|context| {
            for (script, value) in [
                ("git add -patch", "--patch"),
                ("git checkout -patch", "--patch"),
                ("git commit -amend", "--amend"),
                ("git push -tags", "--tags"),
                ("git rebase -continue", "--continue"),
            ] {
                assert!(
                    matches(&command(script, &output(value)), context),
                    "{script}"
                );
            }
        });
    }

    #[test]
    fn ignores_already_correct_commands() {
        with_context(|context| {
            for script in [
                "git add --patch",
                "git checkout --patch",
                "git commit --amend",
                "git push --tags",
                "git rebase --continue",
            ] {
                assert!(!matches(&command(script, ""), context), "{script}");
            }
        });
    }

    #[test]
    fn adds_the_missing_dash() {
        with_context(|context| {
            for (script, value, expected) in [
                ("git add -patch", "--patch", "git add --patch"),
                ("git checkout -patch", "--patch", "git checkout --patch"),
                ("git init -bare", "--bare", "git init --bare"),
                ("git commit -amend", "--amend", "git commit --amend"),
                ("git push -tags", "--tags", "git push --tags"),
                (
                    "git rebase -continue",
                    "--continue",
                    "git rebase --continue",
                ),
            ] {
                assert_eq!(
                    corrections(&command(script, &output(value)), context),
                    vec![expected],
                    "{script}"
                );
            }
        });
    }
}
