//! Path helpers.

use std::path::{Path, PathBuf};

/// Expands a leading `~` with the user's home directory.
#[must_use]
pub fn expanduser(path: &str) -> PathBuf {
    let home = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from);
    expanduser_with(path, home.as_deref())
}

fn expanduser_with(path: &str, home: Option<&Path>) -> PathBuf {
    if let Some(rest) = path.strip_prefix('~') {
        if let Some(home) = home {
            return home.join(rest.trim_start_matches(['/', '\\']));
        }
    }
    PathBuf::from(path)
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use super::expanduser_with;

    #[test]
    fn expands_the_home_prefix() {
        assert_eq!(
            expanduser_with("~/work", Some(Path::new("/home/user"))),
            PathBuf::from("/home/user/work")
        );
        assert_eq!(
            expanduser_with("~", Some(Path::new("/home/user"))),
            PathBuf::from("/home/user")
        );
    }

    #[test]
    fn keeps_paths_it_cannot_expand() {
        assert_eq!(expanduser_with("~/work", None), PathBuf::from("~/work"));
        assert_eq!(
            expanduser_with("/absolute", Some(Path::new("/home/user"))),
            PathBuf::from("/absolute")
        );
        assert_eq!(
            expanduser_with("relative", Some(Path::new("/home/user"))),
            PathBuf::from("relative")
        );
    }
}
