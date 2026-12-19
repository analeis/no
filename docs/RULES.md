# Rules

`no` keeps the rule names of the reference project. This page tracks what is
ported.

## Implemented

35 of 169 reference rules.

### Shell and parsing

* `cd_cs`
* `cd_mkdir`
* `cd_parent`
* `dry`
* `fix_alt_space`
* `man_no_space`
* `remove_shell_prompt_literal`
* `remove_trailing_cedilla`
* `sl_ls`

### Git

* `git_branch_list`
* `git_clone_git_clone`
* `git_commit_amend`
* `git_commit_reset`
* `git_diff_staged`
* `git_main_master`
* `git_merge_unrelated`
* `git_not_command`
* `git_push`
* `git_remote_delete`
* `git_rm_recursive`
* `git_two_dashes`

### Files and paths

* `has_exists_script`
* `ls_lah`
* `mkdir_p`
* `rm_dir`
* `touch`

### Python and privileges

* `python_command`
* `python_execute`
* `sudo`

### Apps

* `apt_get_search`
* `docker_login`
* `go_run`
* `grep_recursive`
* `terraform_init`
* `vagrant_up`

## Pending

134 reference rules remain, mostly app specific corrections for package
managers, cloud tools, containers and language tooling. This page is updated
with each rule wave.
