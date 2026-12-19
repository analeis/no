use std::sync::LazyLock;

use no_core::{Command, Context};
use regex_lite::Regex;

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
    let Some(script) = replace_alias(&command.script, alias.as_str(), &expansion) else {
        return Some(command.clone());
    };
    let parts = context.shell.split(&script);
    Some(command.with_script(script, parts))
}

fn is_word(character: char) -> bool {
    character.is_alphanumeric() || character == '_'
}

fn has_boundary(script: &str, start: usize, end: usize) -> bool {
    script[..start]
        .chars()
        .next_back()
        .is_none_or(|c| !is_word(c))
        && script[end..].chars().next().is_none_or(|c| !is_word(c))
}

/// Replaces every whole word occurrence of `alias` with `expansion`.
fn replace_alias(script: &str, alias: &str, expansion: &str) -> Option<String> {
    let mut result = String::with_capacity(script.len());
    let mut search = 0;
    let mut replaced = false;

    while let Some(found) = script[search..].find(alias) {
        let start = search + found;
        let end = start + alias.len();
        if has_boundary(script, start, end) {
            result.push_str(&script[search..start]);
            result.push_str(expansion);
            replaced = true;
        } else {
            result.push_str(&script[search..end]);
        }
        search = end;
    }

    result.push_str(&script[search..]);
    replaced.then_some(result)
}

#[cfg(test)]
mod tests {
    use super::{git_support, replace_alias};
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

    #[test]
    fn replaces_only_whole_words() {
        assert_eq!(
            replace_alias("git co foo", "co", "checkout"),
            Some(String::from("git checkout foo"))
        );
        assert_eq!(replace_alias("co co", "co", "x"), Some(String::from("x x")));
        assert_eq!(replace_alias("git commit foo", "co", "checkout"), None);
    }
}
