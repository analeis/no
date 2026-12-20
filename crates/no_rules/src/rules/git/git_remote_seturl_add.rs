//! Adds a remote that `set-url` could not find.

use no_core::{Command, Context, RuleDef};

use crate::support::git::git_support;
use crate::support::replace_argument;

/// The rule definition.
pub const RULE: RuleDef = RuleDef::new(
    "git_remote_seturl_add",
    1000,
    true,
    true,
    matches,
    corrections,
);

fn matches(command: &Command, context: &Context) -> bool {
    let Some(command) = git_support(command, context) else {
        return false;
    };
    command.script.contains("set-url")
        && command
            .output
            .as_deref()
            .is_some_and(|output| output.contains("fatal: No such remote"))
}

fn corrections(command: &Command, _: &Context) -> Vec<String> {
    vec![replace_argument(&command.script, "set-url", "add")]
}

#[cfg(test)]
mod tests {
    use super::{corrections, matches};
    use crate::test_support::{command, with_context};

    const OUTPUT: &str = "fatal: No such remote 'origin'";

    #[test]
    fn matches_a_missing_remote() {
        with_context(|context| {
            assert!(matches(
                &command("git remote set-url origin https://example.com", OUTPUT),
                context
            ));
            assert!(!matches(
                &command("git remote set-url origin x", ""),
                context
            ));
        });
    }

    #[test]
    fn adds_the_remote_instead() {
        with_context(|context| {
            assert_eq!(
                corrections(
                    &command("git remote set-url origin https://example.com", OUTPUT),
                    context
                ),
                vec!["git remote add origin https://example.com"]
            );
        });
    }
}
