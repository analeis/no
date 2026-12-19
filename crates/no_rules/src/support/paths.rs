use std::path::PathBuf;

/// Expands a leading `~` with the user's home directory.
#[must_use]
pub fn expanduser(path: &str) -> PathBuf {
    if let Some(rest) = path.strip_prefix('~') {
        if let Some(home) = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")) {
            return PathBuf::from(home).join(rest.trim_start_matches(['/', '\\']));
        }
    }
    PathBuf::from(path)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::expanduser;

    #[test]
    fn expands_the_home_prefix() {
        if let Some(home) = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")) {
            assert_eq!(expanduser("~/work"), PathBuf::from(home).join("work"));
        }
        assert_eq!(expanduser("/absolute"), PathBuf::from("/absolute"));
    }
}
