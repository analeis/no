//! Adds `--force-with-lease` to a rejected push.

use no_core::{Command, Context, RuleDef};

use crate::support::git::git_support;
use crate::support::replace_argument;

/// The rule definition.
pub const RULE: RuleDef = RuleDef::new("git_push_force", 1000, false, true, matches, corrections);

fn matches(command: &Command, context: &Context) -> bool {
    let Some(command) = git_support(command, context) else {
        return false;
    };
    command.script.contains("push")
        && command.output.as_deref().is_some_and(|output| {
            output.contains("! [rejected]")
                && output.contains("failed to push some refs to")
                && output.contains(
                    "Updates were rejected because the tip of your current branch is behind",
                )
        })
}

fn corrections(command: &Command, context: &Context) -> Vec<String> {
    let Some(command) = git_support(command, context) else {
        return Vec::new();
    };
    vec![replace_argument(
        &command.script,
        "push",
        "push --force-with-lease",
    )]
}

#[cfg(test)]
mod tests {
    use super::{corrections, matches};
    use crate::test_support::{command, with_context};

    const OUTPUT: &str = "! [rejected]        main -> main (non-fast-forward)\nerror: failed to push some refs to 'origin'\nhint: Updates were rejected because the tip of your current branch is behind\n";

    #[test]
    fn matches_a_rejected_push() {
        with_context(|context| {
            assert!(matches(&command("git push", OUTPUT), context));
            assert!(!matches(&command("git push", ""), context));
        });
    }

    #[test]
    fn forces_with_lease() {
        with_context(|context| {
            assert_eq!(
                corrections(&command("git push", OUTPUT), context),
                vec!["git push --force-with-lease"]
            );
            assert_eq!(
                corrections(&command("git push origin main", OUTPUT), context),
                vec!["git push --force-with-lease origin main"]
            );
        });
    }
}
