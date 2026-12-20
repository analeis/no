/// Quotes a value for a POSIX shell.
#[must_use]
pub fn quote(value: &str) -> String {
    shell_words::quote(value).into_owned()
}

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
                .map(|part| part.replace('\u{0}', "\\ "))
                .collect()
        },
    )
}

#[cfg(test)]
mod tests {
    use super::{quote, split};

    #[test]
    fn quotes_values() {
        assert_eq!(quote("a b"), "'a b'");
        assert_eq!(quote("plain"), "plain");
    }

    #[test]
    fn splits_quoted_arguments() {
        assert_eq!(split("echo 'a b' c"), vec!["echo", "a b", "c"]);
    }

    #[test]
    fn keeps_escaped_spaces() {
        assert_eq!(split("cd a\\ b"), vec!["cd", "a\\ b"]);
    }

    #[test]
    fn falls_back_to_whitespace() {
        assert_eq!(split("echo 'unterminated"), vec!["echo", "'unterminated"]);
    }
}

#[cfg(test)]
mod property_tests {
    use proptest::prelude::*;

    use super::{quote, split};

    proptest! {
        #[test]
        fn split_never_panics(script in ".*") {
            let _ = split(&script);
        }

        #[test]
        fn quoted_parts_round_trip(parts in proptest::collection::vec("[ -~]{0,16}", 0..5)) {
            let script = parts.iter().map(|part| quote(part)).collect::<Vec<_>>().join(" ");
            prop_assert_eq!(split(&script), parts);
        }
    }
}
