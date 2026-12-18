use no_core::RuleDef;

use crate::{cd_parent, dry, sl_ls, sudo};

static RULES: &[RuleDef] = &[dry::RULE, cd_parent::RULE, sl_ls::RULE, sudo::RULE];

/// Every compiled in rule.
#[must_use]
pub fn rules() -> &'static [RuleDef] {
    RULES
}
