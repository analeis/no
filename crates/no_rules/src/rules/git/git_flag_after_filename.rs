//! Moves a flag before the filename.

use std::sync::LazyLock;

use no_core::{Command, Context, RuleDef};
use regex_lite::Regex;

use crate::support::git::git_support;

static BAD_FLAG: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"fatal: bad flag '(.*?)' used after filename").expect("valid pattern")
});
static BAD_OPTION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"fatal: option '(.*?)' must come before non-option arguments")
        .expect("valid pattern")
});

/// The rule definition.
pub const RULE: RuleDef = RuleDef::new(
    "git_flag_after_filename",
    1000,
    true,
    true,
    matches,
    corrections,
);

fn bad_flag(command: &Command) -> Option<&str> {
    let output = command.output.as_deref()?;
    BAD_FLAG
        .captures(output)
        .or_else(|| BAD_OPTION.captures(output))
        .and_then(|captures| captures.get(1))
        .map(|found| found.as_str())
}

fn matches(command: &Command, context: &Context) -> bool {
    let Some(command) = git_support(command, context) else {
        return false;
    };
    bad_flag(&command).is_some()
}

fn corrections(command: &Command, context: &Context) -> Vec<String> {
    let Some(command) = git_support(command, context) else {
        return Vec::new();
    };
    let Some(flag) = bad_flag(&command) else {
        return Vec::new();
    };
    let mut parts = command.parts.clone();
    let Some(flag_index) = parts.iter().position(|part| part == flag) else {
        return Vec::new();
    };
    let Some(filename_index) = (0..flag_index)
        .rev()
        .find(|index| !parts[*index].starts_with('-'))
    else {
        return Vec::new();
    };

    parts.swap(flag_index, filename_index);
    vec![parts.join(" ")]
}

#[cfg(test)]
mod tests {
    use super::{corrections, matches};
    use crate::test_support::{command, with_context};

    #[test]
    fn matches_a_flag_after_a_filename() {
        with_context(|context| {
            assert!(matches(
                &command(
                    "git log foo --stat",
                    "fatal: bad flag '--stat' used after filename"
                ),
                context
            ));
            assert!(matches(
                &command(
                    "git log foo --stat",
                    "fatal: option '--stat' must come before non-option arguments"
                ),
                context
            ));
            assert!(!matches(&command("git log foo", ""), context));
        });
    }

    #[test]
    fn moves_the_flag_before_the_filename() {
        with_context(|context| {
            assert_eq!(
                corrections(
                    &command(
                        "git log foo --stat",
                        "fatal: bad flag '--stat' used after filename"
                    ),
                    context
                ),
                vec!["git log --stat foo"]
            );
        });
    }
}
