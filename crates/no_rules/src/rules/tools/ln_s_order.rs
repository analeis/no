//! Suggests the order of `ln -s` arguments.

use std::path::Path;

use no_core::{Command, Context, RuleDef};

use crate::support::{restore_sudo, strip_sudo};

/// The rule definition.
pub const RULE: RuleDef = RuleDef::new("ln_s_order", 1000, true, true, matches, corrections);

fn is_symbolic_option(part: &str) -> bool {
    matches!(part, "-s" | "--symbolic")
}

fn destination_index(parts: &[String], context: &Context) -> Option<usize> {
    parts
        .iter()
        .enumerate()
        .skip(1)
        .find(|(_, part)| !is_symbolic_option(part) && context.probes.files.exists(Path::new(part)))
        .map(|(index, _)| index)
}

fn matches(command: &Command, context: &Context) -> bool {
    let (command, _) = strip_sudo(command, context);
    let output = command.output.as_deref().unwrap_or_default();
    command.parts.first().is_some_and(|part| part == "ln")
        && command.parts.iter().any(|part| is_symbolic_option(part))
        && output.contains("File exists")
        && destination_index(&command.parts, context).is_some()
}

fn corrections(command: &Command, context: &Context) -> Vec<String> {
    let (command, had_sudo) = strip_sudo(command, context);
    let Some(index) = destination_index(&command.parts, context) else {
        return Vec::new();
    };
    let mut parts = command.parts;
    let destination = parts.remove(index);
    parts.push(destination);
    let script = parts
        .iter()
        .map(|part| context.shell.quote(part))
        .collect::<Vec<_>>()
        .join(" ");
    restore_sudo(vec![script], had_sudo)
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;
    use std::path::PathBuf;

    use super::{corrections, matches};
    use crate::test_support::{TestContext, TestFiles, command, context_with, with_context};

    fn context_with_destination() -> crate::test_support::TestContext {
        TestContext {
            files: TestFiles {
                files: HashSet::from([PathBuf::from("dest")]),
                ..TestFiles::default()
            },
            ..TestContext::default()
        }
    }

    #[test]
    fn matches_a_swapped_symbolic() {
        context_with(&context_with_destination(), |context| {
            assert!(matches(
                &command(
                    "ln -s dest source",
                    "ln: failed to create symbolic link 'source': File exists"
                ),
                context
            ));
            assert!(matches(
                &command(
                    "ln dest -s source",
                    "ln: failed to create symbolic link 'source': File exists"
                ),
                context
            ));
        });
    }

    #[test]
    fn does_not_match_without_the_destination() {
        with_context(|context| {
            assert!(!matches(
                &command(
                    "ln -s dest source",
                    "ln: failed to create symbolic link 'source': File exists"
                ),
                context
            ));
            assert!(!matches(&command("ls -s dest source", ""), context));
        });
    }

    #[test]
    fn reorders_the_arguments() {
        context_with(&context_with_destination(), |context| {
            assert_eq!(
                corrections(
                    &command(
                        "ln -s dest source",
                        "ln: failed to create symbolic link 'source': File exists"
                    ),
                    context
                ),
                vec!["ln -s source dest".to_string()]
            );
        });
    }
}
