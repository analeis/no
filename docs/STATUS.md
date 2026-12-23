# Status

Metrics for the latest release line. Update this table in every release PR.

| Dimension | Metric | Now | v0.3 target |
|---|---|---|---|
| Rule coverage | Ported reference rules | 50 of 169 (30%) | 70 |
| Rule families | git, shell, tools | 23, 13, 14 | more |
| Parity | Ported rules replaying fixtures | 46 of 50 (92%) | 93% |
| Comparison | Agreeing first suggestions | 13 of 36 (36%) | 20 |
| Shells | Supported | 3 of 7 | 3 |
| Inline mode | Shells | 2 | 3 |
| Recovery | Shells with automatic recovery | bash, fish, zsh | bash, zsh, fish |
| Extensibility | User rule formats | 1, TOML | 2, TOML and JSON |
| Startup | Median | 1.3 ms | under 3 ms |
| Correction | Median | 2.1 ms | under 10 ms |
| History, 200k lines | Median with the cap | 5.6 ms | under 20 ms |
| Binary | Release | 1.09 MiB | under 1.5 MiB |
| Dependencies | Normal crates | 55 | under 70 |
| Tests | Rust and tools | 293 and 8 | 350 |
| Coverage | Lines | 94.6% | 95% |
| Docs debt | Missing public docs | 0 | 0 |
| Allowlist | Rules excluded from replay | 4 | under 10% |

## How to measure

* Coverage: `cargo llvm-cov --workspace --all-features --summary-only`
* Tests: `cargo test --workspace --all-features`, `uv run --no-project --with pytest pytest tools`
* Comparison: `uv run --no-project python tools/compare_pay_respects.py --pay-respects <path>`
* Backlog: `uv run --no-project python tools/rule_backlog.py`
* Binary: `cargo build --release` and `ls -l target/release/no`
* Gates: `cargo fmt --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, `cargo deny check`

Rule coverage by family is in [RULES.md](RULES.md).
