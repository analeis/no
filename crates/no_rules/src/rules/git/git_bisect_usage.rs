//! Suggests bisect subcommands from the usage line.

use std::sync::LazyLock;

use no_core::{Command, Context, RuleDef};
use regex_lite::Regex;

use crate::support::git::git_support;
use crate::support::replace_command;

static BROKEN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"git bisect ([^ $]*).*").expect("valid pattern"));
static USAGE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"usage: git bisect \[([^\]]+)\]").expect("valid pattern"));

/// The rule definition.
pub const RULE: RuleDef = RuleDef::new("git_bisect_usage", 1000, true, true, matches, corrections);

fn matches(command: &Command, context: &Context) -> bool {
    let Some(command) = git_support(command, context) else {
        return false;
    };
    command.parts.iter().any(|part| part == "bisect")
        && command
            .output
            .as_deref()
            .is_some_and(|output| output.contains("usage: git bisect"))
}

fn corrections(command: &Command, context: &Context) -> Vec<String> {
    let Some(command) = git_support(command, context) else {
        return Vec::new();
    };
    let Some(output) = command.output.as_deref() else {
        return Vec::new();
    };
    let Some(broken) = BROKEN
        .captures(&command.script)
        .and_then(|captures| captures.get(1))
        .map(|found| found.as_str())
    else {
        return Vec::new();
    };
    let Some(usage) = USAGE
        .captures(output)
        .and_then(|captures| captures.get(1))
        .map(|found| found.as_str())
    else {
        return Vec::new();
    };

    let matched: Vec<String> = usage.split('|').map(String::from).collect();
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

    const OUTPUT: &str = "usage: git bisect [help|start|bad|good|new|old|terms|skip|next|reset|visualize|replay|log|run]";

    #[test]
    fn matches_a_bisect_usage_error() {
        with_context(|context| {
            for script in ["git bisect strt", "git bisect rset", "git bisect goood"] {
                assert!(matches(&command(script, OUTPUT), context), "{script}");
            }
            assert!(!matches(&command("git bisect", ""), context));
            assert!(!matches(&command("git bisect start", ""), context));
        });
    }

    #[test]
    fn suggests_usage_words() {
        with_context(|context| {
            for (script, expected) in [
                (
                    "git bisect goood",
                    vec!["git bisect good", "git bisect old", "git bisect log"],
                ),
                (
                    "git bisect strt",
                    vec!["git bisect start", "git bisect terms", "git bisect reset"],
                ),
                (
                    "git bisect rset",
                    vec!["git bisect reset", "git bisect next", "git bisect start"],
                ),
            ] {
                assert_eq!(
                    corrections(&command(script, OUTPUT), context),
                    expected,
                    "{script}"
                );
            }
        });
    }
}
