//! Suggests a similar command from history.

use no_core::{Command, Context, RuleDef};

use crate::support::{get_close_matches, get_closest, get_valid_history_without_current};

/// The rule definition.
pub const RULE: RuleDef = RuleDef::new("history", 9999, true, true, matches, corrections);

fn matches(command: &Command, context: &Context) -> bool {
    let history = get_valid_history_without_current(command, context);
    !get_close_matches(
        &command.script,
        history,
        context.config.general.num_close_matches,
        0.6,
    )
    .is_empty()
}

fn corrections(command: &Command, context: &Context) -> Vec<String> {
    let history = get_valid_history_without_current(command, context);
    get_closest(&command.script, history, 0.6, true)
        .into_iter()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{corrections, matches};
    use crate::test_support::{TestContext, command, context_with};

    fn setup() -> TestContext {
        TestContext {
            history: vec![String::from("ls cat"), String::from("diff x")],
            executables: ["ls", "diff"].map(String::from).to_vec(),
            ..TestContext::default()
        }
    }

    #[test]
    fn matches_commands_from_history() {
        let setup = setup();
        context_with(&setup, |context| {
            assert!(matches(&command("ls cet", ""), context));
            assert!(matches(&command("daff x", ""), context));
        });
    }

    #[test]
    fn ignores_unrelated_commands() {
        let setup = setup();
        context_with(&setup, |context| {
            assert!(!matches(&command("apt-get", ""), context));
            assert!(!matches(&command("nocommand y", ""), context));
        });
    }

    #[test]
    fn returns_the_closest_history_entry() {
        let setup = setup();
        context_with(&setup, |context| {
            assert_eq!(corrections(&command("ls cet", ""), context), vec!["ls cat"]);
            assert_eq!(corrections(&command("daff x", ""), context), vec!["diff x"]);
        });
    }
}
