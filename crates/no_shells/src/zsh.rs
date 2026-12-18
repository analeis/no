use crate::shell::Shell;
use crate::template::render;

const INIT: &str = include_str!("../templates/zsh/init.sh");
const INLINE: &str = include_str!("../templates/zsh/inline.sh");

pub struct Zsh;

impl Shell for Zsh {
    fn name(&self) -> &'static str {
        "zsh"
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
    use super::Zsh;
    use crate::shell::Shell;

    fn shell() -> Zsh {
        Zsh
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
    fn init_script_updates_history_with_print() {
        let script = shell().init_script("no", "f");
        assert!(script.contains("command no"));
        assert!(script.contains("NO_ALIAS=f"));
        assert!(script.contains("print -s"));
        assert!(script.contains("unset NO_ERROR_MSG"));
    }

    #[test]
    fn inline_script_binds_the_widget() {
        let script = shell().inline_script("no");
        assert!(script.contains("--mode inline"));
        assert!(script.contains("zle -N"));
        assert!(script.contains("bindkey"));
        assert!(script.contains("BUFFER"));
    }
}
