use std::sync::LazyLock;

use no_core::{Command, Context, RuleDef};
use regex_lite::Regex;

use crate::support::is_app;

static TOUCH: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"touch: (?:cannot touch ')?(.+)/.+'?:").expect("valid pattern"));

pub const RULE: RuleDef = RuleDef::new("touch", 1000, true, true, matches, corrections);

fn matches(command: &Command, _: &Context) -> bool {
    is_app(command, &["touch"])
        && command
            .output
            .as_deref()
            .is_some_and(|output| output.contains("No such file or directory"))
}

fn corrections(command: &Command, context: &Context) -> Vec<String> {
    let Some(output) = command.output.as_deref() else {
        return Vec::new();
    };
    let Some(path) = TOUCH
        .captures(output)
        .and_then(|captures| captures.get(1))
        .map(|path| path.as_str())
    else {
        return Vec::new();
    };

    vec![
        context
            .shell
            .and(&format!("mkdir -p {path}"), &command.script),
    ]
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
}
