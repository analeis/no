//! Adds `-rf` when removing a directory.

use std::sync::LazyLock;

use no_core::{Command, Context, RuleDef};
use regex_lite::Regex;

use crate::support::{restore_sudo, strip_sudo};

static RM: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\brm (.*)").expect("valid pattern"));

/// The rule definition.
pub const RULE: RuleDef = RuleDef::new("rm_dir", 1000, true, true, matches, corrections);

fn matches(command: &Command, context: &Context) -> bool {
    let (command, _) = strip_sudo(command, context);
    command.script.contains("rm")
        && command
            .output
            .as_deref()
            .is_some_and(|output| output.to_lowercase().contains("is a directory"))
}

fn corrections(command: &Command, context: &Context) -> Vec<String> {
    let (command, had_sudo) = strip_sudo(command, context);
    let arguments = if command.script.contains("hdfs") {
        "-r"
    } else {
        "-rf"
    };
    let corrected = RM
        .replace(&command.script, format!("rm {arguments} $1"))
        .to_string();
    restore_sudo(vec![corrected], had_sudo)
}

#[cfg(test)]
mod tests {
    use super::{corrections, matches};
    use crate::test_support::{command, with_context};

    #[test]
    fn matches_a_directory() {
        with_context(|context| {
            assert!(matches(
                &command("rm foo", "rm: cannot remove 'foo': Is a directory"),
                context
            ));
        });
    }

    #[test]
    fn does_not_match_a_file() {
        with_context(|context| {
            assert!(!matches(
                &command("rm foo", "rm: cannot remove 'foo'"),
                context
            ));
        });
    }

    #[test]
    fn adds_the_recursive_flags() {
        with_context(|context| {
            assert_eq!(
                corrections(&command("rm foo", "Is a directory"), context),
                vec!["rm -rf foo"]
            );
            assert_eq!(
                corrections(&command("rm hdfs://x", "Is a directory"), context),
                vec!["rm -r hdfs://x"]
            );
        });
    }

    #[test]
    fn keeps_sudo() {
        with_context(|context| {
            assert_eq!(
                corrections(&command("sudo rm foo", "Is a directory"), context),
                vec!["sudo rm -rf foo"]
            );
        });
    }
}
