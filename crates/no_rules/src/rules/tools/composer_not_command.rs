//! Uses Composer's suggested subcommand.

use no_core::{Command, Context, RuleDef};

use crate::support::commands::{diagnostic_value, replace_subcommand};
use crate::support::is_app;

/// The rule definition.
pub const RULE: RuleDef = RuleDef::new(
    "composer_not_command",
    1000,
    true,
    true,
    matches,
    corrections,
);

fn correction(command: &Command) -> Option<String> {
    if !is_app(command, &["composer"]) {
        return None;
    }
    let output = command.output.as_deref()?;
    if output.contains("Invalid argument ")
        && output.contains(" instead to add packages")
        && output.contains("Use \"composer require ")
    {
        return replace_subcommand(&command.script, "install", "require");
    }
    let (broken, rest) = diagnostic_value(output, "Command \"", '"')?;
    let (_, suggestions) = rest
        .strip_prefix(" is not defined.")?
        .split_once("Did you mean ")?;
    let (_, candidates) = suggestions.split_once('?')?;
    let fixed = candidates.split_whitespace().next()?;
    replace_subcommand(&command.script, broken, fixed)
}

fn matches(command: &Command, _: &Context) -> bool {
    correction(command).is_some()
}

fn corrections(command: &Command, _: &Context) -> Vec<String> {
    correction(command).into_iter().collect()
}
