import json
from pathlib import Path

import compare_pay_respects
import harvest_reference
import rule_backlog


def write(path: Path, text: str) -> Path:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text)
    return path


def test_ported_rules_reads_the_implemented_section(tmp_path):
    document = write(
        tmp_path / "RULES.md",
        "# Rules\n\n## Implemented\n\n* `dry`\n* `git_push`\n\n## Pending\n\n* `sudo`\n",
    )
    assert rule_backlog.ported_rules(document) == {"dry", "git_push"}


def test_fixture_cases_sums_match_and_corrections(tmp_path):
    write(
        tmp_path / "rules" / "dry.json",
        json.dumps({"rule": "dry", "match": [{}], "get_new_command": [{}, {}]}),
    )
    write(
        tmp_path / "rules" / "sudo.json",
        json.dumps({"rule": "sudo", "match": [{}], "get_new_command": [{}]}),
    )
    assert rule_backlog.fixture_cases(tmp_path / "rules") == {"dry": 3, "sudo": 2}


def test_comparison_apps_counts_report_rows(tmp_path):
    report = write(
        tmp_path / "report.md",
        "| Case | Command | Theirs | Ours |\n"
        "| --- | --- | --- | --- |\n"
        "| One | `git push` | a | b |\n"
        "| Two | `git rm dir` | c | d |\n"
        "| Three | `apt-get search` | e | f |\n",
    )
    assert rule_backlog.comparison_apps(report) == {"git": 2, "apt-get": 1}
    assert rule_backlog.comparison_apps(tmp_path / "missing.md") == {}


def test_parse_output_splits_the_separator():
    assert compare_pay_respects.parse_output("one<PR_BR>two\n\nthree\n") == [
        "one",
        "two",
        "three",
    ]


def test_cell_formats_and_escapes():
    assert compare_pay_respects.cell([]) == "(none)"
    assert compare_pay_respects.cell(["a|b", "c"]) == "a\\|b<br>c"


def test_read_case_sources_the_file_in_a_workdir(tmp_path):
    workdir = tmp_path / "work"
    workdir.mkdir()
    case = write(
        tmp_path / "case",
        'case="Example"\ncommand="git psuh"\nerror="not a git command"\n'
        'expect="git push"\ntouch made-by-setup\n',
    )

    fields = compare_pay_respects.read_case(case, workdir)
    assert fields == {
        "name": "Example",
        "command": "git psuh",
        "error": "not a git command",
        "expect": "git push",
    }
    assert (workdir / "made-by-setup").exists()
    assert not (tmp_path / "made-by-setup").exists()


def test_normalize_handles_sequences_and_scalars():
    assert harvest_reference.normalize("text") == "text"
    assert harvest_reference.normalize(True) is True
    assert harvest_reference.normalize(None) is None
    assert harvest_reference.normalize(["a", "b"]) == ["a", "b"]
    assert harvest_reference.normalize(iter(["a", "b"])) == ["a", "b"]


def test_recorder_deduplicates_and_dumps(tmp_path, monkeypatch):
    monkeypatch.setattr(harvest_reference, "current_shell_name", lambda: "Generic")
    recorder = harvest_reference.Recorder()

    class Command:
        script = "git psuh"
        output = "not a git command"

    recorder.record("git_push", "match", Command(), True)
    recorder.record("git_push", "match", Command(), True)
    recorder.record("git_push", "match", Command(), False)

    recorder.dump(tmp_path, "abc123")
    data = json.loads((tmp_path / "git_push.json").read_text())
    assert data["rule"] == "git_push"
    assert data["reference"] == "abc123"
    assert len(data["match"]) == 2
    assert [case["result"] for case in data["match"]] == [True, False]
