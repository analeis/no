//! Suggests similar tsuru commands.

use no_core::{Command, Context, RuleDef};

use crate::support::{get_all_matched_commands, is_app, replace_command};

/// The rule definition.
pub const RULE: RuleDef = RuleDef::new("tsuru_not_command", 1000, true, true, matches, corrections);

fn broken_command(output: &str) -> Option<&str> {
    let start = output.find("tsuru: \"")? + "tsuru: \"".len();
    let tail = output[start..].find("\" is not a tsuru command")?;
    Some(&output[start..start + tail])
}

fn matches(command: &Command, _: &Context) -> bool {
    is_app(command, &["tsuru"])
        && command.output.as_deref().is_some_and(|output| {
            output.contains(" is not a tsuru command. See \"tsuru help\".")
                && output.contains("\nDid you mean?\n\t")
        })
}

fn corrections(command: &Command, context: &Context) -> Vec<String> {
    let Some(output) = command.output.as_deref() else {
        return Vec::new();
    };
    let Some(broken) = broken_command(output) else {
        return Vec::new();
    };
    let matched = get_all_matched_commands(output, &["Did you mean"]);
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

    const OUTPUT: &str = "tsuru: \"log\" is not a tsuru command. See \"tsuru help\".\n\nDid you mean?\n\tapp-log\n\tlogin\n\tlogout\n";

    #[test]
    fn matches_a_wrong_tsuru_command() {
        with_context(|context| {
            assert!(matches(&command("tsuru log", OUTPUT), context));
            assert!(!matches(
                &command("tsuru version", "tsuru version 0.16.0."),
                context
            ));
        });
    }

    #[test]
    fn suggests_the_similar_commands() {
        with_context(|context| {
            assert_eq!(
                corrections(&command("tsuru log", OUTPUT), context),
                vec![
                    "tsuru login".to_string(),
                    "tsuru logout".to_string(),
                    "tsuru app-log".to_string()
                ]
            );
        });
    }
}
