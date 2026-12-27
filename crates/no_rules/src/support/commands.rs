//! Helpers for rewriting command arguments.

use super::difflib::get_close_matches;

/// Reads a delimited value following a diagnostic marker and returns the remaining text.
pub(crate) fn diagnostic_value<'a>(
    output: &'a str,
    marker: &str,
    delimiter: char,
) -> Option<(&'a str, &'a str)> {
    output.split_once(marker)?.1.split_once(delimiter)
}

/// Rewrites the subcommand while retaining the original arguments and their quoting.
pub(crate) fn replace_subcommand(script: &str, broken: &str, fixed: &str) -> Option<String> {
    if fixed.is_empty()
        || fixed == broken
        || !fixed
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | ':'))
    {
        return None;
    }
    let (_, tail) = script.trim_start().split_once(char::is_whitespace)?;
    let tail = tail.trim_start();
    let prefix = &script[..script.len() - tail.len()];
    for spelling in [
        broken.to_string(),
        format!("'{broken}'"),
        format!("\"{broken}\""),
    ] {
        if let Some(rest) = tail.strip_prefix(&spelling)
            && (rest.is_empty() || rest.starts_with(char::is_whitespace))
        {
            return Some(format!("{prefix}{fixed}{rest}"));
        }
    }
    let corrected = replace_argument(script, broken, fixed);
    (corrected != script).then_some(corrected)
}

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
