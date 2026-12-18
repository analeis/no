# Design

`no` is a clean room reimplementation of thefuck in Rust. Behavior parity is
the acceptance bar. Architecture parity is explicitly not a goal.

## Principles

1. Parity of outcomes. For the same shell, script and output, the best
   suggestion must match the reference and the remaining suggestions must
   match as a set.
2. Fast by construction. Rules are compiled in. There is no interpreter
   startup and no dynamic loading.
3. Pure rules by default. Matching receives the command and a context with
   cached probes. Every probe has a timeout and can be disabled.
4. Typed suggestions. Corrections and side effects are data that can be
   inspected, displayed and tested.
5. Safe defaults. Confirmation is on. Nothing runs without a selection or an
   explicit yes flag. Configuration is data, never code.
6. Shell aware everywhere. Each shell provides its own tokenizer, quoting and
   history handling.

## Contract

The binary writes the chosen command to stdout and all interface text to
stderr. The shell function evaluates stdout. This keeps `no` usable from
scripts and from an interactive shell.

## Shape

The workspace is split into small crates:

* `no_core`: command model, rule registry, pipeline, configuration, probes
* `no_platform`: process control, pseudo terminals, paths, key input
* `no_shells`: shell integration for bash, zsh, fish, nushell, PowerShell,
  tcsh and csh, rendered from templates
* `no_rules`: the rule catalog, grouped by domain
* `no_cli`: the `no` binary, argument parsing and the selector

## Platforms

Linux, macOS and Windows. Process control uses process groups on Unix and job
objects on Windows. On Windows, PowerShell is native and the POSIX shells are
supported through Git Bash and MSYS.

## Output

The failed command output comes from the first source that has it:

1. `NO_ERROR_MSG` from the shell.
2. The terminal pane, read through tmux, screen or zellij.
3. A rerun of the command with a timeout, skipped for blocking commands and
   given a longer timeout for slow ones.

The rerun uses the detected shell and kills the whole process group when the
timeout expires.
