use crate::shell::Shell;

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

    fn app_alias(&self, name: &str) -> String {
        format!(
            r#"no () {{
    local no_cmd
    NO_SHELL=zsh NO_ALIAS={name} NO_HISTORY="$(fc -ln -10)" NO_SHELL_ALIASES="$(alias)" \
        no_cmd=$(command no NO_ARGUMENT_PLACEHOLDER "$@")
    if [ -n "$no_cmd" ]; then
        eval "$no_cmd"
        print -s "$no_cmd"
    fi
}}
"#
        )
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
    fn alias_uses_print_for_history() {
        let alias = shell().app_alias("no");
        assert!(alias.contains("command no"));
        assert!(alias.contains("print -s"));
    }
}
