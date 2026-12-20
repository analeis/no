use std::collections::HashMap;

use crate::{Config, Files, History, HistoryCache, Shell};

/// Answers whether a command name can run.
pub trait Resolver {
    /// Returns true when `command` can run.
    fn resolves(&self, command: &str) -> bool;

    /// Every executable name, when the implementation can enumerate them.
    fn executables(&self) -> &[String] {
        &[]
    }
}

/// Read only access to the environment that rules may use.
pub struct Probes<'a> {
    /// Resolves command names.
    pub resolver: &'a dyn Resolver,
    /// Aliases defined in the shell.
    pub aliases: &'a HashMap<String, String>,
    /// Previous commands.
    pub history: &'a dyn History,
    /// Shared cache for the filtered history.
    pub history_cache: &'a HistoryCache,
    /// File system access.
    pub files: &'a dyn Files,
}

/// Everything a rule may read besides the command itself.
pub struct Context<'a> {
    /// The shell that ran the command.
    pub shell: &'a dyn Shell,
    /// The loaded configuration.
    pub config: &'a Config,
    /// Read only environment access.
    pub probes: Probes<'a>,
}

#[cfg(test)]
mod tests {
    use super::Resolver;

    struct Minimal;

    impl Resolver for Minimal {
        fn resolves(&self, _: &str) -> bool {
            false
        }
    }

    #[test]
    fn executables_default_to_empty() {
        assert_eq!(Minimal.executables(), &[] as &[String]);
    }
}
