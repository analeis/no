# Parity contract

Rule IDs keep the names used by the reference project. Fixtures,
documentation and the support matrix stay easy to map.

For each fixture (shell, platform, script, output, environment):

1. The first suggestion must be identical to the reference.
2. The remaining suggestions must equal the reference set. Order may differ
   where the reference order comes from its priority arithmetic.
3. Rules that depend on machine state are tested with mocked probes.

Documented divergences live in a single list, each with a reason. The list
starts small and grows only through review:

* The reference ships `test.py.py` as a rule file. We expose the same behavior
  under the name `pytest_command`.
* `has_exists_script`, `history`, `no_command` and `path_from_history` are
  excluded from fixture replay. Their reference tests mock the environment,
  such as `os.path.exists`, `which` or the history, so the recorded results
  cannot be reproduced deterministically. They are covered by unit tests with
  fake probes.
* `ln_s_order` is excluded because identical inputs were recorded with
  different mocked file existence results. Unit tests cover both states.
* `gradle_no_task` is excluded because the reference tests mock the project's
  `gradle tasks` output. `no` uses the candidates Gradle reports in the error.
* `omnienv_no_such_command` is excluded because the reference tests mock an
  installed pyenv command list, including plugin commands. `no` uses common
  corrections and a built-in list of commands.

## Reference fixtures

`fixtures/rules` holds one JSON file per tested reference rule (166 of 169),
harvested from the reference test suite at commit `c7e7e1d`. `cargo`, `cpp11`
and `test.py` have no reference tests.

Each file records every call the reference tests made to the rule:

```json
{
  "rule": "git_push",
  "reference": "c7e7e1d",
  "match": [{"script": "git push", "output": "fatal: ...", "result": true, "shell": "Generic"}],
  "get_new_command": [{"script": "git push", "output": "fatal: ...", "result": "git push --set-upstream origin master", "shell": "Generic"}]
}
```

`crates/no_rules/tests/parity.rs` replays the cases for every rule in our
registry. Cases recorded under shells other than Generic, Bash or Zsh are
skipped, since the reference context differs.

### Regenerating

The harvester needs a reference checkout and its test dependencies, installed
with uv:

```bash
git clone https://github.com/nvbn/thefuck
cd thefuck
uv venv .venv
uv pip install --python .venv/bin/python pytest mock pytest-mock decorator pyte colorama psutil six
uv run --no-project --python .venv/bin/python python ../tools/harvest_reference.py \
    --output ../fixtures/rules --reference c7e7e1d
```

## Pay Respects comparison

The `iffse/pay-respects` project is AGPL-3.0 and this repository is MIT. Its
corpus and binary are used only as a local comparison oracle. Nothing from its
repository is committed here, and the generated report stays under `target/`.

```bash
cargo build --release
uv run --no-project python tools/compare_pay_respects.py --pay-respects /path/to/pay-respects
```

The report lists cases where the first suggestion differs, which is useful
input for the next rule wave. Independently written tests may be added for any
case worth keeping, with a note that Pay Respects was consulted.
