# Changelog

## Unreleased

### Added

* fish shell support
* the reference parity harness with harvested rule fixtures
* nine app rules, including `docker_login`, `terraform_init` and `vagrant_up`
* eleven git rules, including `git_clone_missing`, `git_push_pull` and `git_bisect_usage`
* command intelligence with history, executable and file probes, adding `no_command`, `history`, `path_from_history` and `cd_correction`
* `tools/rule_backlog.py` and `tools/compare_pay_respects.py`

### Changed

* the rule modules are grouped by family and the context probes share one struct
* release builds are smaller and faster with on demand executable resolution and regex-lite

## 0.1.0 (December 19, 2026)

### Added

* typed rule engine with a priority pipeline and TOML configuration
* bash and zsh integration, including inline correction
* 26 rules ported from the reference catalog
* output sources: provided error, tmux, screen, zellij and rerun
* correction validation against the search path, builtins and aliases
* command capture with timeouts and process group kill

### Changed

* reruns use the detected shell and honor slow and blocking commands
* executable resolution is on demand, rules use regex-lite, and the release profile is tuned for size

### Fixed

* rule matching receives the reference locale and git trace settings
* the search path rejects files that are not executable
* Windows timeouts terminate the whole process tree

## Earlier

Development before the first release is summarized by the git history.
