use std::path::{Path, PathBuf};

/// File system facts that rules can read.
pub trait Files {
    fn exists(&self, path: &Path) -> bool;
    fn is_dir(&self, path: &Path) -> bool;
    fn read_dir(&self, path: &Path) -> Vec<String>;
    fn current_dir(&self) -> PathBuf;
}
