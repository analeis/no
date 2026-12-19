use std::collections::HashMap;

use no_core::{Command, Config, Context, Resolver, Shell};
use no_shells::bash::Bash;

pub fn command(script: &str, output: &str) -> Command {
    let shell = Bash;
    Command::new(script, Some(output.to_string()), shell.split(script))
}

struct NoResolver;

impl Resolver for NoResolver {
    fn resolves(&self, _: &str) -> bool {
        false
    }
}

pub fn with_context<R>(f: impl FnOnce(&Context) -> R) -> R {
    let shell = Bash;
    let config = Config::default();
    let resolver = NoResolver;
    let aliases = HashMap::new();
    f(&Context {
        shell: &shell,
        config: &config,
        resolver: &resolver,
        aliases: &aliases,
    })
}
