//! Adds `-r` when removing a directory.

use no_core::{Command, Context, RuleDef};

use crate::support::git::git_support;

/// The rule definition.
pub const RULE: RuleDef = RuleDef::new("git_rm_recursive", 1000, true, true, matches, corrections);

fn matches(command: &Command, context: &Context) -> bool {
    let Some(command) = git_support(command, context) else {
        return false;
    };
    command.script.contains(" rm ")
        && command.output.as_deref().is_some_and(|output| {
            output.contains("fatal: not removing '") && output.contains("' recursively without -r")
        })
}

fn corrections(command: &Command, context: &Context) -> Vec<String> {
    let Some(command) = git_support(command, context) else {
        return Vec::new();
    };
    let mut parts = command.parts;
    if let Some(index) = parts.iter().position(|part| part == "rm") {
        parts.insert(index + 1, String::from("-r"));
    }
    vec![parts.join(" ")]
}

#[cfg(test)]
mod tests {
    use super::{corrections, matches};
    use crate::test_support::{command, with_context};

    fn output(target: &str) -> String {
        format!("fatal: not removing '{target}' recursively without -r")
    }

    #[test]
    fn matches_a_directory() {
        with_context(|context| {
            for (script, target) in [("git rm foo", "foo"), ("git rm foo bar", "foo bar")] {
                assert!(
                    matches(&command(script, &output(target)), context),
                    "{script}"
                );
            }
        });
    }

    #[test]
    fn ignores_other_errors() {
        with_context(|context| {
            for script in ["git rm foo", "git rm foo bar"] {
                assert!(!matches(&command(script, ""), context), "{script}");
            }
        });
    }

    #[test]
    fn adds_the_recursive_flag() {
        with_context(|context| {
            for (script, target, expected) in [
                ("git rm foo", "foo", "git rm -r foo"),
                ("git rm foo bar", "foo bar", "git rm -r foo bar"),
            ] {
                assert_eq!(
                    corrections(&command(script, &output(target)), context),
                    vec![expected],
                    "{script}"
                );
            }
        });
    }
}
