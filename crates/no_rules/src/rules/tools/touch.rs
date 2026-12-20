//! Creates the parent directory before touching a file.

use std::sync::LazyLock;

use no_core::{Command, Context, RuleDef};
use regex_lite::Regex;

use crate::support::is_app;

static TOUCH: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"touch: (?:cannot touch ')?(.+)/.+'?:").expect("valid pattern"));

/// The rule definition.
pub const RULE: RuleDef = RuleDef::new("touch", 1000, true, true, matches, corrections);

fn matches(command: &Command, _: &Context) -> bool {
    is_app(command, &["touch"])
        && command
            .output
            .as_deref()
            .is_some_and(|output| output.to_lowercase().contains("no such file or directory"))
}

fn corrections(command: &Command, context: &Context) -> Vec<String> {
    let path = command
        .output
        .as_deref()
        .and_then(path_from_output)
        .or_else(|| path_from_command(command));
    let Some(path) = path else {
        return Vec::new();
    };

    vec![
        context
            .shell
            .and(&format!("mkdir -p {path}"), &command.script),
    ]
}

fn path_from_output(output: &str) -> Option<String> {
    TOUCH
        .captures(output)
        .and_then(|captures| captures.get(1))
        .map(|path| path.as_str().to_string())
}

fn path_from_command(command: &Command) -> Option<String> {
    let target = command.parts.get(1)?;
    let parent = std::path::Path::new(target).parent()?;
    if parent.as_os_str().is_empty() {
        None
    } else {
        Some(parent.display().to_string())
    }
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
                    "touch foo/bar",
                    "touch: cannot touch 'foo/bar': No such file or directory"
                ),
                context
            ));
        });
    }

    #[test]
    fn does_not_match_other_errors() {
        with_context(|context| {
            assert!(!matches(
                &command("touch foo", "Permission denied"),
                context
            ));
            assert!(!matches(
                &command("ls foo", "No such file or directory"),
                context
            ));
        });
    }

    #[test]
    fn creates_the_parent_first() {
        with_context(|context| {
            assert_eq!(
                corrections(
                    &command(
                        "touch foo/bar",
                        "touch: cannot touch 'foo/bar': No such file or directory"
                    ),
                    context
                ),
                vec!["mkdir -p foo && touch foo/bar"]
            );
        });
    }

    #[test]
    fn reads_the_path_from_the_command() {
        with_context(|context| {
            assert_eq!(
                corrections(
                    &command("touch dir/file", "no such file or directory"),
                    context
                ),
                vec!["mkdir -p dir && touch dir/file"]
            );
            assert_eq!(
                corrections(
                    &command("touch plain", "no such file or directory"),
                    context
                ),
                Vec::<String>::new()
            );
        });
    }
}
