use std::collections::HashMap;

/// Builtin commands shared by the POSIX shells.
pub const POSIX_BUILTINS: &[&str] = &[
    "alias", "bg", "bind", "break", "builtin", "case", "cd", "command", "compgen", "complete",
    "continue", "declare", "dirs", "disown", "do", "done", "echo", "elif", "else", "enable",
    "eval", "exec", "exit", "export", "fc", "fg", "fi", "for", "function", "getopts", "hash",
    "help", "history", "if", "in", "jobs", "kill", "let", "local", "logout", "popd", "printf",
    "pushd", "pwd", "read", "readonly", "return", "select", "set", "shift", "shopt", "source",
    "suspend", "test", "then", "time", "times", "trap", "type", "typeset", "ulimit", "umask",
    "unalias", "unset", "until", "wait", "while",
];

/// Shell behavior that rules and the command pipeline need.
pub trait Shell: Send + Sync {
    /// The shell name, as used by `NO_SHELL`.
    fn name(&self) -> &'static str;
    /// Splits a command into arguments using the shell quoting rules.
    fn split(&self, script: &str) -> Vec<String>;
    /// Quotes a value so the shell reads it as one argument.
    fn quote(&self, value: &str) -> String;
    /// Joins two commands with the shell and operator.
    fn and(&self, left: &str, right: &str) -> String;

    /// The shell function that runs `no` and evaluates its output.
    fn init_script(&self, binary: &str, alias: &str, alter_history: bool) -> String;

    /// The binding that corrects the command in the prompt buffer.
    fn inline_script(&self, binary: &str) -> String;

    /// Commands the shell resolves without an executable on the path.
    fn builtins(&self) -> &'static [&'static str] {
        POSIX_BUILTINS
    }

    /// The history file for this shell, when one is known.
    fn history_file(&self) -> Option<std::path::PathBuf> {
        std::env::var_os("NO_HISTFILE")
            .or_else(|| std::env::var_os("HISTFILE"))
            .map(std::path::PathBuf::from)
    }

    /// Turns raw history file content into command lines.
    fn history_lines(&self, text: &str) -> Vec<String> {
        text.lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(String::from)
            .collect()
    }

    /// Parses the output of the shell's `alias` command.
    fn parse_aliases(&self, raw: &str) -> HashMap<String, String> {
        raw.lines()
            .filter_map(|line| {
                let line = line.strip_prefix("alias ").unwrap_or(line);
                let (name, value) = line.split_once('=')?;
                let value = value
                    .trim()
                    .trim_matches(|character| character == '\'' || character == '"');
                Some((name.trim().to_string(), value.to_string()))
            })
            .collect()
    }
}
