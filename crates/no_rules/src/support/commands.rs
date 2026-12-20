//! Helpers for rewriting command arguments.

use super::difflib::get_close_matches;

/// Replaces one argument in a command line.
#[must_use]
pub fn replace_argument(script: &str, from: &str, to: &str) -> String {
    let at_end = format!(" {from}");
    if let Some(stripped) = script.strip_suffix(&at_end) {
        return format!("{stripped} {to}");
    }

    let pattern = format!(" {from} ");
    script.replacen(&pattern, &format!(" {to} "), 1)
}

/// Returns the suggestion lines that follow a separator in the output.
#[must_use]
pub fn get_all_matched_commands(output: &str, separators: &[&str]) -> Vec<String> {
    let mut commands = Vec::new();
    let mut should_yield = false;

    for line in output.split('\n') {
        if separators.iter().any(|separator| line.contains(separator)) {
            should_yield = true;
        } else if should_yield && !line.is_empty() {
            commands.push(line.trim().to_string());
        }
    }

    commands
}

/// Replaces an argument with the closest suggestions for it.
#[must_use]
pub fn replace_command(
    script: &str,
    broken: &str,
    matched: &[String],
    limit: usize,
) -> Vec<String> {
    get_close_matches(broken, matched, limit, 0.1)
        .into_iter()
        .map(|new_command| replace_argument(script, broken, new_command.trim()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{get_all_matched_commands, replace_argument};

    #[test]
    fn replaces_one_argument() {
        assert_eq!(replace_argument("git psuh", "psuh", "push"), "git push");
        assert_eq!(
            replace_argument("git psuh origin", "psuh", "push"),
            "git push origin"
        );
        assert_eq!(replace_argument("echo a b a", "a", "x"), "echo a b x");
    }

    #[test]
    fn collects_commands_after_a_separator() {
        let output = "git: 'psuh' is not a git command. See 'git --help'.\n\nThe most similar command is\n\tpush\n";
        assert_eq!(
            get_all_matched_commands(output, &["The most similar command", "Did you mean"]),
            vec!["push"]
        );
    }
}
