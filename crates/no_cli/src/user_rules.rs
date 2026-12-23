//! Discovery and loading of user rules.

use std::path::{Path, PathBuf};

use no_rules::declarative::{self, CompiledRule};

/// Loads every valid rule file from `directory`, sorted by name.
///
/// Invalid files are skipped and reported only in debug mode.
#[must_use]
pub fn load(directory: Option<&Path>, debug: bool) -> Vec<CompiledRule> {
    let Some(directory) = directory else {
        return Vec::new();
    };
    let Ok(entries) = std::fs::read_dir(directory) else {
        return Vec::new();
    };

    let mut paths: Vec<PathBuf> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "toml")
        })
        .collect();
    paths.sort();

    let mut rules = Vec::new();
    for path in paths {
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        match declarative::parse(&text) {
            Ok(rule) => rules.push(rule),
            Err(error) => {
                if debug {
                    eprintln!("no: skipping {}: {error}", path.display());
                }
            }
        }
    }
    rules
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use no_core::Rule;

    use super::load;

    fn rule(name: &str) -> String {
        format!("name = \"{name}\"\n[match]\n[[suggest]]\nrun = \"ls\"\n")
    }

    #[test]
    fn loads_valid_files_in_order() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("b.toml"), rule("b")).unwrap();
        std::fs::write(dir.path().join("a.toml"), rule("a")).unwrap();
        std::fs::write(dir.path().join("bad.toml"), "not toml").unwrap();
        std::fs::write(dir.path().join("notes.txt"), "ignored").unwrap();

        let rules = load(Some(dir.path()), false);
        let names: Vec<&str> = rules.iter().map(|rule| rule.name()).collect();
        assert_eq!(names, vec!["a", "b"]);
    }

    #[test]
    fn handles_missing_directories() {
        assert!(load(None, false).is_empty());
        assert!(load(Some(Path::new("/definitely/missing")), false).is_empty());
    }
}
