use no_core::RuleDef;

use crate::{
    cd_cs, cd_mkdir, cd_parent, dry, fix_alt_space, has_exists_script, ls_lah, man_no_space,
    mkdir_p, python_command, python_execute, remove_trailing_cedilla, rm_dir, sl_ls, sudo, touch,
};

static RULES: &[RuleDef] = &[
    cd_cs::RULE,
    cd_mkdir::RULE,
    cd_parent::RULE,
    dry::RULE,
    fix_alt_space::RULE,
    has_exists_script::RULE,
    ls_lah::RULE,
    man_no_space::RULE,
    mkdir_p::RULE,
    python_command::RULE,
    python_execute::RULE,
    remove_trailing_cedilla::RULE,
    rm_dir::RULE,
    sl_ls::RULE,
    sudo::RULE,
    touch::RULE,
];

/// Every compiled in rule.
#[must_use]
pub fn rules() -> &'static [RuleDef] {
    RULES
}
