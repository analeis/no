use std::path::{Path, PathBuf};

/// File system facts that rules can read.
pub trait Files {
    /// Returns true when the path exists.
    fn exists(&self, path: &Path) -> bool;
    /// Returns true when the path is a directory.
    fn is_dir(&self, path: &Path) -> bool;
    /// Returns the entry names of a directory.
    fn read_dir(&self, path: &Path) -> Vec<String>;
    /// Returns the current working directory.
    fn current_dir(&self) -> PathBuf;
}
