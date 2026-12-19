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

v0.1.0 is the first release. Rule coverage is tracked in
[docs/RULES.md](docs/RULES.md).

## Roadmap

* v0.1: engine, bash and zsh, 26 rules, output sources and inline mode
* v0.2: command not found handler and declarative TOML rules
* v0.3: fish and nushell
* v0.4: PowerShell and the Windows runtime
* v0.5: tcsh and csh
* v0.6: all 169 reference rules and a parity audit

## Shells

bash, zsh, fish, nushell, PowerShell and pwsh, tcsh, csh.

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

For inline correction of the command you are typing, add the binding too:

```bash
eval "$(no --alias --inline)"
```

In bash and zsh, the binding corrects the current prompt buffer without
running it.

When the shell or a terminal multiplexer already has the error text, `no` reads
it instead of running the command again. Set `NO_ERROR_MSG` to pass it in
directly, or rely on the tmux, screen and zellij capture.

## Development

```bash
cargo build
cargo test
```

## License

MIT. See [LICENSE](LICENSE).
