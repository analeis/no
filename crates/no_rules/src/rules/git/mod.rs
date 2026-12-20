//! Git corrections, one module per rule.

pub mod git_bisect_usage;
pub mod git_branch_0flag;
pub mod git_branch_exists;
pub mod git_branch_list;
pub mod git_clone_git_clone;
pub mod git_clone_missing;
pub mod git_commit_add;
pub mod git_commit_amend;
pub mod git_commit_reset;
pub mod git_diff_staged;
pub mod git_fix_stash;
pub mod git_flag_after_filename;
pub mod git_hook_bypass;
pub mod git_main_master;
pub mod git_merge_unrelated;
pub mod git_not_command;
pub mod git_push;
pub mod git_push_force;
pub mod git_push_pull;
pub mod git_remote_delete;
pub mod git_remote_seturl_add;
pub mod git_rm_recursive;
pub mod git_two_dashes;
