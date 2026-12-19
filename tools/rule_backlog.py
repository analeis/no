#!/usr/bin/env python3
"""Ranks unported rules by the reference cases harvested for them.

The optional comparison report adds a rough column: how many Pay Respects
cases mention the same app token as the rule. Use it as a signal, not a score.

Usage:

    uv run --no-project python tools/rule_backlog.py
"""

import argparse
import json
import re
from pathlib import Path


def ported_rules(document):
    text = Path(document).read_text()
    implemented = text.split("## Pending")[0]
    return set(re.findall(r"`([a-z0-9_.]+)`", implemented))


def fixture_cases(directory):
    cases = {}
    for path in Path(directory).glob("*.json"):
        data = json.loads(path.read_text())
        cases[data["rule"]] = len(data.get("match", [])) + len(
            data.get("get_new_command", [])
        )
    return cases


def comparison_apps(report):
    counts = {}
    path = Path(report)
    if not path.exists():
        return counts
    for line in path.read_text().splitlines():
        if not line.startswith("| ") or line.startswith("| ---") or line.startswith("| Case"):
            continue
        cells = [cell.strip() for cell in line.strip("|").split("|")]
        if len(cells) < 2:
            continue
        command = cells[1].strip("`").split()
        if command:
            app = command[0]
            counts[app] = counts.get(app, 0) + 1
    return counts


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--fixtures", default="fixtures/rules")
    parser.add_argument("--rules", default="docs/RULES.md")
    parser.add_argument("--report", default="target/pay-respects-report.md")
    parser.add_argument("--limit", type=int, default=25)
    arguments = parser.parse_args()

    ported = ported_rules(arguments.rules)
    cases = fixture_cases(arguments.fixtures)
    apps = comparison_apps(arguments.report)

    rows = []
    for rule, count in cases.items():
        if rule in ported:
            continue
        app = rule.split("_")[0]
        hits = sum(value for name, value in apps.items() if name.startswith(app))
        rows.append((count, hits, rule))
    rows.sort(reverse=True)

    print(f"{'cases':>5} {'cmp':>4}  rule")
    for count, hits, rule in rows[: arguments.limit]:
        print(f"{count:5d} {hits:4d}  {rule}")
    if not apps:
        print("\n(no comparison report, run tools/compare_pay_respects.py first)")


if __name__ == "__main__":
    main()
