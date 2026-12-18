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
            let Ok(metadata) = entry.metadata() else {
                continue;
            };
            if metadata.is_dir() {
                continue;
            }
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                if metadata.permissions().mode() & 0o111 == 0 {
                    continue;
                }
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

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            for name in ["mytool", "other.exe"] {
                std::fs::set_permissions(
                    dir.path().join(name),
                    std::fs::Permissions::from_mode(0o755),
                )
                .unwrap();
            }
        }

        let found = executables_in([dir.path().to_path_buf()]);
        assert!(found.contains("mytool"));
        assert!(found.contains("other"));
        assert!(found.contains("other.exe"));
        assert!(!found.contains("subdir"));
    }

    #[cfg(unix)]
    #[test]
    fn skips_files_that_are_not_executable() {
        use std::os::unix::fs::PermissionsExt;

        let dir = tempfile::tempdir().unwrap();
        let runnable = dir.path().join("runnable");
        std::fs::write(&runnable, "").unwrap();
        std::fs::set_permissions(&runnable, std::fs::Permissions::from_mode(0o755)).unwrap();
        let plain = dir.path().join("plain");
        std::fs::write(&plain, "").unwrap();
        std::fs::set_permissions(&plain, std::fs::Permissions::from_mode(0o644)).unwrap();

        let found = executables_in([dir.path().to_path_buf()]);
        assert!(found.contains("runnable"));
        assert!(!found.contains("plain"));
    }
}
