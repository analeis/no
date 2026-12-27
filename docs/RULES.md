# Rules

`no` keeps the rule names of the reference project. This page tracks what is
ported.

## Implemented

70 of 169 reference rules.

### Shell and parsing

* `cd_correction`
* `cd_cs`
* `cd_mkdir`
* `cd_parent`
* `dry`
* `fix_alt_space`
* `history`
* `man_no_space`
* `no_command`
* `remove_shell_prompt_literal`
* `remove_trailing_cedilla`
* `sl_ls`
* `switch_lang`
* `unknown_command`

### Git

* `git_bisect_usage`
* `git_branch_0flag`
* `git_branch_exists`
* `git_branch_list`
* `git_clone_git_clone`
* `git_clone_missing`
* `git_commit_add`
* `git_commit_amend`
* `git_commit_reset`
* `git_diff_staged`
* `git_fix_stash`
* `git_flag_after_filename`
* `git_hook_bypass`
* `git_main_master`
* `git_merge_unrelated`
* `git_not_command`
* `git_push`
* `git_push_force`
* `git_push_pull`
* `git_remote_delete`
* `git_remote_seturl_add`
* `git_rm_recursive`
* `git_two_dashes`

### Files and paths

* `has_exists_script`
* `ln_no_hard_link`
* `ln_s_order`
* `ls_lah`
* `mkdir_p`
* `open`
* `path_from_history`
* `rm_dir`
* `touch`

### Python and privileges

* `python_command`
* `python_execute`
* `sudo`

### Apps

* `apt_get_search`
* `cargo_no_command`
* `composer_not_command`
* `docker_login`
* `docker_not_command`
* `go_run`
* `gradle_no_task`
* `grep_arguments_order`
* `grep_recursive`
* `heroku_not_command`
* `man`
* `mvn_no_command`
* `npm_wrong_command`
* `omnienv_no_such_command`
* `pip_unknown_command`
* `terraform_init`
* `terraform_no_command`
* `tsuru_not_command`
* `vagrant_up`
* `yarn_alias`
* `yarn_command_replaced`

## Pending

99 reference rules remain, mostly app specific corrections for package
managers, cloud tools, containers and language tooling. This page is updated
with each rule wave.
