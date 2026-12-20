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

    /// Commands the shell resolves without an executable on the path.
    fn builtins(&self) -> &'static [&'static str] {
        POSIX_BUILTINS
    }
}
