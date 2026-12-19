# Changelog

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
