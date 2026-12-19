pub mod apt_get_search;
pub mod cd_cs;
pub mod cd_mkdir;
pub mod cd_parent;
pub mod docker_login;
pub mod dry;
pub mod fix_alt_space;
pub mod git;
pub mod git_branch_list;
pub mod git_clone_git_clone;
pub mod git_commit_amend;
pub mod git_commit_reset;
pub mod git_diff_staged;
pub mod git_main_master;
pub mod git_not_command;
pub mod git_push;
pub mod git_remote_delete;
pub mod git_two_dashes;
pub mod grep_recursive;
pub mod has_exists_script;
pub mod ls_lah;
pub mod man_no_space;
pub mod mkdir_p;
pub mod python_command;
pub mod python_execute;
pub mod registry;
pub mod remove_trailing_cedilla;
pub mod rm_dir;
pub mod sl_ls;
pub mod sudo;
pub mod support;
pub mod touch;

#[cfg(test)]
mod test_support;

pub use registry::rules;
