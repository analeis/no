# Changelog

## Unreleased

### Added

* shell native recovery: `no init fish` and `no init zsh` pre-fill the next prompt and open a filterable picker
* bash recovery: `no init bash` hints the best correction and `C-x C-r` inserts it or opens the picker, with the key configurable through `--key`
* `docs/STATUS.md` tracks the project metrics

### Changed

* `no init <shell>` is explicit about shells that do not support recovery
* declarative TOML rules from the configuration directory, with app, error and script conditions and command templates

## 0.2.0 (December 20, 2026)

### Added

* fish shell support with history parsing, inline binding and templates
* the reference parity harness with harvested rule fixtures and a replay test
* a Pay Respects comparison tool that stays local
* nine app rules, including `apt_get_search`, `docker_login`, `terraform_init` and `vagrant_up`
* eleven git rules, including `git_clone_missing`, `git_push_pull` and `git_bisect_usage`
* command intelligence with history, executable and file probes, adding `no_command`, `history`, `path_from_history` and `cd_correction`
* a selector with paging, filtering, diff highlighting and key hints
* property tests for the pure helpers and tests for the developer tools
* coverage, license and MSRV jobs in CI, plus build provenance for releases

### Changed

* the rule modules are grouped by family, the support helpers are split by concern and the context probes share one struct
* `Shell` covers only shell style, while `Integration` owns scripts, history and aliases
* the minimum Rust version is 1.88, with standard pipes and no `dirs` dependency
* release builds are smaller and faster with on demand executable resolution and regex-lite
* history is read lazily, filtered once and capped at 1000 lines by default

### Fixed

* escaped spaces survive command splitting
* output keeps its stream order on every platform
* the rule matrix is checked against the registry
* `touch` matches errors without the command prefix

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
