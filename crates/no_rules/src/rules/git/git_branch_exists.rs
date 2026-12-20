//! Offers to reuse or recreate an existing branch.

use std::sync::LazyLock;

use no_core::{Command, Context, RuleDef};
use regex_lite::Regex;

use crate::support::git::git_support;

static BRANCH: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"fatal: A branch named '(.+)' already exists.").expect("valid pattern")
});

/// The rule definition.
pub const RULE: RuleDef = RuleDef::new("git_branch_exists", 1000, true, true, matches, corrections);

fn matches(command: &Command, context: &Context) -> bool {
    let Some(command) = git_support(command, context) else {
        return false;
    };
    command.output.as_deref().is_some_and(|output| {
        output.contains("fatal: A branch named '") && output.contains("' already exists.")
    })
}

fn corrections(command: &Command, context: &Context) -> Vec<String> {
    let Some(command) = git_support(command, context) else {
        return Vec::new();
    };
    let Some(output) = command.output.as_deref() else {
        return Vec::new();
    };
    let Some(branch) = BRANCH
        .captures(output)
        .and_then(|captures| captures.get(1))
        .map(|branch| branch.as_str().replace('\'', "\\'"))
    else {
        return Vec::new();
    };

    let mut commands: Vec<String> = [
        ("git branch -d @branch@", "git branch @branch@"),
        ("git branch -d @branch@", "git checkout -b @branch@"),
        ("git branch -D @branch@", "git branch @branch@"),
        ("git branch -D @branch@", "git checkout -b @branch@"),
    ]
    .iter()
    .map(|(first, second)| {
        context.shell.and(
            &first.replace("@branch@", &branch),
            &second.replace("@branch@", &branch),
        )
    })
    .collect();
    commands.push(format!("git checkout {branch}"));
    commands
}

#[cfg(test)]
mod tests {
    use super::{corrections, matches};
    use crate::test_support::{command, with_context};

    const OUTPUT: &str = "fatal: A branch named 'foo' already exists.";

    #[test]
    fn matches_an_existing_branch() {
        with_context(|context| {
            assert!(matches(&command("git branch foo", OUTPUT), context));
            assert!(!matches(&command("git branch foo", ""), context));
        });
    }

    #[test]
    fn offers_reuse_and_recreate() {
        with_context(|context| {
            assert_eq!(
                corrections(&command("git branch foo", OUTPUT), context),
                vec![
                    "git branch -d foo && git branch foo",
                    "git branch -d foo && git checkout -b foo",
                    "git branch -D foo && git branch foo",
                    "git branch -D foo && git checkout -b foo",
                    "git checkout foo",
                ]
            );
        });
    }
}
