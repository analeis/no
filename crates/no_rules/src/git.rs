use std::sync::LazyLock;

use no_core::{Command, Context};
use regex::Regex;

use crate::support::is_app;

static ALIAS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"trace: alias expansion: ([^ ]*) => ([^\n]*)").expect("valid pattern")
});

/// Returns the command for git and hub, with git aliases expanded.
/// Returns `None` when the command is not git or hub.
#[must_use]
pub fn git_support(command: &Command, context: &Context) -> Option<Command> {
    if !is_app(command, &["git", "hub"]) {
        return None;
    }

    let Some(output) = command.output.as_deref() else {
        return Some(command.clone());
    };
    let Some(captures) = ALIAS.captures(output) else {
        return Some(command.clone());
    };
    let (Some(alias), Some(expansion)) = (captures.get(1), captures.get(2)) else {
        return Some(command.clone());
    };

    let expansion = context
        .shell
        .split(expansion.as_str())
        .iter()
        .map(|part| context.shell.quote(part))
        .collect::<Vec<_>>()
        .join(" ");
    let pattern = format!(r"\b{}\b", regex::escape(alias.as_str()));
    let Ok(pattern) = Regex::new(&pattern) else {
        return Some(command.clone());
    };

    let script = pattern
        .replace(&command.script, expansion.as_str())
        .to_string();
    let parts = context.shell.split(&script);
    Some(command.with_script(script, parts))
}

#[cfg(test)]
mod tests {
    use super::git_support;
    use crate::test_support::{command, with_context};

    #[test]
    fn ignores_other_commands() {
        with_context(|context| {
            assert!(git_support(&command("ls", ""), context).is_none());
        });
    }

    #[test]
    fn keeps_git_and_hub_commands() {
        with_context(|context| {
            assert_eq!(
                git_support(&command("git push", ""), context)
                    .unwrap()
                    .script,
                "git push"
            );
            assert_eq!(
                git_support(&command("hub push", ""), context)
                    .unwrap()
                    .script,
                "hub push"
            );
        });
    }

    #[test]
    fn expands_git_aliases() {
        let output = "trace: alias expansion: co => checkout\n";
        with_context(|context| {
            let command = git_support(&command("git co foo", output), context).unwrap();
            assert_eq!(command.script, "git checkout foo");
        });
    }
}
