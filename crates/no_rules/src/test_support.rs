use std::collections::HashMap;

use no_core::{Command, Config, Context, History, Resolver, Shell};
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

pub struct TestHistory(pub Vec<String>);

impl History for TestHistory {
    fn lines(&self) -> &[String] {
        &self.0
    }
}

pub fn with_context<R>(f: impl FnOnce(&Context) -> R) -> R {
    context_with_history(Vec::new(), f)
}

pub fn context_with_history<R>(lines: Vec<String>, f: impl FnOnce(&Context) -> R) -> R {
    let shell = Bash;
    let config = Config::default();
    let resolver = NoResolver;
    let aliases = HashMap::new();
    let history = TestHistory(lines);
    f(&Context {
        shell: &shell,
        config: &config,
        resolver: &resolver,
        aliases: &aliases,
        history: &history,
    })
}
