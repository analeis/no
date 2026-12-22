pub use no_core::Shell;

use std::collections::HashMap;
use std::path::PathBuf;

use crate::bash::Bash;
use crate::fish::Fish;
use crate::generic::Generic;
use crate::zsh::Zsh;

/// Shell behavior that only the command line interface needs.
pub trait Integration: Shell {
    /// The shell function that runs `no` and evaluates its output.
    fn init_script(&self, binary: &str, alias: &str, alter_history: bool) -> String;

    /// The binding that corrects the command in the prompt buffer.
    fn inline_script(&self, binary: &str) -> String;

    /// The command not found integration, when this shell supports it.
    fn cnf_script(&self, _binary: &str, _alias: &str) -> Option<String> {
        None
    }

    /// The integration that recovers failed commands into the prompt,
    /// when this shell supports it.
    fn recovery_script(
        &self,
        _binary: &str,
        _alias: &str,
        _key: &crate::keys::KeySequence,
    ) -> Option<String> {
        None
    }

    /// The history file for this shell, when one is known.
    fn history_file(&self) -> Option<PathBuf> {
        std::env::var_os("NO_HISTFILE")
            .or_else(|| std::env::var_os("HISTFILE"))
            .map(PathBuf::from)
    }

    /// Turns raw history file content into command lines.
    fn history_lines(&self, text: &str) -> Vec<String> {
        text.lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(String::from)
            .collect()
    }

    /// Parses the output of the shell's `alias` command.
    fn parse_aliases(&self, raw: &str) -> HashMap<String, String> {
        raw.lines()
            .filter_map(|line| {
                let line = line.strip_prefix("alias ").unwrap_or(line);
                let (name, value) = line.split_once('=')?;
                let value = value
                    .trim()
                    .trim_matches(|character| character == '\'' || character == '"');
                Some((name.trim().to_string(), value.to_string()))
            })
            .collect()
    }
}

/// Returns the shell for `name`, when it is supported.
#[must_use]
pub fn get(name: &str) -> Option<Box<dyn Integration>> {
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
pub fn detect() -> Box<dyn Integration> {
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
pub use no_core::paths::home_dir;

/// Reads the history file of `shell`, limited to the last `limit` lines.
#[must_use]
pub fn read_history(shell: &dyn Integration, limit: Option<usize>) -> Vec<String> {
    let Some(path) = shell.history_file() else {
        return Vec::new();
    };
    read_history_from(shell, &path, limit)
}

/// Reads `path` as history for `shell`, limited to the last `limit` lines.
#[must_use]
pub fn read_history_from(
    shell: &dyn Integration,
    path: &std::path::Path,
    limit: Option<usize>,
) -> Vec<String> {
    let text = match limit {
        Some(limit) => match read_tail(path, limit.saturating_mul(4)) {
            Ok(text) => text,
            Err(_) => return Vec::new(),
        },
        None => match std::fs::read_to_string(path) {
            Ok(text) => text,
            Err(_) => return Vec::new(),
        },
    };

    let mut lines = shell.history_lines(&text);
    if let Some(limit) = limit {
        lines = lines.split_off(lines.len().saturating_sub(limit));
    }
    lines
}

/// Reads the end of a file until it holds `lines` newlines or starts.
fn read_tail(path: &std::path::Path, lines: usize) -> std::io::Result<String> {
    use std::io::{Read, Seek, SeekFrom};

    const CHUNK: u64 = 32 * 1024;

    let mut file = std::fs::File::open(path)?;
    let mut position = file.metadata()?.len();
    let mut buffer = Vec::new();

    // Counting newlines by hand is fine here: a tail read is a few chunks,
    // and a byte counting dependency is not worth it.
    #[allow(clippy::naive_bytecount)]
    while position > 0 && buffer.iter().filter(|byte| **byte == b'\n').count() <= lines {
        let size = CHUNK.min(position);
        position -= size;
        file.seek(SeekFrom::Start(position))?;
        let mut part = vec![0; usize::try_from(size).unwrap_or(0)];
        file.read_exact(&mut part)?;
        part.extend(buffer);
        buffer = part;
    }

    Ok(String::from_utf8_lossy(&buffer).into_owned())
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
        assert_eq!(read_history_from(&shell, &path, Some(10)).len(), 3);
        assert_eq!(
            read_history_from(&shell, &dir.path().join("missing"), None),
            Vec::<String>::new()
        );
    }
}
