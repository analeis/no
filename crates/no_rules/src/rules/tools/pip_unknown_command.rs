//! Uses pip's suggested subcommand.

use no_core::{Command, Context, RuleDef};

use crate::support::commands::{diagnostic_value, replace_subcommand};
use crate::support::{is_app, restore_sudo, strip_sudo};

/// The rule definition.
pub const RULE: RuleDef = RuleDef::new(
    "pip_unknown_command",
    1000,
    true,
    true,
    matches,
    corrections,
);

fn correction(command: &Command) -> Option<String> {
    if !is_app(command, &["pip", "pip2", "pip3"]) {
        return None;
    }
    let (broken, rest) = diagnostic_value(command.output.as_deref()?, "unknown command \"", '"')?;
    let (fixed, _) = diagnostic_value(rest, "maybe you meant \"", '"')?;
    replace_subcommand(&command.script, broken, fixed)
}

fn matches(command: &Command, context: &Context) -> bool {
    correction(&strip_sudo(command, context).0).is_some()
}

fn corrections(command: &Command, context: &Context) -> Vec<String> {
    let (command, had_sudo) = strip_sudo(command, context);
    restore_sudo(correction(&command).into_iter().collect(), had_sudo)
}
