use crate::{Command, Context};

/// The priority used when a rule does not set one.
pub const DEFAULT_PRIORITY: i32 = 1000;

/// Decides whether a rule applies to a command.
pub type Matcher = fn(&Command, &Context) -> bool;
/// Produces candidate replacements for a command.
pub type Corrections = fn(&Command, &Context) -> Vec<String>;

/// A compiled in rule.
#[derive(Debug, Clone, Copy)]
pub struct RuleDef {
    /// Unique rule name.
    pub name: &'static str,
    /// Lower values are tried first.
    pub priority: i32,
    /// Whether the rule runs without explicit configuration.
    pub enabled_by_default: bool,
    /// Whether the rule needs captured output.
    pub requires_output: bool,
    /// The matcher function.
    pub matches: Matcher,
    /// The correction function.
    pub corrections: Corrections,
}

impl RuleDef {
    /// Creates a rule definition.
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
