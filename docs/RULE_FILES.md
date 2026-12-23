# Rule files

Rules can be written in TOML and dropped into the configuration directory,
without touching Rust.

## Location

`$XDG_CONFIG_HOME/no/rules/*.toml`, defaulting to `~/.config/no/rules/`, or
`%APPDATA%/no/rules/` on Windows.

Files are read in name order. Invalid files are skipped; run with `--debug` to
see why.

## Format

```toml
name = "docker_sudo"
priority = 1000
requires_output = true
enabled_by_default = true

[match]
app = ["docker", "podman"]
error = ["permission denied"]
script_contains = "build"

[[suggest]]
run = "sudo {command}"

[[suggest]]
run = "{program} --help"
```

## Fields

* `name`: required, unique.
* `priority`: optional, lower is tried first, default 1000.
* `requires_output`: optional, default true. A rule that only reads the script
  can set it to false.
* `enabled_by_default`: optional, default true. It follows the same `rules`
  setting as the builtin rules.
* `match.app`: optional list of program names. The first word of the command
  must be one of them.
* `match.error`: optional list of substrings. All must appear in the output,
  case insensitively.
* `match.script_contains`: optional substring that must appear in the command.
* `suggest`: one or more entries. Each `run` is a template.

## Placeholders

* `{command}`: the whole failed command.
* `{program}`: the first word.
* `{args}`: everything after the first word.

Unknown placeholders are kept as written.

## Ranking

Suggestions are ranked with the builtin rules by priority. The selector lets
you pick another one, and nothing runs without your confirmation.
