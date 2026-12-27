//! Uses Terraform's suggested subcommand.

use no_core::{Command, Context, RuleDef};

use crate::support::commands::{diagnostic_value, replace_subcommand};
use crate::support::is_app;

/// The rule definition.
pub const RULE: RuleDef = RuleDef::new(
    "terraform_no_command",
    1000,
    true,
    true,
    matches,
    corrections,
);

fn correction(command: &Command) -> Option<String> {
    if !is_app(command, &["terraform"]) {
        return None;
    }
    let (broken, rest) = diagnostic_value(
        command.output.as_deref()?,
        "Terraform has no command named \"",
        '"',
    )?;
    let (fixed, _) = diagnostic_value(rest, "Did you mean \"", '"')?;
    replace_subcommand(&command.script, broken, fixed)
}

fn matches(command: &Command, _: &Context) -> bool {
    correction(command).is_some()
}

fn corrections(command: &Command, _: &Context) -> Vec<String> {
    correction(command).into_iter().collect()
}
