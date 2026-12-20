//! Pulls before pushing a rejected branch.

use no_core::{Command, Context, RuleDef};

use crate::support::git::git_support;
use crate::support::replace_argument;

/// The rule definition.
pub const RULE: RuleDef = RuleDef::new("git_push_pull", 1000, true, true, matches, corrections);

fn matches(command: &Command, context: &Context) -> bool {
    let Some(command) = git_support(command, context) else {
        return false;
    };
    command.script.contains("push")
        && command.output.as_deref().is_some_and(|output| {
            output.contains("! [rejected]")
                && output.contains("failed to push some refs to")
                && (output.contains(
                    "Updates were rejected because the tip of your current branch is behind",
                ) || output
                    .contains("Updates were rejected because the remote contains work that you do"))
        })
}

fn corrections(command: &Command, context: &Context) -> Vec<String> {
    let Some(command) = git_support(command, context) else {
        return Vec::new();
    };
    let pulled = replace_argument(&command.script, "push", "pull");
    vec![context.shell.and(&pulled, &command.script)]
}

#[cfg(test)]
mod tests {
    use super::{corrections, matches};
    use crate::test_support::{command, with_context};

    const BEHIND: &str = "! [rejected]        main -> main (non-fast-forward)\nerror: failed to push some refs to 'origin'\nhint: Updates were rejected because the tip of your current branch is behind\n";
    const REMOTE_WORK: &str = "! [rejected]        main -> main (fetch first)\nerror: failed to push some refs to 'origin'\nhint: Updates were rejected because the remote contains work that you do not have locally.\n";

    #[test]
    fn matches_a_rejected_push() {
        with_context(|context| {
            assert!(matches(&command("git push", BEHIND), context));
            assert!(matches(&command("git push", REMOTE_WORK), context));
        });
    }

    #[test]
    fn ignores_other_errors() {
        with_context(|context| {
            assert!(!matches(&command("git push", ""), context));
            assert!(!matches(&command("git status", BEHIND), context));
        });
    }

    #[test]
    fn pulls_before_pushing() {
        with_context(|context| {
            assert_eq!(
                corrections(&command("git push", BEHIND), context),
                vec!["git pull && git push"]
            );
            assert_eq!(
                corrections(&command("git push origin main", BEHIND), context),
                vec!["git pull origin main && git push origin main"]
            );
        });
    }
}
