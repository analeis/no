//! Uses `apt-cache search` instead of `apt-get search`.

use std::sync::LazyLock;

use no_core::{Command, Context, RuleDef};
use regex_lite::Regex;

use crate::support::is_app;

static APT_GET: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^apt-get").expect("valid pattern"));

/// The rule definition.
pub const RULE: RuleDef = RuleDef::new("apt_get_search", 1000, true, true, matches, corrections);

fn matches(command: &Command, _: &Context) -> bool {
    is_app(command, &["apt-get"]) && command.script.starts_with("apt-get search")
}

fn corrections(command: &Command, _: &Context) -> Vec<String> {
    vec![APT_GET.replace(&command.script, "apt-cache").to_string()]
}

#[cfg(test)]
mod tests {
    use super::{corrections, matches};
    use crate::test_support::{command, with_context};

    #[test]
    fn matches_apt_get_search() {
        with_context(|context| {
            assert!(matches(&command("apt-get search foo", ""), context));
        });
    }

    #[test]
    fn ignores_other_commands() {
        with_context(|context| {
            for script in [
                "apt-cache search foo",
                "aptitude search foo",
                "apt search foo",
                "apt-get install foo",
                "apt-get source foo",
                "apt-get clean",
                "apt-get remove",
                "apt-get update",
            ] {
                assert!(!matches(&command(script, ""), context), "{script}");
            }
        });
    }

    #[test]
    fn uses_apt_cache() {
        with_context(|context| {
            assert_eq!(
                corrections(&command("apt-get search foo", ""), context),
                vec!["apt-cache search foo"]
            );
        });
    }
}
