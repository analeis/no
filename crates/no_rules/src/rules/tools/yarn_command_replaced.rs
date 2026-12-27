//! Uses the replacement when Yarn reports a renamed subcommand.

use no_core::{Command, Context, RuleDef};

use crate::support::commands::{diagnostic_value, replace_subcommand};
use crate::support::is_app;

/// The rule definition.
pub const RULE: RuleDef = RuleDef::new(
    "yarn_command_replaced",
    1000,
    true,
    true,
    matches,
    corrections,
);

fn correction(command: &Command) -> Option<String> {
    if !is_app(command, &["yarn"]) {
        return None;
    }
    let (broken, rest) = diagnostic_value(command.output.as_deref()?, "error `", '`')?;
    let (fixed, _) = rest
        .strip_prefix(" has been replaced with `")?
        .split_once('`')?;
    replace_subcommand(&command.script, broken, fixed)
}

fn matches(command: &Command, _: &Context) -> bool {
    correction(command).is_some()
}

fn corrections(command: &Command, _: &Context) -> Vec<String> {
    correction(command).into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::correction;
    use crate::test_support::command;

    #[test]
    fn keeps_the_original_arguments_after_replacing_the_subcommand() {
        let output = "error `install` has been replaced with `add` to add new dependencies. Run \"yarn add wrong\" instead.";
        assert_eq!(
            correction(&command("yarn 'install' \"my package\" install", output)).as_deref(),
            Some("yarn add \"my package\" install")
        );
    }
}
