use crate::shell::{Integration, Shell};
use crate::template::render;

const INIT: &str = include_str!("../templates/bash/init.sh");
const INLINE: &str = include_str!("../templates/bash/inline.sh");
const RECOVERY: &str = include_str!("../templates/bash/recovery.sh");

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
        crate::posix::quote(value)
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

    fn recovery_script(
        &self,
        binary: &str,
        alias: &str,
        key: &crate::keys::KeySequence,
    ) -> Option<String> {
        let bash = key.bash();
        let display = key.display();
        Some(render(
            RECOVERY,
            &[
                ("binary", binary),
                ("alias", alias),
                ("key_bash", &bash),
                ("key_display", &display),
            ],
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::Bash;
    use crate::keys::KeySequence;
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
    fn recovery_script_installs_the_hooks() {
        let script = shell()
            .recovery_script("no", "no", &KeySequence::default())
            .unwrap();
        assert!(script.contains("PROMPT_COMMAND"));
        assert!(script.contains("__no_pick"));
        assert!(script.contains("\\C-x\\C-r"));
        assert!(script.contains("C-x C-r"));
    }

    #[test]
    fn recovery_script_uses_a_custom_key() {
        let key = KeySequence::parse("C-a C-b").unwrap();
        let script = shell().recovery_script("no", "no", &key).unwrap();
        assert!(script.contains("\\C-a\\C-b"));
        assert!(script.contains("C-a C-b"));
    }

    #[cfg(unix)]
    #[test]
    fn recovery_script_is_valid_bash() {
        use std::io::Write;
        use std::process::{Command, Stdio};

        let Ok(mut child) = Command::new("bash").arg("-n").stdin(Stdio::piped()).spawn() else {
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
    fn inline_script_binds_the_key() {
        let script = shell().inline_script("no");
        assert!(script.contains("--mode inline"));
        assert!(script.contains("bind -x"));
        assert!(script.contains("READLINE_LINE"));
    }
}
