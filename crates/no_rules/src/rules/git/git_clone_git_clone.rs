//! Collapses a duplicated `git clone`.

use no_core::{Command, Context, RuleDef};

use crate::support::git::git_support;

/// The rule definition.
pub const RULE: RuleDef = RuleDef::new(
    "git_clone_git_clone",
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
    command.script.contains(" git clone ")
        && command
            .output
            .as_deref()
            .is_some_and(|output| output.contains("fatal: Too many arguments."))
}

fn corrections(command: &Command, context: &Context) -> Vec<String> {
    let Some(command) = git_support(command, context) else {
        return Vec::new();
    };
    vec![command.script.replacen(" git clone ", " ", 1)]
}

#[cfg(test)]
mod tests {
    use super::{corrections, matches};
    use crate::test_support::{command, with_context};

    const OUTPUT: &str =
        "\nfatal: Too many arguments.\n\nusage: git clone [<options>] [--] <repo> [<dir>]\n";

    #[test]
    fn matches_a_duplicated_clone() {
        with_context(|context| {
            assert!(matches(
                &command("git clone git clone foo", OUTPUT),
                context
            ));
        });
    }

    #[test]
    fn ignores_other_commands() {
        with_context(|context| {
            assert!(!matches(&command("", ""), context));
            assert!(!matches(&command("git branch", ""), context));
            assert!(!matches(&command("git clone foo", ""), context));
            assert!(!matches(&command("git clone foo bar baz", OUTPUT), context));
        });
    }

    #[test]
    fn removes_the_duplicate() {
        with_context(|context| {
            assert_eq!(
                corrections(&command("git clone git clone foo", OUTPUT), context),
                vec!["git clone foo"]
            );
        });
    }
}
