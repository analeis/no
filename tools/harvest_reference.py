#!/usr/bin/env python3
"""Record the reference rule behavior as JSON fixtures.

Run from a thefuck checkout with its test dependencies installed:

    uv venv .venv
    uv pip install --python .venv/bin/python pytest mock pytest-mock decorator pyte colorama psutil six
    uv run --no-project --python .venv/bin/python python tools/harvest_reference.py \
        --output fixtures/rules --reference c7e7e1d

Every call to a rule's ``match`` or ``get_new_command`` is recorded, so the
generated fixtures describe exactly the behavior the reference tests assert.
"""

import argparse
import importlib
import json
import pkgutil
import sys
from collections import defaultdict
from pathlib import Path

import pytest


def current_shell_name():
    from thefuck.shells import shell

    return type(shell).__name__


class Recorder:
    def __init__(self):
        self.cases = defaultdict(lambda: {"match": [], "get_new_command": []})
        self.seen = defaultdict(set)

    def wrap(self, rule, function_name, original):
        def wrapped(command, *args, **kwargs):
            result = original(command, *args, **kwargs)
            if not args and not kwargs and hasattr(command, "script"):
                self.record(rule, function_name, command, result)
            return result

        wrapped.__wrapped__ = original
        return wrapped

    def record(self, rule, function_name, command, result):
        value = bool(result) if function_name == "match" else normalize(result)
        key = (command.script, command.output, json.dumps(value, sort_keys=True))
        if key in self.seen[rule]:
            return
        self.seen[rule].add(key)
        self.cases[rule][function_name].append(
            {
                "script": command.script,
                "output": command.output,
                "result": value,
                "shell": current_shell_name(),
            }
        )

    def dump(self, directory, reference):
        directory.mkdir(parents=True, exist_ok=True)
        for rule, cases in sorted(self.cases.items()):
            payload = {"rule": rule, "reference": reference, **cases}
            path = directory / f"{rule}.json"
            path.write_text(json.dumps(payload, indent=2, sort_keys=True) + "\n")


def normalize(result):
    if isinstance(result, (str, bool)) or result is None:
        return result
    if isinstance(result, (list, tuple)):
        return [str(item) for item in result]
    try:
        return [str(item) for item in result]
    except TypeError:
        return str(result)


def wrap_rules(recorder):
    import thefuck.rules as rules_package

    for info in pkgutil.iter_modules(rules_package.__path__):
        try:
            module = importlib.import_module(f"thefuck.rules.{info.name}")
        except Exception as error:
            print(f"skipping {info.name}: {error}", file=sys.stderr)
            continue
        for function_name in ("match", "get_new_command"):
            original = getattr(module, function_name, None)
            if callable(original):
                setattr(
                    module,
                    function_name,
                    recorder.wrap(info.name, function_name, original),
                )


class HarvestPlugin:
    def __init__(self, recorder):
        self.recorder = recorder

    def pytest_configure(self, config):
        wrap_rules(self.recorder)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--output", default="fixtures/rules")
    parser.add_argument("--reference", default="unknown")
    parser.add_argument("tests", nargs="*", default=["tests/rules"])
    arguments = parser.parse_args()

    recorder = Recorder()
    exit_code = pytest.main(
        ["-q", *arguments.tests, "--no-header", "-p", "no:cacheprovider"],
        plugins=[HarvestPlugin(recorder)],
    )
    recorder.dump(Path(arguments.output), arguments.reference)
    return int(exit_code)


if __name__ == "__main__":
    sys.exit(main())
