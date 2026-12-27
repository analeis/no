//! Opens URL's in the default web browser.

use no_core::{Command, Context, RuleDef};

use crate::support::is_app;

/// The rule definition.
pub const RULE: RuleDef = RuleDef::new("open", 1000, true, true, matches, corrections);

fn is_url(script: &str) -> bool {
    [
        ".com", ".edu", ".info", ".io", ".ly", ".me", ".net", ".org", ".se", "www.",
    ]
    .iter()
    .any(|marker| script.contains(marker))
}

fn is_missing_file(command: &Command) -> bool {
    command.output.as_deref().is_some_and(|output| {
        let output = output.trim();
        output.starts_with("The file ") && output.ends_with(" does not exist.")
    })
}

fn matches(command: &Command, _: &Context) -> bool {
    is_app(command, &["open", "xdg-open", "gnome-open", "kde-open"])
        && (is_url(&command.script) || is_missing_file(command))
}

fn corrections(command: &Command, context: &Context) -> Vec<String> {
    if is_url(&command.script) {
        vec![command.script.replace("open ", "open http://")]
    } else if is_missing_file(command) {
        let Some(arg) = command.script.split_once(' ').map(|(_, rest)| rest) else {
            return Vec::new();
        };
        ["touch", "mkdir"]
            .into_iter()
            .map(|option| {
                context
                    .shell
                    .and(&format!("{option} {arg}"), &command.script)
            })
            .collect()
    } else {
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use super::{corrections, matches};
    use crate::test_support::{command, with_context};

    #[test]
    fn matches_a_missing_file() {
        with_context(|context| {
            assert!(matches(
                &command("open foo.com", "The file foo.com does not exist.\n"),
                context
            ));
            assert!(matches(
                &command("open nonest", "The file nonest does not exist.\n"),
                context
            ));
        });
    }

    #[test]
    fn matches_an_url_argument() {
        with_context(|context| {
            assert!(matches(&command("open foo.io", ""), context));
            assert!(matches(&command("xdg-open foo.io", ""), context));
            assert!(!matches(&command("ls foo.io", ""), context));
        });
    }

    #[test]
    fn corrects_an_url_argument() {
        with_context(|context| {
            assert_eq!(
                corrections(&command("open foo.io", ""), context),
                vec!["open http://foo.io".to_string()]
            );
            assert_eq!(
                corrections(&command("xdg-open foo.io", ""), context),
                vec!["xdg-open http://foo.io".to_string()]
            );
        });
    }

    #[test]
    fn creates_the_file_first() {
        with_context(|context| {
            assert_eq!(
                corrections(
                    &command("open nonest", "The file nonest does not exist.\n"),
                    context
                ),
                vec![
                    "touch nonest && open nonest".to_string(),
                    "mkdir nonest && open nonest".to_string()
                ]
            );
        });
    }
}
