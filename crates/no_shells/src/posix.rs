/// Splits a command with POSIX shell quoting rules, keeping escaped spaces
/// inside a single argument.
#[must_use]
pub fn split(script: &str) -> Vec<String> {
    let prepared = script.replace("\\ ", "\u{0}");
    shell_words::split(&prepared).map_or_else(
        |_| script.split_whitespace().map(String::from).collect(),
        |parts| {
            parts
                .into_iter()
                .map(|part| part.replace('\u{0}', " "))
                .collect()
        },
    )
}

#[cfg(test)]
mod tests {
    use super::split;

    #[test]
    fn splits_quoted_arguments() {
        assert_eq!(split("echo 'a b' c"), vec!["echo", "a b", "c"]);
    }

    #[test]
    fn keeps_escaped_spaces() {
        assert_eq!(split("cd a\\ b"), vec!["cd", "a b"]);
    }

    #[test]
    fn falls_back_to_whitespace() {
        assert_eq!(split("echo 'unterminated"), vec!["echo", "'unterminated"]);
    }
}
