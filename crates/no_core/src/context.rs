use std::collections::{HashMap, HashSet};

use crate::{Config, Shell};

/// Everything a rule may read besides the command itself.
pub struct Context<'a> {
    pub shell: &'a dyn Shell,
    pub config: &'a Config,
    pub executables: &'a HashSet<String>,
    pub aliases: &'a HashMap<String, String>,
}
