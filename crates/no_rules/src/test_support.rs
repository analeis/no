use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use no_core::{Command, Config, Context, Files, History, Resolver, Shell};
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

pub struct TestFiles {
    pub dirs: HashMap<PathBuf, Vec<String>>,
    pub files: HashSet<PathBuf>,
    pub cwd: PathBuf,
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

fn empty_files() -> TestFiles {
    TestFiles {
        dirs: HashMap::new(),
        files: HashSet::new(),
        cwd: PathBuf::from("/"),
    }
}

pub fn with_context<R>(f: impl FnOnce(&Context) -> R) -> R {
    let files = empty_files();
    context_with(Vec::new(), &files, f)
}

#[allow(dead_code)]
pub fn context_with_history<R>(lines: Vec<String>, f: impl FnOnce(&Context) -> R) -> R {
    let files = empty_files();
    context_with(lines, &files, f)
}

#[allow(dead_code)]
pub fn context_with_files<R>(files: &TestFiles, f: impl FnOnce(&Context) -> R) -> R {
    context_with(Vec::new(), files, f)
}

fn context_with<R>(lines: Vec<String>, files: &TestFiles, f: impl FnOnce(&Context) -> R) -> R {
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
        files,
    })
}
