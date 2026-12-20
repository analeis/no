//! Test doubles for the core traits, shared by every crate's tests.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use crate::{Files, History, Resolver, Shell};

/// A shell with simple whitespace splitting and POSIX joining.
pub struct TestShell;

impl Shell for TestShell {
    fn name(&self) -> &'static str {
        "test"
    }

    fn split(&self, script: &str) -> Vec<String> {
        script.split_whitespace().map(String::from).collect()
    }

    fn quote(&self, value: &str) -> String {
        value.to_string()
    }

    fn and(&self, left: &str, right: &str) -> String {
        format!("{left} && {right}")
    }
}

/// A resolver backed by a fixed list of executable names.
pub struct TestResolver(pub Vec<String>);

impl Resolver for TestResolver {
    fn resolves(&self, command: &str) -> bool {
        self.0.iter().any(|candidate| candidate == command)
    }

    fn executables(&self) -> &[String] {
        &self.0
    }
}

/// History backed by a fixed list of lines.
pub struct TestHistory(pub Vec<String>);

impl History for TestHistory {
    fn lines(&self) -> &[String] {
        &self.0
    }
}

/// An in memory file tree.
pub struct TestFiles {
    /// Directory entries by path.
    pub dirs: HashMap<PathBuf, Vec<String>>,
    /// Existing files.
    pub files: HashSet<PathBuf>,
    /// The directory reported as current.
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
