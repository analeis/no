use crate::shell::Shell;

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

    fn app_alias(&self, name: &str) -> String {
        format!(
            r#"no () {{
    local no_cmd
    NO_SHELL=bash NO_ALIAS={name} NO_HISTORY="$(fc -ln -10)" NO_SHELL_ALIASES="$(alias)" \
        no_cmd=$(command no NO_ARGUMENT_PLACEHOLDER "$@")
    if [ -n "$no_cmd" ]; then
        eval "$no_cmd"
        history -s "$no_cmd"
    fi
}}
"#
        )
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
    fn alias_calls_the_binary_not_the_function() {
        assert!(shell().app_alias("no").contains("command no"));
    }
}
