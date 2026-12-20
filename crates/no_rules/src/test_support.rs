use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use no_core::{Command, Config, Context, Files, History, HistoryCache, Probes, Resolver, Shell};
use no_shells::bash::Bash;

pub fn command(script: &str, output: &str) -> Command {
    let shell = Bash;
    Command::new(script, Some(output.to_string()), shell.split(script))
}

pub struct TestResolver(pub Vec<String>);

impl Resolver for TestResolver {
    fn resolves(&self, command: &str) -> bool {
        self.0.iter().any(|candidate| candidate == command)
    }

    fn executables(&self) -> &[String] {
        &self.0
    }
}

pub struct TestHistory(pub Vec<String>);

impl History for TestHistory {
    fn lines(&self) -> &[String] {
        &self.0
    }
}

pub struct TestFiles {
    pub dirs: HashMap<PathBuf, Vec<String>>,
    pub files: HashSet<PathBuf>,
    pub cwd: PathBuf,
}

impl Default for TestFiles {
    fn default() -> Self {
        Self {
            dirs: HashMap::new(),
            files: HashSet::new(),
            cwd: PathBuf::from("/"),
        }
    }
}

impl Files for TestFiles {
    fn exists(&self, path: &Path) -> bool {
        self.files.contains(path) || self.dirs.contains_key(path)
    }

    fn is_dir(&self, path: &Path) -> bool {
        self.dirs.contains_key(path)
    }

    fn read_dir(&self, path: &Path) -> Vec<String> {
        self.dirs.get(path).cloned().unwrap_or_default()
    }

    fn current_dir(&self) -> PathBuf {
        self.cwd.clone()
    }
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
