//! Adds `git clone` to a pasted repository URL.

use no_core::{Command, Context, RuleDef};

/// The rule definition.
pub const RULE: RuleDef = RuleDef::new("git_clone_missing", 1000, true, true, matches, corrections);

fn matches(command: &Command, context: &Context) -> bool {
    if command.parts.len() != 1 {
        return false;
    }
    let part = &command.parts[0];
    if context.probes.resolver.resolves(part) {
        return false;
    }

    let output = command.output.as_deref().unwrap_or_default();
    if !(output.contains("No such file or directory")
        || output.contains("not found")
        || output.contains("is not recognised as"))
    {
        return false;
    }

    let (scheme, netloc) = parse_url(&command.script);
    if netloc.is_empty() && scheme != "ssh" {
        return false;
    }
    if scheme == "ssh" && !(command.script.contains('@') && command.script.contains(':')) {
        return false;
    }

    matches!(scheme, "http" | "https" | "ssh")
}

fn parse_url(script: &str) -> (&str, &str) {
    match script.split_once("://") {
        Some((scheme, rest)) => (scheme, rest.split('/').next().unwrap_or("")),
        None => ("ssh", ""),
    }
}

fn corrections(command: &Command, _: &Context) -> Vec<String> {
    vec![format!("git clone {}", command.script)]
}

#[cfg(test)]
mod tests {
    use super::{corrections, matches};
    use crate::test_support::{TestContext, command, context_with};

    fn setup() -> TestContext {
        TestContext {
            executables: ["git", "ls"].map(String::from).to_vec(),
            ..TestContext::default()
        }
    }

    #[test]
    fn matches_a_pasted_url() {
        let setup = setup();
        context_with(&setup, |context| {
            for script in [
                "https://github.com/nvbn/thefuck.git",
                "http://example.com/repo",
                "ssh://git@example.com/repo",
                "git@github.com:nvbn/thefuck.git",
            ] {
                assert!(
                    matches(&command(script, "bash: No such file or directory"), context),
                    "{script}"
                );
            }
        });
    }

    #[test]
    fn ignores_other_input() {
        let setup = setup();
        context_with(&setup, |context| {
            assert!(!matches(&command("ls foo", "not found"), context));
            assert!(!matches(&command("github.com/foo", "not found"), context));
            assert!(!matches(
                &command("https://github.com/x", "some other error"),
                context
            ));
            assert!(!matches(&command("git status", "not found"), context));
        });
    }

    #[test]
    fn clones_the_url() {
        let setup = setup();
        context_with(&setup, |context| {
            assert_eq!(
                corrections(&command("https://github.com/x", ""), context),
                vec!["git clone https://github.com/x"]
            );
        });
    }
}
