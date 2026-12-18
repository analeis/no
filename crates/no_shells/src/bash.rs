use crate::shell::Shell;
use crate::template::render;

const INIT: &str = include_str!("../templates/bash/init.sh");
const INLINE: &str = include_str!("../templates/bash/inline.sh");

pub struct Bash;

impl Shell for Bash {
    fn name(&self) -> &'static str {
        "bash"
    }

    fn split(&self, script: &str) -> Vec<String> {
        let prepared = script.replace("\\ ", "\u{0}");
        match shell_words::split(&prepared) {
            Ok(parts) => parts
                .into_iter()
                .map(|part| part.replace('\u{0}', " "))
                .collect(),
            Err(_) => script.split_whitespace().map(String::from).collect(),
        }
    }

    fn quote(&self, value: &str) -> String {
        shell_words::quote(value).into_owned()
    }

    fn and(&self, left: &str, right: &str) -> String {
        format!("{left} && {right}")
    }

    fn init_script(&self, binary: &str, alias: &str) -> String {
        render(
            INIT,
            &[
                ("binary", binary),
                ("alias", alias),
                ("placeholder", crate::ARGUMENT_PLACEHOLDER),
            ],
        )
    }

    fn inline_script(&self, binary: &str) -> String {
        render(INLINE, &[("binary", binary)])
    }
}

#[cfg(test)]
mod tests {
    use super::Bash;
    use crate::shell::Shell;

    fn shell() -> Bash {
        Bash
    }

    #[test]
    fn splits_quoted_arguments() {
        assert_eq!(shell().split("echo 'a b' c"), vec!["echo", "a b", "c"]);
    }

    #[test]
    fn keeps_escaped_spaces() {
        assert_eq!(shell().split("cd a\\ b"), vec!["cd", "a b"]);
    }

    #[test]
    fn quotes_values() {
        assert_eq!(shell().quote("a b"), "'a b'");
    }

    #[test]
    fn joins_with_and() {
        assert_eq!(shell().and("one", "two"), "one && two");
    }

    #[test]
    fn init_script_calls_the_binary_and_sets_the_alias() {
        let script = shell().init_script("no", "f");
        assert!(script.contains("command no"));
        assert!(script.contains("NO_ALIAS=f"));
        assert!(script.contains("NO_ARGUMENT_PLACEHOLDER"));
        assert!(script.contains("unset NO_ERROR_MSG"));
    }

    #[test]
    fn inline_script_binds_the_key() {
        let script = shell().inline_script("no");
        assert!(script.contains("--mode inline"));
        assert!(script.contains("bind -x"));
        assert!(script.contains("READLINE_LINE"));
    }
}
