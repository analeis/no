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
   cached probes. External probes have timeouts and can be disabled.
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

* `no_core`: command model, context and probes, rule definitions, pipeline,
  configuration and validation
* `no_platform`: output capture, multiplexer parsing, executable enumeration
  and process control for Unix and Windows
* `no_shells`: shell style and integration for bash, zsh and fish, plus the
  generic fallback, rendered from templates
* `no_rules`: the rule catalog in `rules/git`, `rules/shell` and `rules/tools`,
  with shared helpers in `support`
* `no_cli`: the `no` binary, arguments, system probes, the selector and modes

## Probes

Rules never touch the environment directly. `Context` carries the shell, the
configuration, and `Probes` for executable resolution, aliases, history and
files. The command line interface provides the real implementations and tests
provide fakes.

History is read lazily, filtered once per invocation, and capped at 1000 lines
by default. Set `history_limit = 0` for no cap.

## Recovery

The `recover` mode is the machine readable form of a correction, used by the
shell integrations:

```
<confidence>\0<command>\0<command>\0
```

`confidence` is `high`, `medium` or `low`. Commands are raw shell text,
separated by NUL bytes so quoting and pipelines survive. History only breaks
priority ties when ranking, and a list is decisive when the best correction is
alone or at least twice as strong as the runner up.

The shell integrations call this mode and own the interactive parts. Fish
pre-fills the next prompt from `fish_postexec` with `commandline` and
implements its picker in fish itself. The picker needs fish 4.9 or newer;
older versions insert the best correction. `no init fish` replaces the `no`
function from the alias script. zsh and bash follow with their own mechanisms.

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
