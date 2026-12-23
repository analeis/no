use std::collections::HashSet;

use crate::{Command, Context, Correction, Rule};

/// Runs every enabled rule and returns the corrections in priority order,
/// without duplicates.
#[must_use]
pub fn correct(command: &Command, rules: &[&dyn Rule], context: &Context) -> Vec<Correction> {
    let mut corrections = Vec::new();

    for rule in rules {
        if !context.config.is_rule_enabled(*rule) {
            continue;
        }
        if rule.requires_output() && !command.has_output() {
            continue;
        }
        if !rule.matches(command, context) {
            continue;
        }
        let priority = context.config.priority(*rule);
        for (index, script) in rule.corrections(command, context).into_iter().enumerate() {
            if script.trim().is_empty() {
                continue;
            }
            let multiplier = i32::try_from(index + 1).unwrap_or(i32::MAX);
            corrections.push(Correction::new(
                script,
                multiplier.saturating_mul(priority),
                rule.name(),
            ));
        }
    }

    corrections.sort_by_key(|correction| correction.priority);

    let mut seen = HashSet::new();
    corrections.retain(|correction| seen.insert(correction.script.clone()));

    if context.config.general.validate {
        corrections.retain(|correction| crate::validation::is_valid(&correction.script, context));
    }

    corrections
}

/// Reorders corrections by how often their command appears in history.
/// Priority always wins; history only breaks ties.
#[must_use]
pub fn rank_by_history(mut corrections: Vec<Correction>, context: &Context) -> Vec<Correction> {
    let history = context.probes.history.lines();
    corrections.sort_by_key(|correction| {
        let head: Vec<&str> = correction.script.split(' ').take(2).collect();
        let hits = history
            .iter()
            .filter(|line| {
                let mut words = line.split(' ');
                head.iter().all(|word| words.next() == Some(*word))
            })
            .count();
        (correction.priority, std::cmp::Reverse(hits))
    });
    corrections
}

#[cfg(test)]
mod tests {
    use super::{correct, rank_by_history};
    use crate::test_support::{TestFiles, TestHistory, TestResolver, TestShell};
    use crate::{Command, Config, Context, Correction, Probes, RuleDef};

    fn refs(rules: &[RuleDef]) -> Vec<&dyn crate::Rule> {
        rules.iter().map(|rule| rule as &dyn crate::Rule).collect()
    }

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
        corrections: fn(&Command, &Context) -> Vec<String>,
    ) -> RuleDef {
        fn matches(_: &Command, _: &Context) -> bool {
            true
        }
        RuleDef::new(name, priority, true, requires_output, matches, corrections)
    }

    fn first(_: &Command, _: &Context) -> Vec<String> {
        vec![String::from("a"), String::from("b")]
    }

    fn second(_: &Command, _: &Context) -> Vec<String> {
        vec![String::from("b"), String::from("c")]
    }

    fn with_context<R>(config: &Config, f: impl FnOnce(&Context) -> R) -> R {
        let shell = TestShell;
        let resolver = TestResolver(Vec::new());
        let aliases = std::collections::HashMap::new();
        let history = TestHistory(Vec::new());
        let history_cache = crate::HistoryCache::default();
        let files = TestFiles::default();
        f(&Context {
            shell: &shell,
            config,
            probes: Probes {
                resolver: &resolver,
                aliases: &aliases,
                history: &history,

                history_cache: &history_cache,
                files: &files,
            },
        })
    }

    fn unvalidated() -> Config {
        let mut config = Config::default();
        config.general.validate = false;
        config
    }

    #[test]
    fn orders_by_priority_and_removes_duplicates() {
        let rules = [
            rule("first", 1000, false, first),
            rule("second", 900, false, second),
        ];
        let config = unvalidated();
        let corrections = with_context(&config, |context| {
            correct(&command("x", None), &refs(&rules), context)
        });
        let scripts: Vec<&str> = corrections.iter().map(|c| c.script.as_str()).collect();
        assert_eq!(scripts, vec!["b", "a", "c"]);
    }

    #[test]
    fn skips_rules_that_need_output() {
        let rules = [rule("needs", 1000, true, first)];
        let config = unvalidated();
        with_context(&config, |context| {
            assert_eq!(
                correct(&command("x", None), &refs(&rules), context),
                Vec::new()
            );
            assert_eq!(
                correct(&command("x", Some("out")), &refs(&rules), context).len(),
                2
            );
        });
    }

    #[test]
    fn respects_excluded_rules() {
        let mut config = unvalidated();
        config.rules.excluded = vec![String::from("first")];
        let rules = [rule("first", 1000, false, first)];
        with_context(&config, |context| {
            assert_eq!(
                correct(&command("x", None), &refs(&rules), context),
                Vec::new()
            );
        });
    }

    #[test]
    fn drops_corrections_that_cannot_run() {
        let shell = TestShell;
        let config = Config::default();
        let resolver = TestResolver(vec![String::from("a")]);
        let aliases = std::collections::HashMap::new();
        let history = TestHistory(Vec::new());
        let history_cache = crate::HistoryCache::default();
        let files = TestFiles::default();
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
        let rules = [rule("first", 1000, false, first)];
        let corrections = correct(&command("x", None), &refs(&rules), &context);
        let scripts: Vec<&str> = corrections.iter().map(|c| c.script.as_str()).collect();
        assert_eq!(scripts, vec!["a"]);
    }

    fn with_history<R>(lines: Vec<String>, f: impl FnOnce(&Context) -> R) -> R {
        let shell = TestShell;
        let config = Config::default();
        let resolver = TestResolver(Vec::new());
        let aliases = std::collections::HashMap::new();
        let history = TestHistory(lines);
        let files = TestFiles::default();
        f(&Context {
            shell: &shell,
            config: &config,
            probes: Probes {
                resolver: &resolver,
                aliases: &aliases,
                history: &history,
                history_cache: &crate::HistoryCache::default(),
                files: &files,
            },
        })
    }

    fn correction(script: &str, priority: i32) -> Correction {
        Correction::new(script, priority, "test")
    }

    #[test]
    fn history_breaks_priority_ties() {
        with_history(
            vec![String::from("git pull"), String::from("git pull")],
            |context| {
                let ranked = rank_by_history(
                    vec![correction("git push", 1000), correction("git pull", 1000)],
                    context,
                );
                assert_eq!(ranked[0].script, "git pull");
            },
        );
    }

    #[test]
    fn priority_beats_history() {
        with_history(
            vec![String::from("git push"), String::from("git push")],
            |context| {
                let ranked = rank_by_history(
                    vec![correction("git push", 2000), correction("git pull", 1000)],
                    context,
                );
                assert_eq!(ranked[0].script, "git pull");
            },
        );
    }
}
