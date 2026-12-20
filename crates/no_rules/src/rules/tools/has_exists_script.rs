//! Prefixes an existing script with `./`.

use no_core::{Command, Context, RuleDef};

use crate::support::{restore_sudo, strip_sudo};

/// The rule definition.
pub const RULE: RuleDef = RuleDef::new("has_exists_script", 1000, true, true, matches, corrections);

fn matches(command: &Command, context: &Context) -> bool {
    let (command, _) = strip_sudo(command, context);
    command
        .first_part()
        .is_some_and(|part| std::path::Path::new(part).exists())
        && command
            .output
            .as_deref()
            .is_some_and(|output| output.contains("command not found"))
}

fn corrections(command: &Command, context: &Context) -> Vec<String> {
    let (command, had_sudo) = strip_sudo(command, context);
    restore_sudo(vec![format!("./{}", command.script)], had_sudo)
}

#[cfg(test)]
mod tests {
    use super::{corrections, matches};
    use crate::test_support::{command, with_context};

    #[test]
    fn matches_an_existing_script() {
        with_context(|context| {
            assert!(matches(
                &command("Cargo.toml", "Cargo.toml: command not found"),
                context
            ));
            assert!(!matches(
                &command("missing_script", "missing_script: command not found"),
                context
            ));
            assert!(!matches(&command("Cargo.toml", ""), context));
        });
    }

    #[test]
    fn prepends_the_current_directory() {
        with_context(|context| {
            assert_eq!(
                corrections(&command("Cargo.toml", "command not found"), context),
                vec!["./Cargo.toml"]
            );
        });
    }
}
