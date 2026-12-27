//! Suggests task names from a Gradle error.

use no_core::{Command, Context, RuleDef};

use crate::support::{is_app, replace_command};

/// The rule definition.
pub const RULE: RuleDef = RuleDef::new("gradle_no_task", 1000, true, true, matches, corrections);

fn task_error(output: &str) -> Option<(&str, &str)> {
    output.lines().find_map(|line| {
        let (_, rest) = line.split_once("Task '")?;
        let (task, detail) = rest.split_once('\'')?;
        (detail.starts_with(" is ambiguous") || detail.starts_with(" not found"))
            .then_some((task, detail))
    })
}

fn matches(command: &Command, _: &Context) -> bool {
    is_app(command, &["gradle", "gradlew", "gradlew.bat"])
        && command.output.as_deref().and_then(task_error).is_some()
}

fn corrections(command: &Command, context: &Context) -> Vec<String> {
    let Some((broken, detail)) = command.output.as_deref().and_then(task_error) else {
        return Vec::new();
    };
    let candidates = ["Candidates are:", "Some candidates are:"]
        .iter()
        .find_map(|marker| detail.split_once(marker).map(|(_, candidates)| candidates))
        .unwrap_or_default();
    let tasks: Vec<_> = candidates
        .split('\'')
        .skip(1)
        .step_by(2)
        .filter(|task| {
            !task.is_empty()
                && task
                    .chars()
                    .all(|ch| ch.is_alphanumeric() || matches!(ch, ':' | '_' | '-' | '.'))
        })
        .map(String::from)
        .collect();
    replace_command(
        &command.script,
        broken,
        &tasks,
        context.config.general.num_close_matches,
    )
}

#[cfg(test)]
mod tests {
    use super::{corrections, matches};
    use crate::test_support::{command, with_context};

    const OUTPUT: &str = "\n\nFAILURE: Build failed with an exception.\n\n* What went wrong:\nTask 'assembler' is ambiguous in root project 'org.snake'.\n";

    #[test]
    fn matches_a_missing_task() {
        with_context(|context| {
            assert!(matches(&command("gradle assembler", OUTPUT), context));
            assert!(!matches(&command("gradle assemble", ""), context));
        });
    }

    #[test]
    fn has_no_task_list() {
        with_context(|context| {
            assert_eq!(
                corrections(&command("gradle assembler", OUTPUT), context),
                Vec::<String>::new()
            );
        });
    }

    #[test]
    fn uses_the_candidates_reported_by_gradle() {
        with_context(|context| {
            let output = "Task 'assem' is ambiguous in root project 'sample'. Candidates are: 'assemble', 'assembleDebug'.";
            assert_eq!(
                corrections(&command("./gradlew assem --quiet", output), context),
                [
                    "./gradlew assemble --quiet",
                    "./gradlew assembleDebug --quiet"
                ]
            );
        });
    }
}
