//! Uses Cargo's suggested subcommand.

use no_core::{Command, Context, RuleDef};

use crate::support::commands::{diagnostic_value, replace_subcommand};
use crate::support::is_app;

/// The rule definition.
pub const RULE: RuleDef = RuleDef::new("cargo_no_command", 1000, true, true, matches, corrections);

fn correction(command: &Command) -> Option<String> {
    if !is_app(command, &["cargo"]) {
        return None;
    }
    let output = command.output.as_deref()?;
    if !(output.contains("No such subcommand") || output.contains("no such subcommand")) {
        return None;
    }
    let (fixed, _) = diagnostic_value(output, "Did you mean `", '`')?;
    let broken = command
        .parts
        .iter()
        .skip(1)
        .find(|part| !part.starts_with(['+', '-']))?;
    replace_subcommand(&command.script, broken, fixed)
}

fn matches(command: &Command, _: &Context) -> bool {
    correction(command).is_some()
}

fn corrections(command: &Command, _: &Context) -> Vec<String> {
    correction(command).into_iter().collect()
}
