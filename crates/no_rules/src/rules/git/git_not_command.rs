//! Suggests the closest git subcommand.

use std::sync::LazyLock;

use no_core::{Command, Context, RuleDef};
use regex_lite::Regex;

use crate::support::git::git_support;
use crate::support::{get_all_matched_commands, replace_command};

static BROKEN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"git: '([^']*)' is not a git command").expect("valid pattern"));

/// The rule definition.
pub const RULE: RuleDef = RuleDef::new("git_not_command", 1000, true, true, matches, corrections);

fn matches(command: &Command, context: &Context) -> bool {
    let Some(command) = git_support(command, context) else {
        return false;
    };
    command.output.as_deref().is_some_and(|output| {
        output.contains(" is not a git command. See 'git --help'.")
            && (output.contains("The most similar command") || output.contains("Did you mean"))
    })
}

fn corrections(command: &Command, context: &Context) -> Vec<String> {
    let Some(command) = git_support(command, context) else {
        return Vec::new();
    };
    let Some(output) = command.output.as_deref() else {
        return Vec::new();
    };
    let Some(broken) = BROKEN
        .captures(output)
        .and_then(|captures| captures.get(1))
        .map(|broken| broken.as_str())
    else {
        return Vec::new();
    };

    let matched = get_all_matched_commands(output, &["The most similar command", "Did you mean"]);
    replace_command(
        &command.script,
        broken,
        &matched,
        context.config.general.num_close_matches,
    )
}

#[cfg(test)]
mod tests {
    use super::{corrections, matches};
    use crate::test_support::{command, with_context};

    const ONE: &str = "git: 'brnch' is not a git command. See 'git --help'.\n\nThe most similar command is\nbranch\n";
    const SEVERAL: &str = "git: 'st' is not a git command. See 'git --help'.\n\nThe most similar commands are\nstatus\nreset\nstage\nstash\nstats\n";
    const CLOSEST: &str = "git: 'tags' is not a git command. See 'git --help'.\n\nThe most similar commands are\n\tstage\n\ttag\n";

    #[test]
    fn matches_similar_command_hints() {
        with_context(|context| {
            assert!(matches(&command("git brnch", ONE), context));
            assert!(matches(&command("git st", SEVERAL), context));
        });
    }

    #[test]
    fn ignores_other_output() {
        with_context(|context| {
            assert!(!matches(&command("ls brnch", ONE), context));
            assert!(!matches(&command("git branch", "* master"), context));
        });
    }

    #[test]
    fn suggests_the_closest_commands() {
        with_context(|context| {
            assert_eq!(
                corrections(&command("git brnch", ONE), context),
                vec!["git branch"]
            );
            assert_eq!(
                corrections(&command("git st", SEVERAL), context),
                vec!["git stats", "git stash", "git stage"]
            );
            assert_eq!(
                corrections(&command("git tags", CLOSEST), context),
                vec!["git tag", "git stage"]
            );
        });
    }
}
