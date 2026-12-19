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
    fn name(&self) -> &'static str;
    fn split(&self, script: &str) -> Vec<String>;
    fn quote(&self, value: &str) -> String;
    fn and(&self, left: &str, right: &str) -> String;

    /// The shell function that runs `no` and evaluates its output.
    fn init_script(&self, binary: &str, alias: &str, alter_history: bool) -> String;

    /// The binding that corrects the command in the prompt buffer.
    fn inline_script(&self, binary: &str) -> String;

    /// Commands the shell resolves without an executable on the path.
    fn builtins(&self) -> &'static [&'static str] {
        POSIX_BUILTINS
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
