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

pub struct ShellHistory<'a> {
    pub shell: &'a dyn no_shells::Integration,
    pub limit: Option<usize>,
    pub lines: OnceLock<Vec<String>>,
}

impl History for ShellHistory<'_> {
    fn lines(&self) -> &[String] {
        self.lines
            .get_or_init(|| no_shells::read_history(self.shell, self.limit))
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

#[cfg(test)]
mod tests {
    use no_core::{Files, Resolver};

    use super::{SystemFiles, SystemResolver};

    #[test]
    fn resolves_known_commands() {
        let resolver = SystemResolver::new();
        assert!(resolver.resolves("sh") || resolver.resolves("cmd"));
        assert!(!resolver.resolves("definitely_missing_command_xyz"));
        assert_ne!(resolver.executables(), &[] as &[String]);
    }

    #[test]
    fn reads_the_file_system() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("file");
        std::fs::write(&file, "").unwrap();
        std::fs::create_dir(dir.path().join("sub")).unwrap();

        let files = SystemFiles;
        assert!(files.exists(&file));
        assert!(files.is_dir(&dir.path().join("sub")));
        assert!(!files.is_dir(&file));

        let mut entries = files.read_dir(dir.path());
        entries.sort();
        assert_eq!(entries, vec!["file", "sub"]);
        assert!(files.current_dir().exists());
    }
}
