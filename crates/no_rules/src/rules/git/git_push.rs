//! Sets the upstream when `git push` has none.

use std::sync::LazyLock;

use no_core::{Command, Context, RuleDef};
use regex_lite::Regex;

use crate::support::git::git_support;
use crate::support::replace_argument;

static UPSTREAM: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"git push (.*)").expect("valid pattern"));

/// The rule definition.
pub const RULE: RuleDef = RuleDef::new("git_push", 1000, true, true, matches, corrections);

fn matches(command: &Command, context: &Context) -> bool {
    let Some(command) = git_support(command, context) else {
        return false;
    };
    command.parts.iter().any(|part| part == "push")
        && command
            .output
            .as_deref()
            .is_some_and(|output| output.contains("git push --set-upstream"))
}

fn corrections(command: &Command, context: &Context) -> Vec<String> {
    let Some(command) = git_support(command, context) else {
        return Vec::new();
    };
    let mut parts = command.parts.clone();

    let upstream = parts
        .iter()
        .position(|part| part == "--set-upstream")
        .or_else(|| parts.iter().position(|part| part == "-u"));

    if let Some(index) = upstream {
        parts.remove(index);
        if parts.len() > index {
            parts.remove(index);
        }
    } else {
        let push = parts.iter().position(|part| part == "push").unwrap_or(0) + 1;
        while parts.len() > push && !parts[parts.len() - 1].starts_with('-') {
            parts.pop();
        }
    }

    let output = command.output.as_deref().unwrap_or_default();
    let arguments = UPSTREAM
        .captures_iter(output)
        .filter_map(|captures| captures.get(1))
        .last()
        .map(|arguments| arguments.as_str().replace('\'', "\\'"))
        .unwrap_or_default()
        .trim()
        .to_string();

    vec![replace_argument(
        &parts.join(" "),
        "push",
        &format!("push {arguments}"),
    )]
}

#[cfg(test)]
mod tests {
    use super::{corrections, matches};
    use crate::test_support::{command, with_context};

    fn output(branch: &str) -> String {
        if branch.is_empty() {
            String::new()
        } else {
            format!(
                "fatal: The current branch {branch} has no upstream branch.\n\
                 To push the current branch and set the remote as upstream, use\n\n    \
                 git push --set-upstream origin {branch}\n\n"
            )
        }
    }

    #[test]
    fn matches_a_missing_upstream() {
        with_context(|context| {
            assert!(matches(&command("git push", &output("master")), context));
            assert!(matches(
                &command("git push origin", &output("master")),
                context
            ));
        });
    }

    #[test]
    fn ignores_other_output() {
        let bitbucket = "Total 0 (delta 0), reused 0 (delta 0)\nremote:\nremote: Create pull request for feature/set-upstream:\n";
        with_context(|context| {
            assert!(!matches(&command("git push origin", bitbucket), context));
            assert!(!matches(&command("git push master", ""), context));
            assert!(!matches(&command("ls", &output("master")), context));
        });
    }

    #[test]
    fn sets_the_upstream() {
        with_context(|context| {
            for (script, expected) in [
                ("git push", "git push --set-upstream origin master"),
                ("git push master", "git push --set-upstream origin master"),
                ("git push -u", "git push --set-upstream origin master"),
                (
                    "git push -u origin",
                    "git push --set-upstream origin master",
                ),
                ("git push origin", "git push --set-upstream origin master"),
                (
                    "git push --set-upstream origin",
                    "git push --set-upstream origin master",
                ),
                (
                    "git push --quiet",
                    "git push --set-upstream origin master --quiet",
                ),
                (
                    "git push --quiet origin",
                    "git push --set-upstream origin master --quiet",
                ),
                (
                    "git -c test=test push --quiet origin",
                    "git -c test=test push --set-upstream origin master --quiet",
                ),
                (
                    "git push --force",
                    "git push --set-upstream origin master --force",
                ),
                (
                    "git push --force-with-lease",
                    "git push --set-upstream origin master --force-with-lease",
                ),
            ] {
                assert_eq!(
                    corrections(&command(script, &output("master")), context),
                    vec![expected],
                    "{script}"
                );
            }
        });
    }

    #[test]
    fn escapes_single_quotes_in_the_branch() {
        with_context(|context| {
            assert_eq!(
                corrections(&command("git push", &output("test's")), context),
                vec!["git push --set-upstream origin test\\'s"]
            );
        });
    }
}
