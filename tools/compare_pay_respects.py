#!/usr/bin/env python3
"""Compares our suggestions with Pay-Respects on their case corpus.

This tool only reads the AGPL corpus and writes a local report. Nothing from
their repository is copied into this project, and the report stays under
``target/``.

Usage:

    uv run python tools/compare_pay_respects.py --pay-respects /path/to/pay-respects
"""

import argparse
import os
import subprocess
import sys
import tempfile
from pathlib import Path

SEPARATOR = "<PR_BR>"

SOURCE = """
set -a
source "$1" >/dev/null 2>&1
printf '%s\\0%s\\0%s\\0%s\\0' "${command-}" "${error-}" "${expect-}" "${case-}"
"""


def read_case(path, cwd):
    result = subprocess.run(
        ["bash", "--noprofile", "--norc", "-c", SOURCE, "_", str(path)],
        capture_output=True,
        text=True,
        cwd=cwd,
        check=False,
    )
    if result.returncode != 0:
        return None
    values = (result.stdout.split("\0") + [""] * 4)[:4]
    command, error, expect, name = values
    if not command:
        return None
    return {
        "name": name or path.name,
        "command": command,
        "error": error,
        "expect": expect,
    }


def parse_output(text):
    return [
        line.strip()
        for line in text.replace(SEPARATOR, "\n").splitlines()
        if line.strip()
    ]


def pay_respects_suggestions(binary, case, cwd):
    env = dict(
        os.environ,
        _PR_MODE="echo",
        _PR_LAST_COMMAND=case["command"],
        _PR_ERROR_MSG=case["error"],
        _PR_SHELL="bash",
        _PR_SHELL_TYPE="bash",
    )
    result = subprocess.run(
        [binary],
        env=env,
        cwd=cwd,
        capture_output=True,
        text=True,
        timeout=30,
        check=False,
    )
    return parse_output(result.stdout)


def no_suggestions(binary, case, cwd):
    env = dict(
        os.environ,
        NO_SHELL="bash",
        NO_ERROR_MSG=case["error"],
        NO_VALIDATE="false",
    )
    result = subprocess.run(
        [binary, "--mode", "echo", "--", case["command"]],
        env=env,
        cwd=cwd,
        capture_output=True,
        text=True,
        timeout=30,
        check=False,
    )
    return parse_output(result.stdout)


def cell(values):
    if not values:
        return "(none)"
    return "<br>".join(value.replace("|", "\\|") for value in values[:3])


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--pay-respects", required=True, type=Path)
    parser.add_argument("--no", default="target/release/no", type=Path)
    parser.add_argument("--output", default="target/pay-respects-report.md", type=Path)
    arguments = parser.parse_args()

    cases_dir = arguments.pay_respects.resolve() / "tests" / "cases"
    their_binary = (
        arguments.pay_respects.resolve() / "target" / "release" / "pay-respects"
    )
    no_binary = arguments.no.resolve()
    if not their_binary.exists():
        sys.exit(f"missing {their_binary}, build the reference first")
    if not no_binary.exists():
        sys.exit(f"missing {no_binary}, build this project first")

    counts = {"first": 0, "any": 0, "none": 0}
    rows = []
    total = 0
    for path in sorted(cases_dir.iterdir()):
        if not path.is_file() or path.name == "index.md":
            continue
        # Each case sets up files, so it runs in its own directory.
        with tempfile.TemporaryDirectory() as workdir:
            case = read_case(path, workdir)
            if not case:
                continue
            # An empty error would make the tools rerun the command, which must
            # never happen while comparing cases. The sentinel keeps matching safe.
            case = dict(case, error=case["error"] or "(no error output)")
            theirs = pay_respects_suggestions(their_binary, case, workdir)
            ours = no_suggestions(no_binary, case, workdir)
        total += 1
        if theirs and ours and theirs[0] == ours[0]:
            counts["first"] += 1
        elif set(theirs) & set(ours):
            counts["any"] += 1
        else:
            counts["none"] += 1
        if theirs[:1] != ours[:1]:
            rows.append((case, theirs, ours))

    lines = [
        "# Pay-Respects comparison",
        "",
        f"{total} cases: {counts['first']} with the same first suggestion, "
        f"{counts['any']} overlapping, {counts['none']} disjoint.",
        "",
        "| Case | Command | Theirs | Ours |",
        "| --- | --- | --- | --- |",
    ]
    for case, theirs, ours in rows:
        lines.append(
            f"| {case['name']} | `{case['command'].replace('|', '\\|')}` "
            f"| {cell(theirs)} | {cell(ours)} |"
        )
    if not rows:
        lines.append("")
        lines.append("Every case agrees on the first suggestion.")

    arguments.output.parent.mkdir(parents=True, exist_ok=True)
    arguments.output.write_text("\n".join(lines) + "\n")
    print(f"wrote {arguments.output} ({len(rows)} differing first suggestions)")


if __name__ == "__main__":
    main()
