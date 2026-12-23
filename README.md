# no

Correct your previous command.

`no` is a Rust reimplementation of [thefuck](https://github.com/nvbn/thefuck).
It reads the command that just failed and its output, matches them against a
catalog of rules, and suggests a corrected command you can run right away.

## Goals

* One native binary. No interpreter startup and no dynamic rule loading.
* Pure rules by default. Matching does not run your command again.
* Explicit side effects, shown before anything runs.
* External rules as plain programs speaking JSON, so any language works.
* The same shell workflow as the original: a function for your shell, a
  placeholder for extra arguments, and stdout reserved for the command.

## Status

v0.2.0 is the current release. Rule coverage is tracked in
[docs/RULES.md](docs/RULES.md).

## Roadmap

* v0.1: engine, bash and zsh, selector, output sources (released)
* v0.2: parity harness, fish, rule waves, selector polish (released)
* v0.3: shell native recovery, command not found handler and declarative TOML rules
* v0.4: nushell, PowerShell and the Windows runtime
* v0.5: tcsh and csh, optional Lua rules
* v0.6: all 169 reference rules and a parity audit

## Shells

bash, zsh and fish are supported today. nushell, PowerShell and pwsh, tcsh
and csh are planned.

## Platforms

Linux, macOS and Windows. On Windows, PowerShell is native and the POSIX
shells are supported through Git Bash and MSYS.

## Usage

Add the shell function to your startup file:

```bash
eval "$(no --alias)"
```

Then make a mistake and type `no`:

```bash
$ cd..
cd..: command not found
$ no
cd ..
```

Use `no -y` to accept the first suggestion without confirmation, and
`no <command>` to correct an explicit command.

While choosing, use `j`/`k` or the arrow keys to move, `/` to filter, enter to
accept and ctrl+c to abort.

For inline correction of the command you are typing, add the binding too:

```bash
eval "$(no --alias --inline)"
```

In bash and zsh, the binding corrects the current prompt buffer without
running it.

### Shell native recovery

For automatic recovery, initialize the shell once:

```fish
no init fish | source
```

```zsh
no init zsh | source
```

```bash
no init bash | source
```

After a failed command, the next prompt is filled with the best correction.
When several corrections are plausible, a filterable list opens: `j`/`k` to
move, type to filter, enter to insert, escape to cancel. Nothing is executed
for you.

Versions: fish 4.9 or newer for automatic recovery and the picker (older fish
inserts on an explicit `no`), zsh 5.3 or newer, and bash 4 or newer for the
picker (bash 3.2 inserts without one).

Bash cannot pre-fill a prompt from a hook, so it shows the best correction
after a failure and `C-x C-r` inserts it or opens the picker. Change the key
with `--key 'C-a C-b'`, using the same notation for every shell.

Unknown commands are handled too: fish inserts the best correction and falls
back to the existing command not found handler when nothing matches. zsh and
bash rely on the recovery hook, leaving their handlers untouched.

`no init fish` is separate from `eval "$(no --alias)"`: the alias evaluates a
correction, while `init` only fills the prompt for editing. Sourcing `init`
replaces the `no` function that `--alias` defines.

When the shell or a terminal multiplexer already has the error text, `no` reads
it instead of running the command again. Set `NO_ERROR_MSG` to pass it in
directly, or rely on the tmux, screen and zellij capture.

## Rules

The catalog lives in [docs/RULES.md](docs/RULES.md), and your own rules can be
written in TOML: see [docs/RULE_FILES.md](docs/RULE_FILES.md).

## License

MIT. See [LICENSE](LICENSE).
