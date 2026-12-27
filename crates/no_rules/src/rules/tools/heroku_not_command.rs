//! Uses Heroku's suggested subcommand.

use no_core::{Command, Context, RuleDef};

use crate::support::commands::{diagnostic_value, replace_subcommand};
use crate::support::is_app;

/// The rule definition.
pub const RULE: RuleDef =
    RuleDef::new("heroku_not_command", 1000, true, true, matches, corrections);

fn correction(command: &Command) -> Option<String> {
    if !is_app(command, &["heroku"]) {
        return None;
    }
    let output = command.output.as_deref()?;
    let broken = output.lines().find_map(|line| {
        let (prefix, _) = line.split_once(" is not a heroku command.")?;
        prefix.split_whitespace().last()
    })?;
    let (fixed, _) = diagnostic_value(output, "Perhaps you meant ", '?')?;
    replace_subcommand(&command.script, broken, fixed)
}

fn matches(command: &Command, _: &Context) -> bool {
    correction(command).is_some()
}

fn corrections(command: &Command, _: &Context) -> Vec<String> {
    correction(command).into_iter().collect()
}
