use std::collections::HashMap;

use crate::{Config, Files, History, Shell};

/// Answers whether a command name can run.
pub trait Resolver {
    fn resolves(&self, command: &str) -> bool;

    /// Every executable name, when the implementation can enumerate them.
    fn executables(&self) -> &[String] {
        &[]
    }
}

/// Everything a rule may read besides the command itself.
pub struct Context<'a> {
    pub shell: &'a dyn Shell,
    pub config: &'a Config,
    pub resolver: &'a dyn Resolver,
    pub aliases: &'a HashMap<String, String>,
    pub history: &'a dyn History,
    pub files: &'a dyn Files,
}
