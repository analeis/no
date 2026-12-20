use crate::shell::{Integration, Shell};
use crate::template::render;

const INIT: &str = include_str!("../templates/bash/init.sh");
const INLINE: &str = include_str!("../templates/bash/inline.sh");

/// Bash shell integration.
pub struct Bash;

impl Shell for Bash {
    fn name(&self) -> &'static str {
        "bash"
    }

    fn split(&self, script: &str) -> Vec<String> {
        crate::posix::split(script)
    }

    fn quote(&self, value: &str) -> String {
        shell_words::quote(value).into_owned()
    }

    fn and(&self, left: &str, right: &str) -> String {
        format!("{left} && {right}")
    }
}

impl Integration for Bash {
    fn history_file(&self) -> Option<std::path::PathBuf> {
        std::env::var_os("NO_HISTFILE")
            .or_else(|| std::env::var_os("HISTFILE"))
            .map(std::path::PathBuf::from)
            .or_else(|| crate::shell::home_dir().map(|home| home.join(".bash_history")))
    }

    fn init_script(&self, binary: &str, alias: &str, alter_history: bool) -> String {
        let history = if alter_history {
            "history -s \"$no_cmd\""
        } else {
            ""
        };
        render(
            INIT,
            &[
                ("binary", binary),
                ("alias", alias),
                ("placeholder", crate::ARGUMENT_PLACEHOLDER),
                ("history", history),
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
    use crate::shell::{Integration, Shell};

    fn shell() -> Bash {
        Bash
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
        let script = shell().init_script("no", "f", true);
        assert!(script.contains("command no"));
        assert!(script.contains("NO_ALIAS=f"));
        assert!(script.contains("NO_ARGUMENT_PLACEHOLDER"));
        assert!(script.contains("unset NO_ERROR_MSG"));
        assert!(script.contains("history -s"));
    }

    #[test]
    fn init_script_can_skip_history() {
        assert!(!shell().init_script("no", "f", false).contains("history -s"));
    }

    #[test]
    fn inline_script_binds_the_key() {
        let script = shell().inline_script("no");
        assert!(script.contains("--mode inline"));
        assert!(script.contains("bind -x"));
        assert!(script.contains("READLINE_LINE"));
    }
}
