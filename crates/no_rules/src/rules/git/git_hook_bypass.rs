//! Adds `--no-verify` to hooked commands.

use no_core::{Command, Context, RuleDef};

use crate::support::git::git_support;
use crate::support::replace_argument;

const HOOKED_COMMANDS: [&str; 3] = ["am", "commit", "push"];

/// The rule definition.
pub const RULE: RuleDef = RuleDef::new("git_hook_bypass", 1100, true, false, matches, corrections);

fn matches(command: &Command, context: &Context) -> bool {
    let Some(command) = git_support(command, context) else {
        return false;
    };
    HOOKED_COMMANDS
        .iter()
        .any(|hooked| command.parts.iter().any(|part| part == hooked))
}

fn corrections(command: &Command, context: &Context) -> Vec<String> {
    let Some(command) = git_support(command, context) else {
        return Vec::new();
    };
    let Some(hooked) = HOOKED_COMMANDS
        .iter()
        .find(|hooked| command.parts.iter().any(|part| part == *hooked))
    else {
        return Vec::new();
    };
    vec![replace_argument(
        &command.script,
        hooked,
        &format!("{hooked} --no-verify"),
    )]
}

#[cfg(test)]
mod tests {
    use super::{corrections, matches};
    use crate::test_support::{command, with_context};

    #[test]
    fn matches_hooked_commands() {
        with_context(|context| {
            assert!(matches(&command("git commit -m test", ""), context));
            assert!(matches(&command("git push", ""), context));
            assert!(matches(&command("git am patch", ""), context));
        });
    }

    #[test]
    fn ignores_other_commands() {
        with_context(|context| {
            assert!(!matches(&command("git status", ""), context));
            assert!(!matches(&command("ls commit", ""), context));
        });
    }

    #[test]
    fn bypasses_the_hook() {
        with_context(|context| {
            assert_eq!(
                corrections(&command("git commit -m test", ""), context),
                vec!["git commit --no-verify -m test"]
            );
            assert_eq!(
                corrections(&command("git push origin main", ""), context),
                vec!["git push --no-verify origin main"]
            );
        });
    }
}
