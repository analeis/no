pub use no_core::Shell;

use crate::bash::Bash;
use crate::fish::Fish;
use crate::generic::Generic;
use crate::zsh::Zsh;

/// Returns the shell for `name`, when it is supported.
#[must_use]
pub fn get(name: &str) -> Option<Box<dyn Shell>> {
    match name {
        "bash" => Some(Box::new(Bash)),
        "zsh" => Some(Box::new(Zsh)),
        "fish" => Some(Box::new(Fish)),
        _ => None,
    }
}

/// Detects the current shell from `NO_SHELL` or `SHELL`, falling back to a
/// generic implementation.
#[must_use]
pub fn detect() -> Box<dyn Shell> {
    let name = std::env::var("NO_SHELL")
        .ok()
        .or_else(|| {
            std::env::var("SHELL")
                .ok()
                .and_then(|path| path.rsplit('/').next().map(String::from))
        })
        .unwrap_or_else(|| String::from("bash"));

    get(&name).unwrap_or_else(|| Box::new(Generic))
}

/// The user's home directory from the environment.
#[must_use]
pub fn home_dir() -> Option<std::path::PathBuf> {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(std::path::PathBuf::from)
}

/// Reads the history file of `shell`, limited to the last `limit` lines.
#[must_use]
pub fn read_history(shell: &dyn Shell, limit: Option<usize>) -> Vec<String> {
    let Some(path) = shell.history_file() else {
        return Vec::new();
    };
    read_history_from(shell, &path, limit)
}

/// Reads `path` as history for `shell`, limited to the last `limit` lines.
#[must_use]
pub fn read_history_from(
    shell: &dyn Shell,
    path: &std::path::Path,
    limit: Option<usize>,
) -> Vec<String> {
    let Ok(text) = std::fs::read_to_string(path) else {
        return Vec::new();
    };
    let mut lines = shell.history_lines(&text);
    if let Some(limit) = limit {
        lines = lines.split_off(lines.len().saturating_sub(limit));
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::read_history_from;
    use crate::zsh::Zsh;

    #[test]
    fn reads_and_limits_history() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("history");
        std::fs::write(&path, ": 1:0;git status\n: 2:0;ls\n: 3:0;cd /tmp\n").unwrap();

        let shell = Zsh;
        assert_eq!(
            read_history_from(&shell, &path, Some(2)),
            vec!["ls", "cd /tmp"]
        );
        assert_eq!(read_history_from(&shell, &path, None).len(), 3);
        assert_eq!(
            read_history_from(&shell, &dir.path().join("missing"), None),
            Vec::<String>::new()
        );
    }
}
