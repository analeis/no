use crate::shell::{Integration, Shell};
use crate::template::render;

const INIT: &str = include_str!("../templates/zsh/init.sh");
const INLINE: &str = include_str!("../templates/zsh/inline.sh");
const RECOVERY: &str = include_str!("../templates/zsh/recovery.zsh");

/// Zsh shell integration.
pub struct Zsh;

impl Shell for Zsh {
    fn name(&self) -> &'static str {
        "zsh"
    }

    fn split(&self, script: &str) -> Vec<String> {
        crate::posix::split(script)
    }

    fn quote(&self, value: &str) -> String {
        crate::posix::quote(value)
    }

    fn and(&self, left: &str, right: &str) -> String {
        format!("{left} && {right}")
    }
}

impl Integration for Zsh {
    fn history_file(&self) -> Option<std::path::PathBuf> {
        std::env::var_os("NO_HISTFILE")
            .or_else(|| std::env::var_os("HISTFILE"))
            .map(std::path::PathBuf::from)
            .or_else(|| crate::shell::home_dir().map(|home| home.join(".zsh_history")))
    }

    fn history_lines(&self, text: &str) -> Vec<String> {
        text.lines()
            .filter_map(|line| {
                let line = line.trim();
                let (_, command) = line.split_once(';')?;
                let command = command.trim();
                (!command.is_empty()).then(|| command.to_string())
            })
            .collect()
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

    fn recovery_script(
        &self,
        binary: &str,
        alias: &str,
        _key: &crate::keys::KeySequence,
    ) -> Option<String> {
        Some(render(RECOVERY, &[("binary", binary), ("alias", alias)]))
    }
}

#[cfg(test)]
mod tests {
    use super::Zsh;
    use crate::keys::KeySequence;
    use crate::shell::{Integration, Shell};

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

    #[test]
    fn recovery_script_installs_the_hooks() {
        let script = shell()
            .recovery_script("no", "no", &KeySequence::default())
            .unwrap();
        assert!(script.contains("precmd_functions"));
        assert!(script.contains("print -z"));
        assert!(script.contains("__no_pick"));
    }

    #[test]
    fn recovery_script_is_valid_zsh() {
        use std::io::Write;
        use std::process::{Command, Stdio};

        let Ok(mut child) = Command::new("zsh").arg("-n").stdin(Stdio::piped()).spawn() else {
            return;
        };
        child
            .stdin
            .as_mut()
            .unwrap()
            .write_all(
                shell()
                    .recovery_script("no", "no", &KeySequence::default())
                    .unwrap()
                    .as_bytes(),
            )
            .unwrap();
        assert!(child.wait().unwrap().success());
    }

    #[test]
    fn parses_timestamped_history() {
        assert_eq!(
            shell().history_lines(": 123:0;git status\n: 124:0;ls\n"),
            vec!["git status", "ls"]
        );
        assert_eq!(shell().history_lines("plain line\n"), Vec::<String>::new());
        assert_eq!(shell().history_lines(": 1:0;\n: 2:0;ls\n"), vec!["ls"]);
    }

    #[test]
    fn joins_with_and() {
        assert_eq!(shell().and("one", "two"), "one && two");
    }
}
