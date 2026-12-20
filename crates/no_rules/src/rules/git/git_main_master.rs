//! Swaps `main` and `master` after a pathspec error.

use no_core::{Command, Context, RuleDef};

use crate::support::git::git_support;

/// The rule definition.
pub const RULE: RuleDef = RuleDef::new("git_main_master", 1200, true, true, matches, corrections);

fn matches(command: &Command, context: &Context) -> bool {
    let Some(command) = git_support(command, context) else {
        return false;
    };
    command
        .output
        .as_deref()
        .is_some_and(|output| output.contains("'master'") || output.contains("'main'"))
}

fn corrections(command: &Command, context: &Context) -> Vec<String> {
    let Some(command) = git_support(command, context) else {
        return Vec::new();
    };
    let output = command.output.as_deref().unwrap_or_default();
    if output.contains("'master'") {
        vec![command.script.replace("master", "main")]
    } else {
        vec![command.script.replace("main", "master")]
    }
}

#[cfg(test)]
mod tests {
    use super::{corrections, matches};
    use crate::test_support::{command, with_context};

    fn output(branch: &str) -> String {
        if branch.is_empty() {
            String::new()
        } else {
            format!("error: pathspec '{branch}' did not match any file(s) known to git")
        }
    }

    #[test]
    fn matches_a_missing_main_or_master() {
        with_context(|context| {
            assert!(matches(
                &command("git checkout main", &output("main")),
                context
            ));
            assert!(matches(
                &command("git checkout master", &output("master")),
                context
            ));
            assert!(matches(&command("git show main", &output("main")), context));
        });
    }

    #[test]
    fn ignores_other_branches() {
        with_context(|context| {
            assert!(!matches(&command("git checkout master", ""), context));
            assert!(!matches(&command("git checkout main", ""), context));
            assert!(!matches(
                &command("git checkout wibble", &output("wibble")),
                context
            ));
        });
    }

    #[test]
    fn swaps_the_branch_name() {
        with_context(|context| {
            assert_eq!(
                corrections(&command("git checkout main", &output("main")), context),
                vec!["git checkout master"]
            );
            assert_eq!(
                corrections(&command("git checkout master", &output("master")), context),
                vec!["git checkout main"]
            );
            assert_eq!(
                corrections(&command("git checkout wibble", &output("wibble")), context),
                vec!["git checkout wibble"]
            );
        });
    }
}
