use std::collections::{HashMap, HashSet};

use no_core::{Command, Config, Context, Shell};
use no_shells::bash::Bash;

pub fn command(script: &str, output: &str) -> Command {
    let shell = Bash;
    Command::new(script, Some(output.to_string()), shell.split(script))
}

pub fn with_context<R>(f: impl FnOnce(&Context) -> R) -> R {
    let shell = Bash;
    let config = Config::default();
    let executables = HashSet::new();
    let aliases = HashMap::new();
    f(&Context {
        shell: &shell,
        config: &config,
        executables: &executables,
        aliases: &aliases,
    })
}
