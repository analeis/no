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
        crate::posix::split(script)
    }

    fn quote(&self, value: &str) -> String {
        shell_words::quote(value).into_owned()
    }

    fn and(&self, left: &str, right: &str) -> String {
        format!("{left} && {right}")
    }

    fn init_script(&self, binary: &str, alias: &str, alter_history: bool) -> String {
        let history = if alter_history {
            "print -s \"$no_cmd\""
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
    use super::Zsh;
    use crate::shell::Shell;

    fn shell() -> Zsh {
        Zsh
    }

    #[test]
    fn quotes_values() {
        assert_eq!(shell().quote("a b"), "'a b'");
    }

    #[test]
    fn init_script_updates_history_with_print() {
        let script = shell().init_script("no", "f", true);
        assert!(script.contains("command no"));
        assert!(script.contains("NO_ALIAS=f"));
        assert!(script.contains("print -s"));
        assert!(script.contains("unset NO_ERROR_MSG"));
    }

    #[test]
    fn init_script_can_skip_history() {
        assert!(!shell().init_script("no", "f", false).contains("print -s"));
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
