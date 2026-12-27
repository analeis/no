//! Uses Yarn's suggested alias or subcommand.

use no_core::{Command, Context, RuleDef};

use crate::support::commands::{diagnostic_value, replace_subcommand};
use crate::support::is_app;

/// The rule definition.
pub const RULE: RuleDef = RuleDef::new("yarn_alias", 1000, true, true, matches, corrections);

fn correction(command: &Command) -> Option<String> {
    if !is_app(command, &["yarn"]) {
        return None;
    }
    let output = command.output.as_deref()?;
    if let Some((broken, rest)) = diagnostic_value(output, "Command \"", '"') {
        let (fixed, _) =
            diagnostic_value(rest.strip_prefix(" not found.")?, "Did you mean \"", '"')?;
        return replace_subcommand(&command.script, broken, fixed);
    }
    let (suggestion, _) = diagnostic_value(output, "Did you mean `yarn ", '`')?;
    let fixed = suggestion.split_whitespace().next()?;
    replace_subcommand(&command.script, command.parts.get(1)?, fixed)
}

fn matches(command: &Command, _: &Context) -> bool {
    correction(command).is_some()
}

fn corrections(command: &Command, _: &Context) -> Vec<String> {
    correction(command).into_iter().collect()
}
