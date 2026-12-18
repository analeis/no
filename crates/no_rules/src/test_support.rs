use no_core::{Command, Config, Context, Shell};
use no_shells::bash::Bash;

pub fn command(script: &str, output: &str) -> Command {
    let shell = Bash;
    Command::new(script, Some(output.to_string()), shell.split(script))
}

pub fn with_context<R>(f: impl FnOnce(&Context) -> R) -> R {
    let shell = Bash;
    let config = Config::default();
    f(&Context {
        shell: &shell,
        config: &config,
    })
}
