//! Adds `-p` when a parent directory is missing.

use std::sync::LazyLock;

use no_core::{Command, Context, RuleDef};
use regex_lite::Regex;

use crate::support::{restore_sudo, strip_sudo};

static MKDIR: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\bmkdir (.*)").expect("valid pattern"));

/// The rule definition.
pub const RULE: RuleDef = RuleDef::new("mkdir_p", 1000, true, true, matches, corrections);

fn matches(command: &Command, context: &Context) -> bool {
    let (command, _) = strip_sudo(command, context);
    command.script.contains("mkdir")
        && command
            .output
            .as_deref()
            .is_some_and(|output| output.contains("No such file or directory"))
}

fn corrections(command: &Command, context: &Context) -> Vec<String> {
    let (command, had_sudo) = strip_sudo(command, context);
    let corrected = MKDIR.replace(&command.script, "mkdir -p $1").to_string();
    restore_sudo(vec![corrected], had_sudo)
}

#[cfg(test)]
mod tests {
    use super::{corrections, matches};
    use crate::test_support::{command, with_context};

    #[test]
    fn matches_a_missing_parent() {
        with_context(|context| {
            assert!(matches(
                &command(
                    "mkdir foo/bar",
                    "mkdir: cannot create directory 'foo': No such file or directory"
                ),
                context
            ));
        });
    }

    #[test]
    fn does_not_match_when_the_directory_exists() {
        with_context(|context| {
            assert!(!matches(
                &command(
                    "mkdir foo",
                    "mkdir: cannot create directory 'foo': File exists"
                ),
                context
            ));
        });
    }

    #[test]
    fn adds_the_flag() {
        with_context(|context| {
            assert_eq!(
                corrections(
                    &command("mkdir foo/bar", "No such file or directory"),
                    context
                ),
                vec!["mkdir -p foo/bar"]
            );
        });
    }

    #[test]
    fn keeps_sudo() {
        with_context(|context| {
            assert_eq!(
                corrections(
                    &command("sudo mkdir foo/bar", "No such file or directory"),
                    context
                ),
                vec!["sudo mkdir -p foo/bar"]
            );
        });
    }
}
