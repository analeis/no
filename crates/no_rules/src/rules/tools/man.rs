//! Suggests manual page sections for `man`.

use no_core::{Command, Context, RuleDef};

use crate::support::is_app;

/// The rule definition.
pub const RULE: RuleDef = RuleDef::new("man", 1000, true, true, matches, corrections);

fn matches(command: &Command, _: &Context) -> bool {
    is_app(command, &["man"]) && command.parts.len() > 1
}

fn corrections(command: &Command, context: &Context) -> Vec<String> {
    let Some((program, arguments)) = command.parts.split_first() else {
        return Vec::new();
    };
    let Some(topic) = arguments.last() else {
        return Vec::new();
    };
    let section_index = usize::from(arguments.first().is_some_and(|arg| arg == "-s"));
    if let Some(section) = arguments
        .get(section_index)
        .filter(|_| arguments.len() > section_index + 1)
    {
        let replacement = match section.as_str() {
            "2" => Some("3"),
            "3" => Some("2"),
            "-s2" => Some("-s3"),
            "-s3" => Some("-s2"),
            _ => None,
        };
        if let Some(replacement) = replacement {
            let mut parts = command.parts.clone();
            parts[section_index + 1] = replacement.to_string();
            return vec![
                parts
                    .iter()
                    .map(|part| context.shell.quote(part))
                    .collect::<Vec<_>>()
                    .join(" "),
            ];
        }
    }

    let help_command = format!("{} --help", context.shell.quote(topic));
    if command
        .output
        .as_deref()
        .is_some_and(|output| output.trim() == format!("No manual entry for {topic}"))
    {
        return vec![help_command];
    }
    let program = context.shell.quote(program);
    let arguments = arguments
        .iter()
        .map(|arg| context.shell.quote(arg))
        .collect::<Vec<_>>()
        .join(" ");
    vec![
        format!("{program} 3 {arguments}"),
        format!("{program} 2 {arguments}"),
        help_command,
    ]
}

#[cfg(test)]
mod tests {
    use super::{corrections, matches};
    use crate::test_support::{command, with_context};

    #[test]
    fn matches_a_manual_command_with_an_argument() {
        with_context(|context| {
            for script in ["man read", "man 2 read", "man 3 read", "man -s2 read"] {
                assert!(matches(&command(script, ""), context), "{script}");
            }
            assert!(!matches(&command("man", ""), context));
        });
    }

    #[test]
    fn swaps_the_section_numbers() {
        with_context(|context| {
            assert_eq!(
                corrections(&command("man 3 read", ""), context),
                vec!["man 2 read".to_string()]
            );
            assert_eq!(
                corrections(&command("man -s2 read", ""), context),
                vec!["man -s3 read".to_string()]
            );
        });
    }

    #[test]
    fn suggests_the_sections_and_help() {
        with_context(|context| {
            assert_eq!(
                corrections(&command("man read", ""), context),
                vec![
                    "man 3 read".to_string(),
                    "man 2 read".to_string(),
                    "read --help".to_string()
                ]
            );
            assert_eq!(
                corrections(
                    &command("man missing", "No manual entry for missing\n"),
                    context
                ),
                vec!["missing --help".to_string()]
            );
        });
    }
}
