use std::path::{Path, PathBuf};

use crate::{Files, History, Resolver, Shell};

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

    fn init_script(&self, _binary: &str, _alias: &str, _alter_history: bool) -> String {
        String::new()
    }

    fn inline_script(&self, _binary: &str) -> String {
        String::new()
    }
}

pub struct TestResolver(pub Vec<&'static str>);

impl Resolver for TestResolver {
    fn resolves(&self, command: &str) -> bool {
        self.0.contains(&command)
    }
}

pub struct TestHistory;

impl History for TestHistory {
    fn lines(&self) -> &[String] {
        &[]
    }
}

pub struct TestFiles {
    pub existing: Vec<&'static str>,
}

impl Files for TestFiles {
    fn exists(&self, path: &Path) -> bool {
        self.existing
            .iter()
            .any(|candidate| Path::new(candidate) == path)
    }

    fn is_dir(&self, _: &Path) -> bool {
        false
    }

    fn read_dir(&self, _: &Path) -> Vec<String> {
        Vec::new()
    }

    fn current_dir(&self) -> PathBuf {
        PathBuf::from("/")
    }
}
