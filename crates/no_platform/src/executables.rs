use std::collections::HashSet;
use std::path::PathBuf;

/// Names of the files found on `PATH`.
#[must_use]
pub fn executables() -> HashSet<String> {
    let paths = std::env::var_os("PATH")
        .map(|path| std::env::split_paths(&path).collect::<Vec<_>>())
        .unwrap_or_default();
    executables_in(paths)
}

/// Names of the files found in `paths`, without directories.
#[must_use]
pub fn executables_in(paths: impl IntoIterator<Item = PathBuf>) -> HashSet<String> {
    let mut executables = HashSet::new();

    for path in paths {
        let Ok(entries) = std::fs::read_dir(path) else {
            continue;
        };
        for entry in entries.flatten() {
            let Ok(file_type) = entry.file_type() else {
                continue;
            };
            if file_type.is_dir() {
                continue;
            }
            let name = entry.file_name().to_string_lossy().into_owned();
            if let Some(stem) = executable_stem(&name) {
                executables.insert(stem);
            }
            executables.insert(name);
        }
    }

    executables
}

fn executable_stem(name: &str) -> Option<String> {
    let (stem, extension) = name.rsplit_once('.')?;
    let extension = extension.to_ascii_lowercase();
    matches!(extension.as_str(), "exe" | "cmd" | "bat" | "com" | "ps1").then(|| stem.to_string())
}

#[cfg(test)]
mod tests {
    use super::executables_in;

    #[test]
    fn finds_files_and_skips_directories() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("mytool"), "").unwrap();
        std::fs::write(dir.path().join("other.exe"), "").unwrap();
        std::fs::create_dir(dir.path().join("subdir")).unwrap();

        let found = executables_in([dir.path().to_path_buf()]);
        assert!(found.contains("mytool"));
        assert!(found.contains("other"));
        assert!(found.contains("other.exe"));
        assert!(!found.contains("subdir"));
    }
}
