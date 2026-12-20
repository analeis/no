pub use no_core::test_support::{TestFiles, TestHistory, TestResolver};

use std::collections::HashMap;

use no_core::{Command, Config, Context, HistoryCache, Probes, Shell};
use no_shells::bash::Bash;

pub fn command(script: &str, output: &str) -> Command {
    let shell = Bash;
    Command::new(script, Some(output.to_string()), shell.split(script))
}

#[derive(Default)]
pub struct TestContext {
    pub history: Vec<String>,
    pub executables: Vec<String>,
    pub files: TestFiles,
}

pub fn with_context<R>(f: impl FnOnce(&Context) -> R) -> R {
    context_with(&TestContext::default(), f)
}

pub fn context_with<R>(setup: &TestContext, f: impl FnOnce(&Context) -> R) -> R {
    let shell = Bash;
    let config = Config::default();
    let resolver = TestResolver(setup.executables.clone());
    let aliases = HashMap::new();
    let history = TestHistory(setup.history.clone());
    let history_cache = HistoryCache::default();
    f(&Context {
        shell: &shell,
        config: &config,
        probes: Probes {
            resolver: &resolver,
            aliases: &aliases,
            history: &history,
            history_cache: &history_cache,
            files: &setup.files,
        },
    })
}
