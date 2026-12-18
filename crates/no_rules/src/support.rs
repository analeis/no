use no_core::{Command, Context};

/// Returns true when the first part of the command is one of `apps`.
#[must_use]
pub fn is_app(command: &Command, apps: &[&str]) -> bool {
    command.first_part().is_some_and(|part| {
        let name = part.rsplit(['/', '\\']).next().unwrap_or(part);
        apps.contains(&name)
    })
}

/// Removes a leading `sudo` and reports whether it was there.
#[must_use]
pub fn strip_sudo(command: &Command, context: &Context) -> (Command, bool) {
    match command.script.strip_prefix("sudo ") {
        Some(rest) => {
            let parts = context.shell.split(rest);
            (command.with_script(rest, parts), true)
        }
        None => (command.clone(), false),
    }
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
