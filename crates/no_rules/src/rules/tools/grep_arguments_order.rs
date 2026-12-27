//! Moves the file argument last for `grep`.

use std::path::Path;

use no_core::{Command, Context, RuleDef};

use crate::support::is_app;

/// The rule definition.
pub const RULE: RuleDef = RuleDef::new(
    "grep_arguments_order",
    1000,
    true,
    true,
    matches,
    corrections,
);

fn file_index(parts: &[String], context: &Context) -> Option<usize> {
    parts
        .iter()
        .enumerate()
        .skip(1)
        .find(|(_, part)| !part.starts_with('-') && context.probes.files.exists(Path::new(part)))
        .map(|(index, _)| index)
}

fn matches(command: &Command, context: &Context) -> bool {
    is_app(command, &["grep", "egrep"])
        && command
            .output
            .as_deref()
            .is_some_and(|output| output.contains(": No such file or directory"))
        && file_index(&command.parts, context).is_some()
}

fn corrections(command: &Command, context: &Context) -> Vec<String> {
    let Some(index) = file_index(&command.parts, context) else {
        return Vec::new();
    };
    let mut parts = command.parts.clone();
    let actual_file = parts.remove(index);
    parts.push(actual_file);
    vec![
        parts
            .iter()
            .map(|part| context.shell.quote(part))
            .collect::<Vec<_>>()
            .join(" "),
    ]
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;
    use std::path::PathBuf;

    use super::{corrections, matches};
    use crate::test_support::{TestContext, TestFiles, command, context_with, with_context};

    fn context_with_file() -> TestContext {
        TestContext {
            files: TestFiles {
                files: HashSet::from([PathBuf::from("test.py")]),
                ..TestFiles::default()
            },
            ..TestContext::default()
        }
    }

    #[test]
    fn matches_a_missing_file_argument() {
        context_with(&context_with_file(), |context| {
            assert!(matches(
                &command("grep test.py test", "grep: test: No such file or directory"),
                context
            ));
        });
    }

    #[test]
    fn does_not_match_without_the_file() {
        with_context(|context| {
            assert!(!matches(
                &command("grep test test.py", "grep: test: No such file or directory"),
                context
            ));
            assert!(!matches(&command("cat test.py", ""), context));
        });
    }

    #[test]
    fn moves_the_file_last() {
        context_with(&context_with_file(), |context| {
            assert_eq!(
                corrections(
                    &command("grep test.py test", "grep: test: No such file or directory"),
                    context
                ),
                vec!["grep test test.py".to_string()]
            );
        });
    }
}
