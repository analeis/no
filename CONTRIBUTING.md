# Contributing

## Branches

`dev` is the integration branch. Open pull requests against `dev`, not `main`.
`main` only receives reviewed integration pull requests from `dev`.

A workflow retargets pull requests opened against `main` from outside the
project to `dev`. If yours is retargeted, continue the review there.

## Access

Anyone can open an issue or a pull request. Merging requires write access and
one approval.

* read: open issues and pull requests
* triage: manage issues and pull requests
* write: push branches and merge
* maintain: manage the repository without access to sensitive settings
* admin: full control

Ask for write access only when you need to merge. Read access is enough to
contribute a pull request.

## Patches

* One topic per pull request.
* Add tests for behavior changes.
* Update `docs/PARITY.md` when a rule changes.
* Keep prose in the README and docs free of hyphens.
* Run the checks below before opening the pull request.

## Rust version

The workspace targets Rust 1.88, declared in `Cargo.toml` as `rust-version`.
Edition 2024 needs 1.85, trait upcasting needs 1.86, `std::io::pipe` needs 1.87
and let chains need 1.88. Keep new code compatible with the declared version,
and bump it deliberately with a changelog note.

## Checks

Run these before opening a pull request:

* `cargo fmt --all -- --check`
* `cargo clippy --all-targets --all-features -- -D warnings`
* `cargo test --all-features`

The CI adds the three OS matrix, a documentation build, a coverage report, a
`cargo deny` license and advisory check, and a check against the minimum Rust
version declared in `Cargo.toml`.

## Tooling

The scripts under `tools` are development only and never ship. They are tested
with uv:

```bash
uv run --no-project --with pytest pytest tools
```

## Commits

Use a conventional prefix and a colon: `feat:`, `fix:`, `docs:`, `test:`,
`refactor:`, `build:`, `ci:` or `chore:`. Write the subject in the imperative
and explain the reason in the body when the change is not obvious.
