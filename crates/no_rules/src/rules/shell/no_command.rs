//! Suggests the closest program for an unknown command.

use no_core::{Command, Context, RuleDef};

use crate::support::{
    get_all_executables, get_close_matches, get_closest, get_valid_history_without_current,
};

/// The rule definition.
pub const RULE: RuleDef = RuleDef::new("no_command", 3000, true, true, matches, corrections);

fn matches(command: &Command, context: &Context) -> bool {
    let Some(first) = command.first_part() else {
        return false;
    };
    if context.probes.resolver.resolves(first) {
        return false;
    }

    let output = command.output.as_deref().unwrap_or_default();
    (output.contains("not found") || output.contains("is not recognized as"))
        && !get_close_matches(
            first,
            &get_all_executables(context),
            context.config.general.num_close_matches,
            0.6,
        )
        .is_empty()
}

fn corrections(command: &Command, context: &Context) -> Vec<String> {
    let Some(old) = command.first_part().map(String::from) else {
        return Vec::new();
    };
    let all = get_all_executables(context);
    let used: Vec<String> = get_valid_history_without_current(command, context)
        .iter()
        .filter_map(|line| line.split(' ').next().map(String::from))
        .collect();

    let mut new_commands = Vec::new();
    if let Some(already_used) = get_closest(&old, &used, 0.6, false) {
        new_commands.push(already_used);
    }
    for candidate in get_close_matches(&old, &all, context.config.general.num_close_matches, 0.6) {
        if !new_commands.contains(&candidate) {
            new_commands.push(candidate);
        }
    }

    new_commands
        .iter()
        .map(|candidate| command.script.replacen(&old, candidate, 1))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{corrections, matches};
    use crate::test_support::{TestContext, command, context_with};

    fn setup() -> TestContext {
        TestContext {
            executables: ["vim", "fsck", "git", "go", "python"]
                .map(String::from)
                .to_vec(),
            history: vec![String::from("git commit")],
            ..TestContext::default()
        }
    }

    #[test]
    fn matches_unknown_commands_with_close_matches() {
        let setup = setup();
        context_with(&setup, |context| {
            for (script, output) in [
                ("vom file.py", "vom: not found"),
                ("fucck", "fucck: not found"),
                (
                    "puthon",
                    "'puthon' is not recognized as an internal or external command",
                ),
                ("got commit", "got: command not found"),
                ("gti commit -m \"new commit\"", "gti: command not found"),
            ] {
                assert!(matches(&command(script, output), context), "{script}");
            }
        });
    }

    #[test]
    fn ignores_known_or_unmatched_commands() {
        let setup = setup();
        context_with(&setup, |context| {
            assert!(!matches(&command("qweqwe", "qweqwe: not found"), context));
            assert!(!matches(&command("vom file.py", "some text"), context));
            assert!(!matches(&command("vim file.py", "vim: not found"), context));
        });
    }

    #[test]
    fn suggests_close_commands() {
        let setup = setup();
        context_with(&setup, |context| {
            assert_eq!(
                corrections(&command("vom file.py", ""), context),
                vec!["vim file.py"]
            );
            assert_eq!(corrections(&command("fucck", ""), context), vec!["fsck"]);
            assert_eq!(
                corrections(&command("got commit", ""), context),
                vec!["git commit", "go commit"]
            );
            assert_eq!(
                corrections(&command("gti commit -m \"new commit\"", ""), context),
                vec!["git commit -m \"new commit\""]
            );
        });
    }
}
