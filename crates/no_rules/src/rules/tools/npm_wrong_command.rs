//! Suggests the correct npm command.

use no_core::{Command, Context, RuleDef};

use crate::support::{get_closest, is_app, replace_argument, restore_sudo, strip_sudo};

/// The rule definition.
pub const RULE: RuleDef = RuleDef::new("npm_wrong_command", 1000, true, true, matches, corrections);

fn wrong_command(parts: &[String]) -> Option<String> {
    parts
        .iter()
        .skip(1)
        .find(|part| !part.starts_with('-'))
        .cloned()
}

fn available_commands(output: &str) -> Vec<String> {
    let mut commands = Vec::new();
    let mut listing = false;
    for line in output.split('\n') {
        if line.starts_with("where <command> is one of:") {
            listing = true;
            continue;
        }
        if listing {
            if line.is_empty() {
                break;
            }
            for command in line.split(", ") {
                let command = command.trim();
                if !command.is_empty() {
                    commands.push(command.to_string());
                }
            }
        }
    }
    commands
}

fn matches(command: &Command, context: &Context) -> bool {
    let (command, _) = strip_sudo(command, context);
    is_app(&command, &["npm"])
        && command
            .output
            .as_deref()
            .is_some_and(|output| output.contains("where <command> is one of:"))
        && wrong_command(&command.parts).is_some()
}

fn corrections(command: &Command, context: &Context) -> Vec<String> {
    let (command, had_sudo) = strip_sudo(command, context);
    let Some(wrong) = wrong_command(&command.parts) else {
        return Vec::new();
    };
    let output = command.output.clone().unwrap_or_default();
    let Some(fixed) = get_closest(&wrong, &available_commands(&output), 0.6, true) else {
        return Vec::new();
    };
    restore_sudo(
        vec![replace_argument(&command.script, &wrong, &fixed)],
        had_sudo,
    )
}

#[cfg(test)]
mod tests {
    use super::{corrections, matches};
    use crate::test_support::{command, with_context};

    const OUTPUT: &str = "\nUsage: npm <command>\n\nwhere <command> is one of:\n    access, install, upgrade\n\nnpm <cmd> -h     quick help on <cmd>\n";

    #[test]
    fn matches_a_wrong_command() {
        with_context(|context| {
            assert!(matches(&command("npm urgrade", OUTPUT), context));
            assert!(!matches(&command("npm", OUTPUT), context));
        });
    }

    #[test]
    fn suggests_the_correct_command() {
        with_context(|context| {
            assert_eq!(
                corrections(&command("npm urgrade", OUTPUT), context),
                vec!["npm upgrade".to_string()]
            );
        });
    }
}
