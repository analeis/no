use std::collections::HashMap;
use std::path::PathBuf;

use no_core::{Command, Config, Context, Files, History, Probes, Resolver, RuleDef, Shell};
use no_shells::bash::Bash;
use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize)]
struct Fixture {
    rule: String,
    #[serde(rename = "match")]
    match_cases: Vec<Case>,
    get_new_command: Vec<Case>,
}

#[derive(Deserialize)]
struct Case {
    script: String,
    output: Option<String>,
    result: Value,
    shell: Option<String>,
}

struct NoExecutables;

impl Resolver for NoExecutables {
    fn resolves(&self, _: &str) -> bool {
        false
    }
}

struct EmptyHistory;

impl History for EmptyHistory {
    fn lines(&self) -> &[String] {
        &[]
    }
}

struct EmptyFiles;

impl Files for EmptyFiles {
    fn exists(&self, _: &std::path::Path) -> bool {
        false
    }

    fn is_dir(&self, _: &std::path::Path) -> bool {
        false
    }

    fn read_dir(&self, _: &std::path::Path) -> Vec<String> {
        Vec::new()
    }

    fn current_dir(&self) -> std::path::PathBuf {
        std::path::PathBuf::from("/")
    }
}

fn fixtures() -> PathBuf {
    PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/rules"))
}

/// Rules whose reference tests mock the environment, so the recorded results
/// cannot be replayed deterministically. See `docs/PARITY.md`.
const ENVIRONMENT_DEPENDENT: &[&str] = &[
    "has_exists_script",
    "history",
    "no_command",
    "path_from_history",
];

fn find(name: &str) -> Option<&'static RuleDef> {
    no_rules::rules().iter().find(|rule| rule.name == name)
}

fn supported(shell: Option<&str>) -> bool {
    matches!(shell, Some("Generic" | "Bash" | "Zsh") | None)
}

fn expected_corrections(result: &Value) -> Vec<String> {
    match result {
        Value::String(value) => vec![value.clone()],
        Value::Array(values) => values
            .iter()
            .filter_map(Value::as_str)
            .map(String::from)
            .collect(),
        Value::Null => Vec::new(),
        other => vec![other.to_string()],
    }
}

fn call<R>(f: impl FnOnce() -> R) -> Result<R, String> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).map_err(|_| String::from("panicked"))
}

#[test]
fn every_ported_rule_has_a_fixture() {
    for rule in no_rules::rules() {
        let path = fixtures().join(format!("{}.json", rule.name));
        assert!(path.exists(), "{} has no reference fixture", rule.name);
    }
}

#[test]
fn replays_the_reference_fixtures() {
    let shell = Bash;
    let config = Config::default();
    let resolver = NoExecutables;
    let aliases = HashMap::new();
    let history = EmptyHistory;
    let history_cache = no_core::HistoryCache::default();
    let files = EmptyFiles;
    let context = Context {
        shell: &shell,
        config: &config,
        probes: Probes {
            resolver: &resolver,
            aliases: &aliases,
            history: &history,

            history_cache: &history_cache,
            files: &files,
        },
    };

    let mut checked = 0;
    let mut divergences = Vec::new();

    for entry in std::fs::read_dir(fixtures()).unwrap() {
        let path = entry.unwrap().path();
        let fixture: Fixture =
            serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        let Some(rule) = find(&fixture.rule) else {
            continue;
        };
        if ENVIRONMENT_DEPENDENT.contains(&fixture.rule.as_str()) {
            continue;
        }

        for case in &fixture.match_cases {
            if !supported(case.shell.as_deref()) {
                continue;
            }
            checked += 1;
            let command =
                Command::new(&case.script, case.output.clone(), shell.split(&case.script));
            let expected = case.result.as_bool().unwrap_or(false);
            match call(|| (rule.matches)(&command, &context)) {
                Ok(actual) if actual == expected => {}
                Ok(actual) => divergences.push(format!(
                    "{} match {:?}: expected {expected}, got {actual}",
                    rule.name, case.script
                )),
                Err(error) => {
                    divergences.push(format!("{} match {:?}: {error}", rule.name, case.script));
                }
            }
        }

        for case in &fixture.get_new_command {
            if !supported(case.shell.as_deref()) {
                continue;
            }
            checked += 1;
            let command =
                Command::new(&case.script, case.output.clone(), shell.split(&case.script));
            let expected = expected_corrections(&case.result);
            match call(|| (rule.corrections)(&command, &context)) {
                Ok(actual) if actual == expected => {}
                Ok(actual) => divergences.push(format!(
                    "{} correction {:?}: expected {expected:?}, got {actual:?}",
                    rule.name, case.script
                )),
                Err(error) => divergences.push(format!(
                    "{} correction {:?}: {error}",
                    rule.name, case.script
                )),
            }
        }
    }

    assert!(checked > 0, "no reference cases were replayed");
    assert!(
        divergences.is_empty(),
        "{} of {checked} reference cases diverged:\n{}",
        divergences.len(),
        divergences.join("\n")
    );
}
