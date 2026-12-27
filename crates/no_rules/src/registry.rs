//! The ordered list of every rule.

use no_core::RuleDef;

use crate::rules::{git, shell, tools};

static RULES: &[RuleDef] = &[
    tools::apt_get_search::RULE,
    tools::cargo_no_command::RULE,
    shell::cd_correction::RULE,
    shell::cd_cs::RULE,
    shell::cd_mkdir::RULE,
    shell::cd_parent::RULE,
    tools::composer_not_command::RULE,
    tools::docker_login::RULE,
    tools::docker_not_command::RULE,
    shell::dry::RULE,
    shell::fix_alt_space::RULE,
    git::git_bisect_usage::RULE,
    git::git_branch_0flag::RULE,
    git::git_branch_exists::RULE,
    git::git_branch_list::RULE,
    git::git_clone_git_clone::RULE,
    git::git_clone_missing::RULE,
    git::git_commit_add::RULE,
    git::git_commit_amend::RULE,
    git::git_commit_reset::RULE,
    git::git_diff_staged::RULE,
    git::git_fix_stash::RULE,
    git::git_flag_after_filename::RULE,
    git::git_hook_bypass::RULE,
    git::git_main_master::RULE,
    git::git_merge_unrelated::RULE,
    git::git_not_command::RULE,
    git::git_push::RULE,
    git::git_push_force::RULE,
    git::git_push_pull::RULE,
    git::git_remote_delete::RULE,
    git::git_remote_seturl_add::RULE,
    git::git_rm_recursive::RULE,
    git::git_two_dashes::RULE,
    tools::go_run::RULE,
    tools::gradle_no_task::RULE,
    tools::grep_arguments_order::RULE,
    tools::grep_recursive::RULE,
    tools::has_exists_script::RULE,
    tools::heroku_not_command::RULE,
    shell::history::RULE,
    tools::ln_no_hard_link::RULE,
    tools::ln_s_order::RULE,
    tools::ls_lah::RULE,
    tools::man::RULE,
    shell::man_no_space::RULE,
    tools::mkdir_p::RULE,
    tools::mvn_no_command::RULE,
    shell::no_command::RULE,
    tools::npm_wrong_command::RULE,
    tools::omnienv_no_such_command::RULE,
    tools::open::RULE,
    tools::path_from_history::RULE,
    tools::pip_unknown_command::RULE,
    tools::python_command::RULE,
    tools::python_execute::RULE,
    shell::remove_shell_prompt_literal::RULE,
    shell::remove_trailing_cedilla::RULE,
    tools::rm_dir::RULE,
    shell::sl_ls::RULE,
    shell::sudo::RULE,
    tools::switch_lang::RULE,
    tools::terraform_init::RULE,
    tools::terraform_no_command::RULE,
    tools::touch::RULE,
    tools::tsuru_not_command::RULE,
    tools::unknown_command::RULE,
    tools::vagrant_up::RULE,
    tools::yarn_alias::RULE,
    tools::yarn_command_replaced::RULE,
];

/// Every compiled in rule.
#[must_use]
pub fn rules() -> &'static [RuleDef] {
    RULES
}

#[cfg(test)]
mod tests {
    use super::rules;

    #[test]
    fn the_rule_matrix_matches_the_registry() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/RULES.md");
        let document = std::fs::read_to_string(path).expect("the rule matrix exists");

        for rule in rules() {
            assert!(
                document.contains(&format!("`{}`", rule.name)),
                "{} is missing from docs/RULES.md",
                rule.name
            );
        }
        assert!(
            document.contains(&format!("{} of 169 reference rules", rules().len())),
            "the rule count in docs/RULES.md is stale"
        );
    }

    #[test]
    fn rule_names_are_unique() {
        let mut names: Vec<&str> = rules().iter().map(|rule| rule.name).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), rules().len());
    }
}
