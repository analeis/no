//! Suggests the supported omnienv commands.

use no_core::{Command, Context, RuleDef};

use crate::support::{is_app, replace_argument, replace_command};

/// The rule definition.
pub const RULE: RuleDef = RuleDef::new(
    "omnienv_no_such_command",
    1000,
    true,
    true,
    matches,
    corrections,
);

const SUPPORTED_APPS: &[&str] = &["goenv", "nodenv", "pyenv", "rbenv"];

const COMMON_TYPOS: &[(&str, &[&str])] = &[
    ("list", &["versions", "install --list"]),
    ("remove", &["uninstall"]),
];

const CORE_COMMANDS: &str = "commands completions exec global help hooks init local prefix rehash root shell shims version version-file version-name version-origin versions whence which";

fn broken_command(output: &str) -> Option<&str> {
    let (_, tail) = output.split_once("env: no such command ")?;
    let tail = tail.strip_prefix(['\'', '`'])?;
    let (name, _) = tail.split_once(['\'', '`'])?;
    Some(name)
}

fn matches(command: &Command, _: &Context) -> bool {
    is_app(command, SUPPORTED_APPS)
        && command.parts.len() > 1
        && command.output.as_deref().and_then(broken_command).is_some()
}

fn corrections(command: &Command, context: &Context) -> Vec<String> {
    let Some(output) = command.output.as_deref() else {
        return Vec::new();
    };
    let Some(broken) = broken_command(output) else {
        return Vec::new();
    };
    let mut corrections = Vec::new();
    for (typo, replacements) in COMMON_TYPOS {
        if *typo == broken {
            corrections.extend(
                replacements
                    .iter()
                    .map(|replacement| replace_argument(&command.script, broken, replacement)),
            );
        }
    }
    let mut candidates: Vec<_> = CORE_COMMANDS.split_whitespace().map(String::from).collect();
    if is_app(command, &["goenv", "pyenv", "rbenv"]) {
        candidates.extend(["install".to_string(), "uninstall".to_string()]);
    }
    let fuzzy = replace_command(
        &command.script,
        broken,
        &candidates,
        context.config.general.num_close_matches,
    );
    for suggestion in fuzzy {
        if !corrections.contains(&suggestion) {
            corrections.push(suggestion);
        }
    }
    corrections
}

#[cfg(test)]
mod tests {
    use super::{corrections, matches};
    use crate::test_support::{command, with_context};

    #[test]
    fn matches_a_missing_command() {
        with_context(|context| {
            assert!(matches(
                &command("pyenv list", "pyenv: no such command `list`"),
                context
            ));
            assert!(!matches(&command("pyenv global", "system"), context));
        });
    }

    #[test]
    fn suggests_the_common_typos() {
        with_context(|context| {
            let suggestions = corrections(
                &command("pyenv list", "pyenv: no such command `list'"),
                context,
            );
            assert_eq!(
                &suggestions[..2],
                ["pyenv versions", "pyenv install --list"]
            );
            let suggestions = corrections(
                &command("pyenv intall 3.8.0", "pyenv: no such command `intall'"),
                context,
            );
            assert_eq!(
                suggestions.first().map(String::as_str),
                Some("pyenv install 3.8.0")
            );
        });
    }
}
