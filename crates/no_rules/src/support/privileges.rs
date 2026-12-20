//! Helpers for commands that need sudo.

use no_core::{Command, Context};

/// Removes a leading `sudo` and reports whether it was there.
#[must_use]
pub fn strip_sudo(command: &Command, context: &Context) -> (Command, bool) {
    command.script.strip_prefix("sudo ").map_or_else(
        || (command.clone(), false),
        |rest| (command.with_script(rest, context.shell), true),
    )
}

/// Puts `sudo` back in front of every correction.
#[must_use]
pub fn restore_sudo(corrections: Vec<String>, had_sudo: bool) -> Vec<String> {
    if had_sudo {
        corrections
            .into_iter()
            .map(|correction| format!("sudo {correction}"))
            .collect()
    } else {
        corrections
    }
}
