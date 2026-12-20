//! A port of the reference fuzzy matching.

use std::collections::HashMap;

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
    use super::{get_close_matches, get_closest, ratio};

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
}
