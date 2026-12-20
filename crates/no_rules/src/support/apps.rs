//! Checks for the program a command calls.

use no_core::Command;

/// Returns true when the first part of the command is one of `apps`.
#[must_use]
pub fn is_app(command: &Command, apps: &[&str]) -> bool {
    command.first_part().is_some_and(|part| {
        let name = part.rsplit(['/', '\\']).next().unwrap_or(part);
        apps.contains(&name)
    })
}
