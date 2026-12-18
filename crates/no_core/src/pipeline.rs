use std::collections::HashSet;

use crate::{Command, Config, Correction, RuleDef};

/// Runs every enabled rule and returns the corrections in priority order,
/// without duplicates.
#[must_use]
pub fn correct(command: &Command, rules: &[RuleDef], config: &Config) -> Vec<Correction> {
    let mut corrections = Vec::new();

    for rule in rules {
        if !config.is_rule_enabled(rule) {
            continue;
        }
        if rule.requires_output && !command.has_output() {
            continue;
        }
        if !(rule.matches)(command) {
            continue;
        }
        let priority = config.priority(rule);
        for (index, script) in (rule.corrections)(command).into_iter().enumerate() {
            if script.trim().is_empty() {
                continue;
            }
            let multiplier = i32::try_from(index + 1).unwrap_or(i32::MAX);
            corrections.push(Correction::new(script, multiplier.saturating_mul(priority)));
        }
    }

    corrections.sort_by_key(|correction| correction.priority);

    let mut seen = HashSet::new();
    corrections.retain(|correction| seen.insert(correction.script.clone()));
    corrections
}

#[cfg(test)]
mod tests {
    use super::correct;
    use crate::{Command, Config, RuleDef};

    fn command(script: &str, output: Option<&str>) -> Command {
        Command::new(
            script,
            output.map(String::from),
            script.split_whitespace().map(String::from).collect(),
        )
    }

    fn rule(
        name: &'static str,
        priority: i32,
        requires_output: bool,
        corrections: fn(&Command) -> Vec<String>,
    ) -> RuleDef {
        fn matches(_: &Command) -> bool {
            true
        }
        RuleDef::new(name, priority, true, requires_output, matches, corrections)
    }

    fn first(_: &Command) -> Vec<String> {
        vec![String::from("a"), String::from("b")]
    }

    fn second(_: &Command) -> Vec<String> {
        vec![String::from("b"), String::from("c")]
    }

    #[test]
    fn orders_by_priority_and_removes_duplicates() {
        let rules = [
            rule("first", 1000, false, first),
            rule("second", 900, false, second),
        ];
        let corrections = correct(&command("x", None), &rules, &Config::default());
        let scripts: Vec<&str> = corrections.iter().map(|c| c.script.as_str()).collect();
        assert_eq!(scripts, vec!["b", "a", "c"]);
    }

    #[test]
    fn skips_rules_that_need_output() {
        let rules = [rule("needs", 1000, true, first)];
        assert_eq!(
            correct(&command("x", None), &rules, &Config::default()),
            Vec::new()
        );
        assert_eq!(
            correct(&command("x", Some("out")), &rules, &Config::default()).len(),
            2
        );
    }

    #[test]
    fn respects_excluded_rules() {
        let mut config = Config::default();
        config.rules.excluded = vec![String::from("first")];
        let rules = [rule("first", 1000, false, first)];
        assert_eq!(correct(&command("x", None), &rules, &config), Vec::new());
    }
}
