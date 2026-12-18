use crate::{Command, Context};

pub const DEFAULT_PRIORITY: i32 = 1000;

pub type Matcher = fn(&Command, &Context) -> bool;
pub type Corrections = fn(&Command, &Context) -> Vec<String>;

/// A compiled in rule.
#[derive(Debug, Clone, Copy)]
pub struct RuleDef {
    pub name: &'static str,
    pub priority: i32,
    pub enabled_by_default: bool,
    pub requires_output: bool,
    pub matches: Matcher,
    pub corrections: Corrections,
}

impl RuleDef {
    pub const fn new(
        name: &'static str,
        priority: i32,
        enabled_by_default: bool,
        requires_output: bool,
        matches: Matcher,
        corrections: Corrections,
    ) -> Self {
        Self {
            name,
            priority,
            enabled_by_default,
            requires_output,
            matches,
            corrections,
        }
    }
}
