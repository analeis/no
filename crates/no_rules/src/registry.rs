use no_core::RuleDef;

use crate::{
    apt_get_search, cd_correction, cd_cs, cd_mkdir, cd_parent, docker_login, dry, fix_alt_space,
    git_bisect_usage, git_branch_0flag, git_branch_exists, git_branch_list, git_clone_git_clone,
    git_clone_missing, git_commit_add, git_commit_amend, git_commit_reset, git_diff_staged,
    git_fix_stash, git_flag_after_filename, git_hook_bypass, git_main_master, git_merge_unrelated,
    git_not_command, git_push, git_push_force, git_push_pull, git_remote_delete,
    git_remote_seturl_add, git_rm_recursive, git_two_dashes, go_run, grep_recursive,
    has_exists_script, history, ls_lah, man_no_space, mkdir_p, no_command, path_from_history,
    python_command, python_execute, remove_shell_prompt_literal, remove_trailing_cedilla, rm_dir,
    sl_ls, sudo, terraform_init, touch, vagrant_up,
};

static RULES: &[RuleDef] = &[
    apt_get_search::RULE,
    cd_correction::RULE,
    cd_cs::RULE,
    cd_mkdir::RULE,
    cd_parent::RULE,
    docker_login::RULE,
    dry::RULE,
    fix_alt_space::RULE,
    git_bisect_usage::RULE,
    git_branch_0flag::RULE,
    git_branch_exists::RULE,
    git_branch_list::RULE,
    git_clone_git_clone::RULE,
    git_clone_missing::RULE,
    git_commit_add::RULE,
    git_commit_amend::RULE,
    git_commit_reset::RULE,
    git_diff_staged::RULE,
    git_fix_stash::RULE,
    git_flag_after_filename::RULE,
    git_hook_bypass::RULE,
    git_main_master::RULE,
    git_merge_unrelated::RULE,
    git_not_command::RULE,
    git_push::RULE,
    git_push_force::RULE,
    git_push_pull::RULE,
    git_remote_delete::RULE,
    git_remote_seturl_add::RULE,
    git_rm_recursive::RULE,
    git_two_dashes::RULE,
    go_run::RULE,
    grep_recursive::RULE,
    has_exists_script::RULE,
    history::RULE,
    ls_lah::RULE,
    man_no_space::RULE,
    mkdir_p::RULE,
    no_command::RULE,
    path_from_history::RULE,
    python_command::RULE,
    python_execute::RULE,
    remove_shell_prompt_literal::RULE,
    remove_trailing_cedilla::RULE,
    rm_dir::RULE,
    sl_ls::RULE,
    sudo::RULE,
    terraform_init::RULE,
    touch::RULE,
    vagrant_up::RULE,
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
