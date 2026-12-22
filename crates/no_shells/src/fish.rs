use std::collections::HashMap;
use std::path::PathBuf;

use crate::shell::{Integration, Shell, home_dir};
use crate::template::render;

const INIT: &str = include_str!("../templates/fish/init.fish");
const INLINE: &str = include_str!("../templates/fish/inline.fish");
const RECOVERY: &str = include_str!("../templates/fish/recovery.fish");
const CNF: &str = include_str!("../templates/fish/cnf.fish");

const FISH_BUILTINS: &[&str] = &[
    "!",
    ".",
    ":",
    "[",
    "_",
    "abbr",
    "and",
    "argparse",
    "begin",
    "bg",
    "bind",
    "block",
    "break",
    "breakpoint",
    "builtin",
    "case",
    "cd",
    "command",
    "commandline",
    "complete",
    "contains",
    "continue",
    "count",
    "disown",
    "echo",
    "else",
    "emit",
    "end",
    "eval",
    "exec",
    "exit",
    "false",
    "fg",
    "fish_indent",
    "fish_key_reader",
    "for",
    "function",
    "functions",
    "history",
    "if",
    "jobs",
    "math",
    "not",
    "or",
    "path",
    "printf",
    "pwd",
    "random",
    "read",
    "realpath",
    "return",
    "set",
    "set_color",
    "source",
    "status",
    "string",
    "switch",
    "test",
    "time",
    "true",
    "type",
    "ulimit",
    "wait",
    "while",
];

/// Fish shell integration.
pub struct Fish;

impl Shell for Fish {
    fn name(&self) -> &'static str {
        "fish"
    }

    fn split(&self, script: &str) -> Vec<String> {
        crate::posix::split(script)
    }

    fn quote(&self, value: &str) -> String {
        if value.is_empty() {
            return String::from("''");
        }
        if value
            .chars()
            .all(|character| character.is_alphanumeric() || "-_./:@%+".contains(character))
        {
            return value.to_string();
        }
        format!(
            "\"{}\"",
            value
                .replace('\\', "\\\\")
                .replace('"', "\\\"")
                .replace('$', "\\$")
        )
    }

    fn and(&self, left: &str, right: &str) -> String {
        format!("{left}; and {right}")
    }

    fn builtins(&self) -> &'static [&'static str] {
        FISH_BUILTINS
    }
}

impl Integration for Fish {
    fn parse_aliases(&self, raw: &str) -> HashMap<String, String> {
        raw.lines()
            .filter_map(|line| {
                let line = line.trim().strip_prefix("alias ")?;
                let (name, value) = line.split_once(' ')?;
                Some((
                    name.to_string(),
                    value.trim().trim_matches('\'').to_string(),
                ))
            })
            .collect()
    }

    fn history_file(&self) -> Option<PathBuf> {
        let data = std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| home_dir().map(|home| home.join(".local").join("share")))?;
        Some(data.join("fish").join("fish_history"))
    }

    fn history_lines(&self, text: &str) -> Vec<String> {
        text.lines()
            .filter_map(|line| line.strip_prefix("- cmd: "))
            .map(|line| line.replace("\\n", "\n"))
            .filter(|line| !line.is_empty())
            .collect()
    }

    fn init_script(&self, binary: &str, alias: &str, alter_history: bool) -> String {
        let history = if alter_history {
            "builtin history delete --exact --case-sensitive -- $no_command\n        builtin history merge"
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

    fn cnf_script(&self, binary: &str, alias: &str) -> Option<String> {
        Some(render(CNF, &[("binary", binary), ("alias", alias)]))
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
    use std::io::Write;
    use std::process::{Command, Stdio};

    use super::Fish;
    use crate::keys::KeySequence;
    use crate::shell::{Integration, Shell};

    fn shell() -> Fish {
        Fish
    }

    #[test]
    fn quotes_values_for_fish() {
        assert_eq!(shell().quote("plain"), "plain");
        assert_eq!(shell().quote("a b"), "\"a b\"");
        assert_eq!(shell().quote("it's"), "\"it's\"");
        assert_eq!(shell().quote("$HOME"), "\"\\$HOME\"");
        assert_eq!(shell().quote(""), "''");
    }

    #[test]
    fn joins_with_fish_and() {
        assert_eq!(shell().and("one", "two"), "one; and two");
    }

    #[test]
    fn parses_fish_aliases() {
        let aliases = shell().parse_aliases("alias gco 'git checkout'\nalias ll 'ls -l'\n");
        assert_eq!(aliases.get("gco").map(String::as_str), Some("git checkout"));
        assert_eq!(aliases.get("ll").map(String::as_str), Some("ls -l"));
    }

    #[test]
    fn parses_fish_history() {
        let history = "- cmd: git status\n  when: 1\n- cmd: ls\n  when: 2\n";
        assert_eq!(shell().history_lines(history), vec!["git status", "ls"]);
    }

    #[test]
    fn init_script_can_skip_history() {
        assert!(
            shell()
                .init_script("no", "f", true)
                .contains("history delete")
        );
        assert!(
            !shell()
                .init_script("no", "f", false)
                .contains("history delete")
        );
    }

    #[test]
    fn recovery_script_installs_the_hooks() {
        let script = shell()
            .recovery_script("no", "no", &KeySequence::default())
            .unwrap();
        assert!(script.contains("fish_postexec"));
        assert!(script.contains("commandline -r"));
        assert!(script.contains("__no_pick"));
    }

    #[test]
    fn cnf_script_installs_the_handler() {
        let script = shell().cnf_script("no", "no").unwrap();
        assert!(script.contains("fish_command_not_found"));
        assert!(script.contains("__no_previous_cnf"));
        assert!(script.contains("commandline -r"));
    }

    #[test]
    fn scripts_are_valid_fish() {
        for script in [
            shell().init_script("no", "no", true),
            shell().inline_script("no"),
            shell()
                .recovery_script("no", "no", &KeySequence::default())
                .unwrap(),
        ] {
            let Ok(mut child) = Command::new("fish").arg("-n").stdin(Stdio::piped()).spawn() else {
                return;
            };
            child
                .stdin
                .as_mut()
                .unwrap()
                .write_all(script.as_bytes())
                .unwrap();
            assert!(child.wait().unwrap().success(), "invalid fish:\n{script}");
        }
    }
}
