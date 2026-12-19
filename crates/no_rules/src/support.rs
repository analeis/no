use std::collections::HashMap;

use std::path::PathBuf;

use no_core::{Command, Context};

/// Expands a leading `~` with the user's home directory.
#[must_use]
pub fn expanduser(path: &str) -> PathBuf {
    if let Some(rest) = path.strip_prefix('~') {
        if let Some(home) = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")) {
            return PathBuf::from(home).join(rest.trim_start_matches(['/', '\\']));
        }
    }
    PathBuf::from(path)
}

/// Returns true when the first part of the command is one of `apps`.
#[must_use]
pub fn is_app(command: &Command, apps: &[&str]) -> bool {
    command.first_part().is_some_and(|part| {
        let name = part.rsplit(['/', '\\']).next().unwrap_or(part);
        apps.contains(&name)
    })
}

/// Removes a leading `sudo` and reports whether it was there.
#[must_use]
pub fn strip_sudo(command: &Command, context: &Context) -> (Command, bool) {
    match command.script.strip_prefix("sudo ") {
        Some(rest) => {
            let parts = context.shell.split(rest);
            (command.with_script(rest, parts), true)
        }
        None => (command.clone(), false),
    }
}

/// Puts `sudo` back in front of every correction.
#[must_use]
pub fn restore_sudo(corrections: Vec<String>, had_sudo: bool) -> Vec<String> {
    if had_sudo {
        corrections
            .into_iter()
            .map(|correction| format!("sudo {correction}"))
            .collect()
    } else {
        corrections
    }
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

/// Returns the closest matches for `word`, best first.
#[must_use]
pub fn get_close_matches(
    word: &str,
    possibilities: &[String],
    limit: usize,
    cutoff: f64,
) -> Vec<String> {
    let mut scored: Vec<(f64, &str)> = possibilities
        .iter()
        .filter_map(|possibility| {
            let score = ratio(possibility, word);
            (score >= cutoff).then_some((score, possibility.as_str()))
        })
        .collect();

    // The reference breaks ties by the possibility itself, descending.
    scored.sort_by(|left, right| right.0.total_cmp(&left.0).then_with(|| right.1.cmp(left.1)));
    scored
        .into_iter()
        .take(limit)
        .map(|(_, possibility)| possibility.to_string())
        .collect()
}

/// Returns the closest match, or the first possibility when asked.
#[must_use]
pub fn get_closest(
    word: &str,
    possibilities: &[String],
    cutoff: f64,
    fallback_to_first: bool,
) -> Option<String> {
    match get_close_matches(word, possibilities, 1, cutoff)
        .into_iter()
        .next()
    {
        Some(closest) => Some(closest),
        None if fallback_to_first => possibilities.first().cloned(),
        None => None,
    }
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

/// Every command name the shell can run: executables plus aliases.
#[must_use]
pub fn get_all_executables(context: &Context) -> Vec<String> {
    let mut executables: Vec<String> = context.resolver.executables().to_vec();
    executables.extend(context.aliases.keys().cloned());
    executables
}

/// History lines that are worth reusing for a correction.
#[must_use]
pub fn get_valid_history_without_current(command: &Command, context: &Context) -> Vec<String> {
    let alias = std::env::var("NO_ALIAS").unwrap_or_else(|_| String::from("no"));
    let executables = get_all_executables(context);
    let builtins = context.shell.builtins();
    let history = context.history.lines();

    let mut valid = Vec::new();
    let mut previous: Option<&str> = None;
    for line in history {
        if let Some(previous) = previous {
            if line != &alias {
                valid.push(previous.to_string());
            }
        }
        previous = Some(line);
    }
    if let Some(last) = previous {
        valid.push(last.to_string());
    }

    valid
        .into_iter()
        .filter(|line| {
            !line.starts_with(&alias)
                && line != &command.script
                && line.split(' ').next().is_some_and(|first| {
                    executables.iter().any(|executable| executable == first)
                        || builtins.contains(&first)
                })
        })
        .collect()
}

/// Ratio used by the reference `difflib.SequenceMatcher`, without its
/// autojunk heuristic. Both return the same value for sequences shorter than
/// 200 elements.
#[must_use]
// Command lengths are far below the exact integer range of f64.
#[allow(clippy::cast_precision_loss)]
pub fn ratio(left: &str, right: &str) -> f64 {
    let left: Vec<char> = left.chars().collect();
    let right: Vec<char> = right.chars().collect();
    let total = left.len() + right.len();
    if total == 0 {
        return 1.0;
    }

    let matched: usize = matching_blocks(&left, &right)
        .into_iter()
        .map(|(_, _, size)| size)
        .sum();
    2.0 * matched as f64 / total as f64
}

fn matching_blocks(left: &[char], right: &[char]) -> Vec<(usize, usize, usize)> {
    let mut queue = vec![(0, left.len(), 0, right.len())];
    let mut blocks = Vec::new();

    while let Some((left_low, left_high, right_low, right_high)) = queue.pop() {
        let (index, other, size) =
            find_longest_match(left, right, left_low, left_high, right_low, right_high);
        if size > 0 {
            blocks.push((index, other, size));
            if left_low < index && right_low < other {
                queue.push((left_low, index, right_low, other));
            }
            if index + size < left_high && other + size < right_high {
                queue.push((index + size, left_high, other + size, right_high));
            }
        }
    }

    blocks.sort_unstable();
    blocks
}

fn find_longest_match(
    left: &[char],
    right: &[char],
    left_low: usize,
    left_high: usize,
    right_low: usize,
    right_high: usize,
) -> (usize, usize, usize) {
    let mut right_index: HashMap<char, Vec<usize>> = HashMap::new();
    for (offset, character) in right[right_low..right_high].iter().enumerate() {
        right_index
            .entry(*character)
            .or_default()
            .push(right_low + offset);
    }

    let mut best = (left_low, right_low, 0);
    let mut previous: HashMap<usize, usize> = HashMap::new();
    for (offset, character) in left[left_low..left_high].iter().enumerate() {
        let index = left_low + offset;
        let mut current = HashMap::new();
        if let Some(positions) = right_index.get(character) {
            for &position in positions {
                let length = position
                    .checked_sub(1)
                    .and_then(|previous_position| previous.get(&previous_position))
                    .copied()
                    .unwrap_or(0)
                    + 1;
                current.insert(position, length);
                if length > best.2 {
                    best = (index + 1 - length, position + 1 - length, length);
                }
            }
        }
        previous = current;
    }

    while best.0 > left_low && best.1 > right_low && left[best.0 - 1] == right[best.1 - 1] {
        best = (best.0 - 1, best.1 - 1, best.2 + 1);
    }
    while best.0 + best.2 < left_high
        && best.1 + best.2 < right_high
        && left[best.0 + best.2] == right[best.1 + best.2]
    {
        best.2 += 1;
    }

    best
}

#[cfg(test)]
mod tests {
    use super::{
        get_all_matched_commands, get_close_matches, get_closest, ratio, replace_argument,
    };

    fn possibilities(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| (*value).to_string()).collect()
    }

    #[test]
    fn ratios_match_the_reference() {
        assert!((ratio("from", "form") - 0.75).abs() < 1e-9);
        assert!((ratio("ls", "sl") - 0.5).abs() < 1e-9);
        assert!((ratio("git psuh", "git push") - 0.875).abs() < 1e-9);
        assert!(ratio("abc", "xyz").abs() < 1e-9);
        assert!((ratio("", "") - 1.0).abs() < 1e-9);
    }

    #[test]
    fn close_matches_match_the_reference() {
        assert_eq!(
            get_close_matches("sl", &possibilities(&["ls", "sudo", "sl", "ssh"]), 3, 0.6),
            vec!["sl"]
        );
        assert_eq!(
            get_close_matches("psuh", &possibilities(&["push", "pull", "fetch"]), 3, 0.6),
            vec!["push"]
        );
        assert_eq!(
            get_close_matches(
                "masters",
                &possibilities(&["master", "main", "origin/master"]),
                3,
                0.6
            ),
            vec!["master", "origin/master"]
        );
        assert_eq!(
            get_close_matches(
                "st",
                &possibilities(&["status", "reset", "stage", "stash", "stats"]),
                3,
                0.1
            ),
            vec!["stats", "stash", "stage"]
        );
    }

    #[test]
    fn closest_falls_back_to_the_first() {
        assert_eq!(
            get_closest("zzz", &possibilities(&["alpha", "beta"]), 0.6, true),
            Some(String::from("alpha"))
        );
        assert_eq!(
            get_closest("zzz", &possibilities(&["alpha", "beta"]), 0.6, false),
            None
        );
    }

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
