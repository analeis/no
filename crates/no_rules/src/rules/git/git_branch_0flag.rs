//! Turns a mistyped `0` branch flag into `-`.

use no_core::{Command, Context, RuleDef};

use crate::support::git::git_support;

/// The rule definition.
pub const RULE: RuleDef = RuleDef::new("git_branch_0flag", 1000, true, true, matches, corrections);

fn first_0flag(parts: &[String]) -> Option<&str> {
    parts
        .iter()
        .find(|part| part.chars().count() == 2 && part.starts_with('0'))
        .map(String::as_str)
}

fn matches(command: &Command, context: &Context) -> bool {
    let Some(command) = git_support(command, context) else {
        return false;
    };
    command.parts.get(1).is_some_and(|part| part == "branch")
        && first_0flag(&command.parts).is_some()
}

fn corrections(command: &Command, context: &Context) -> Vec<String> {
    let Some(command) = git_support(command, context) else {
        return Vec::new();
    };
    let Some(branch) = first_0flag(&command.parts) else {
        return Vec::new();
    };
    let fixed_flag = branch.replace('0', "-");
    let fixed_script = command.script.replace(branch, &fixed_flag);

    let output = command.output.as_deref().unwrap_or_default();
    if output.contains("A branch named '") && output.contains("' already exists.") {
        vec![
            context
                .shell
                .and(&format!("git branch -D {branch}"), &fixed_script),
        ]
    } else {
        vec![fixed_script]
    }
}

#[cfg(test)]
mod tests {
    use super::{corrections, matches};
    use crate::test_support::{command, with_context};

    #[test]
    fn matches_a_zero_flag() {
        with_context(|context| {
            assert!(matches(&command("git branch 0v", ""), context));
            assert!(matches(&command("git branch 0r", ""), context));
        });
    }

    #[test]
    fn ignores_other_commands() {
        with_context(|context| {
            assert!(!matches(&command("git branch", ""), context));
            assert!(!matches(&command("git checkout 0v", ""), context));
            assert!(!matches(&command("ls 0v", ""), context));
        });
    }

    #[test]
    fn replaces_the_zero() {
        with_context(|context| {
            assert_eq!(
                corrections(&command("git branch 0v", ""), context),
                vec!["git branch -v"]
            );
        });
    }

    #[test]
    fn deletes_an_existing_branch_first() {
        with_context(|context| {
            assert_eq!(
                corrections(
                    &command(
                        "git branch 0v",
                        "fatal: A branch named '0v' already exists."
                    ),
                    context
                ),
                vec!["git branch -D 0v && git branch -v"]
            );
        });
    }
}
