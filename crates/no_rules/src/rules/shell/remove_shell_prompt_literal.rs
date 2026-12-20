//! Removes a copied `$` prompt.

use std::sync::LazyLock;

use no_core::{Command, Context, RuleDef};
use regex_lite::Regex;

static PROMPT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[\s]*\$ [\S]+").expect("valid pattern"));

/// The rule definition.
pub const RULE: RuleDef = RuleDef::new(
    "remove_shell_prompt_literal",
    1000,
    true,
    true,
    matches,
    corrections,
);

fn matches(command: &Command, _: &Context) -> bool {
    command
        .output
        .as_deref()
        .is_some_and(|output| output.contains("$: command not found"))
        && PROMPT.is_match(&command.script)
}

fn corrections(command: &Command, _: &Context) -> Vec<String> {
    vec![command.script.trim_start_matches(['$', ' ']).to_string()]
}

#[cfg(test)]
mod tests {
    use super::{corrections, matches};
    use crate::test_support::{command, with_context};

    const OUTPUT: &str = "$: command not found";

    #[test]
    fn matches_a_copied_prompt() {
        with_context(|context| {
            for script in [
                "$ cd newdir",
                " $ cd newdir",
                "$ $ cd newdir",
                " $ $ cd newdir",
            ] {
                assert!(matches(&command(script, OUTPUT), context), "{script}");
            }
        });
    }

    #[test]
    fn ignores_plain_commands() {
        with_context(|context| {
            for (script, output) in [
                ("$", OUTPUT),
                (" $", OUTPUT),
                ("$?", "127: command not found"),
                (" $?", "127: command not found"),
                ("", ""),
            ] {
                assert!(!matches(&command(script, output), context), "{script}");
            }
        });
    }

    #[test]
    fn removes_the_prompt() {
        with_context(|context| {
            for (script, expected) in [
                ("$ cd newdir", "cd newdir"),
                ("$ $ cd newdir", "cd newdir"),
                ("$ python3 -m virtualenv env", "python3 -m virtualenv env"),
                (
                    " $ $ $ python3 -m virtualenv env",
                    "python3 -m virtualenv env",
                ),
            ] {
                assert_eq!(
                    corrections(&command(script, OUTPUT), context),
                    vec![expected]
                );
            }
        });
    }
}
