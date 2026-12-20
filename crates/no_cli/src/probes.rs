use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use no_core::{Files, History, Resolver};

pub struct SystemResolver {
    executables: OnceLock<Vec<String>>,
}

impl SystemResolver {
    pub const fn new() -> Self {
        Self {
            executables: OnceLock::new(),
        }
    }
}

impl Resolver for SystemResolver {
    fn resolves(&self, command: &str) -> bool {
        which::which(command).is_ok()
    }

    fn executables(&self) -> &[String] {
        self.executables.get_or_init(|| {
            let mut names: Vec<String> = no_platform::executables().into_iter().collect();
            names.sort_unstable();
            names
        })
    }
}

pub struct ShellHistory {
    pub lines: Vec<String>,
}

impl History for ShellHistory {
    fn lines(&self) -> &[String] {
        &self.lines
    }
}

pub struct SystemFiles;

impl Files for SystemFiles {
    fn exists(&self, path: &Path) -> bool {
        path.exists()
    }

    fn is_dir(&self, path: &Path) -> bool {
        path.is_dir()
    }

    fn read_dir(&self, path: &Path) -> Vec<String> {
        std::fs::read_dir(path)
            .map(|entries| {
                entries
                    .flatten()
                    .map(|entry| entry.file_name().to_string_lossy().into_owned())
                    .collect()
            })
            .unwrap_or_default()
    }

    fn current_dir(&self) -> PathBuf {
        std::env::current_dir().unwrap_or_else(|_| PathBuf::from("/"))
    }
}
