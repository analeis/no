//! Allows merging unrelated histories.

use no_core::{Command, Context, RuleDef};

use crate::support::git::git_support;

/// The rule definition.
pub const RULE: RuleDef = RuleDef::new(
    "git_merge_unrelated",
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
    command.script.contains("merge")
        && command
            .output
            .as_deref()
            .is_some_and(|output| output.contains("fatal: refusing to merge unrelated histories"))
}

fn corrections(command: &Command, context: &Context) -> Vec<String> {
    let Some(command) = git_support(command, context) else {
        return Vec::new();
    };
    vec![format!("{} --allow-unrelated-histories", command.script)]
}

#[cfg(test)]
mod tests {
    use super::{corrections, matches};
    use crate::test_support::{command, with_context};

    const OUTPUT: &str = "fatal: refusing to merge unrelated histories";

    #[test]
    fn matches_unrelated_histories() {
        with_context(|context| {
            assert!(matches(&command("git merge test", OUTPUT), context));
            assert!(!matches(&command("git merge master", ""), context));
            assert!(!matches(&command("ls", OUTPUT), context));
        });
    }

    #[test]
    fn allows_unrelated_histories() {
        with_context(|context| {
            for script in [
                "git merge local",
                "git merge -m \"test\" local",
                "git merge -m \"test local\" local",
            ] {
                assert_eq!(
                    corrections(&command(script, OUTPUT), context),
                    vec![format!("{script} --allow-unrelated-histories")]
                );
            }
        });
    }
}
