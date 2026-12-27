//! Suggests similar commands for an unknown command.

use no_core::{Command, Context, RuleDef};

use crate::support::replace_command;

/// The rule definition.
pub const RULE: RuleDef = RuleDef::new("unknown_command", 1000, true, true, matches, corrections);

fn broken_command(output: &str) -> Option<&str> {
    output.lines().find_map(|line| {
        let (prefix, _) = line.split_once(": Unknown command")?;
        let name = prefix.rsplit(':').next()?.trim();
        (!name.is_empty()).then_some(name)
    })
}

fn suggested_commands(output: &str) -> Vec<String> {
    let mut suggestions = Vec::new();
    let mut rest = output;
    while let Some(index) = rest.find("Did you mean ") {
        let after = &rest[index + "Did you mean ".len()..];
        let end = after.find('?').unwrap_or(after.len());
        suggestions.push(after[..end].trim().to_string());
        rest = &after[end..];
    }
    suggestions
}

fn matches(command: &Command, _: &Context) -> bool {
    command
        .output
        .as_deref()
        .is_some_and(|output| broken_command(output).is_some() && output.contains("Did you mean "))
}

fn corrections(command: &Command, context: &Context) -> Vec<String> {
    let Some(output) = command.output.as_deref() else {
        return Vec::new();
    };
    let Some(broken) = broken_command(output) else {
        return Vec::new();
    };
    replace_command(
        &command.script,
        broken,
        &suggested_commands(output),
        context.config.general.num_close_matches,
    )
}

#[cfg(test)]
mod tests {
    use super::{corrections, matches};
    use crate::test_support::{command, with_context};

    #[test]
    fn matches_an_unknown_command() {
        with_context(|context| {
            assert!(matches(
                &command(
                    "hdfs dfs ls",
                    "ls: Unknown command\nDid you mean -ls?  This command begins with a dash."
                ),
                context
            ));
        });
    }

    #[test]
    fn does_not_match_without_a_suggestion() {
        with_context(|context| {
            assert!(!matches(&command("ls", "ls: Unknown command"), context));
        });
    }

    #[test]
    fn suggests_the_similar_command() {
        with_context(|context| {
            assert_eq!(
                corrections(
                    &command(
                        "hdfs dfs ls",
                        "ls: Unknown command\nDid you mean -ls?  This command begins with a dash."
                    ),
                    context
                ),
                vec!["hdfs dfs -ls".to_string()]
            );
        });
    }
}
