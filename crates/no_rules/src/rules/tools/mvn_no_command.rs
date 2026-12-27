//! Suggests common Maven goals when none were supplied.

use no_core::{Command, Context, RuleDef};

use crate::support::is_app;

/// The rule definition.
pub const RULE: RuleDef = RuleDef::new("mvn_no_command", 1000, true, true, matches, corrections);

fn matches(command: &Command, _: &Context) -> bool {
    is_app(command, &["mvn", "mvn.cmd"])
        && command
            .output
            .as_deref()
            .is_some_and(|output| output.contains("No goals have been specified for this build"))
}

fn corrections(command: &Command, _: &Context) -> Vec<String> {
    ["clean package", "clean install"]
        .map(|goals| format!("{} {goals}", command.script.trim_end()))
        .into()
}
