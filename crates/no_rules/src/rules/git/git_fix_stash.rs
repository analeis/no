//! Fixes a mistyped stash subcommand.

use no_core::{Command, Context, RuleDef};

use crate::support::git::git_support;
use crate::support::{get_closest, replace_argument};

const STASH_COMMANDS: &[&str] = &[
    "apply", "branch", "clear", "drop", "list", "pop", "save", "show",
];

/// The rule definition.
pub const RULE: RuleDef = RuleDef::new("git_fix_stash", 1000, true, true, matches, corrections);

fn matches(command: &Command, context: &Context) -> bool {
    let Some(command) = git_support(command, context) else {
        return false;
    };
    command.parts.len() > 1
        && command.parts[1] == "stash"
        && command
            .output
            .as_deref()
            .is_some_and(|output| output.contains("usage:"))
}

fn corrections(command: &Command, context: &Context) -> Vec<String> {
    let Some(command) = git_support(command, context) else {
        return Vec::new();
    };
    let Some(stash_command) = command.parts.get(2) else {
        return Vec::new();
    };
    let possibilities: Vec<String> = STASH_COMMANDS.iter().map(|&c| c.to_string()).collect();

    if let Some(fixed) = get_closest(stash_command, &possibilities, 0.6, false) {
        vec![replace_argument(&command.script, stash_command, &fixed)]
    } else {
        let mut parts = command.parts.clone();
        parts.insert(2, String::from("save"));
        vec![parts.join(" ")]
    }
}

#[cfg(test)]
mod tests {
    use super::{corrections, matches};
    use crate::test_support::{command, with_context};

    #[test]
    fn matches_a_stash_usage_error() {
        with_context(|context| {
            assert!(matches(
                &command("git stash aply", "usage: git stash apply"),
                context
            ));
            assert!(!matches(&command("git stash list", ""), context));
            assert!(!matches(
                &command("git status", "usage: git stash"),
                context
            ));
        });
    }

    #[test]
    fn fixes_the_subcommand() {
        with_context(|context| {
            assert_eq!(
                corrections(&command("git stash aply", "usage: git stash"), context),
                vec!["git stash apply"]
            );
        });
    }

    #[test]
    fn inserts_save_when_nothing_matches() {
        with_context(|context| {
            assert_eq!(
                corrections(&command("git stash xyz", "usage: git stash"), context),
                vec!["git stash save xyz"]
            );
        });
    }
}
