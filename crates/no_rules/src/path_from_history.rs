use std::sync::LazyLock;

use no_core::{Command, Context, RuleDef};
use regex_lite::Regex;

use crate::support::{expanduser, get_valid_history_without_current, replace_argument};

static PATTERNS: LazyLock<Vec<Regex>> = LazyLock::new(|| {
    [
        r"no such file or directory: (.*)$",
        r"cannot access '(.*)': No such file or directory",
        r": (.*): No such file or directory",
        r"can't cd to (.*)$",
    ]
    .iter()
    .map(|pattern| Regex::new(pattern).expect("valid pattern"))
    .collect()
});

pub const RULE: RuleDef = RuleDef::new("path_from_history", 800, true, true, matches, corrections);

fn destination(command: &Command) -> Option<&str> {
    let output = command.output.as_deref()?;
    for pattern in PATTERNS.iter() {
        if let Some(found) = pattern
            .captures(output)
            .and_then(|captures| captures.get(1))
        {
            let found = found.as_str();
            if command.parts.iter().any(|part| part == found) {
                return Some(found);
            }
        }
    }
    None
}

fn matches(command: &Command, _: &Context) -> bool {
    destination(command).is_some()
}

fn corrections(command: &Command, context: &Context) -> Vec<String> {
    let Some(destination) = destination(command) else {
        return Vec::new();
    };

    let mut paths: Vec<(String, usize)> = Vec::new();
    for line in get_valid_history_without_current(command, context) {
        for parameter in context.shell.split(&line).into_iter().skip(1) {
            if !parameter.starts_with('/') && !parameter.starts_with('~') {
                continue;
            }
            let parameter = parameter
                .strip_suffix('/')
                .unwrap_or(&parameter)
                .to_string();
            if let Some(entry) = paths.iter_mut().find(|(path, _)| path == &parameter) {
                entry.1 += 1;
            } else {
                paths.push((parameter, 1));
            }
        }
    }
    paths.sort_by_key(|entry| std::cmp::Reverse(entry.1));

    paths
        .into_iter()
        .map(|(path, _)| path)
        .filter(|path| path.ends_with(destination) && context.files.exists(&expanduser(path)))
        .map(|path| replace_argument(&command.script, destination, &path))
        .collect()
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::{corrections, matches};
    use crate::support::expanduser;
    use crate::test_support::{TestContext, TestFiles, command, context_with};

    fn setup() -> TestContext {
        TestContext {
            history: vec![
                String::from("cd /opt/java"),
                String::from("ls /srv/project/"),
            ],
            executables: ["cd", "ls"].map(String::from).to_vec(),
            files: TestFiles {
                files: [PathBuf::from("/opt/java"), PathBuf::from("/srv/project")]
                    .into_iter()
                    .collect(),
                ..TestFiles::default()
            },
        }
    }

    #[test]
    fn matches_a_missing_path() {
        let setup = setup();
        context_with(&setup, |context| {
            assert!(matches(
                &command("ls project", "no such file or directory: project"),
                context
            ));
            assert!(matches(
                &command("cd project", "can't cd to project"),
                context
            ));
        });
    }

    #[test]
    fn ignores_other_errors() {
        let setup = setup();
        context_with(&setup, |context| {
            assert!(!matches(
                &command("myapp cats", "no such file or directory: project"),
                context
            ));
            assert!(!matches(&command("cd project", ""), context));
        });
    }

    #[test]
    fn suggests_paths_from_history() {
        let setup = setup();
        context_with(&setup, |context| {
            assert_eq!(
                corrections(
                    &command("ls project", "no such file or directory: project"),
                    context
                ),
                vec!["ls /srv/project"]
            );
            assert_eq!(
                corrections(&command("cd java", "can't cd to java"), context),
                vec!["cd /opt/java"]
            );
        });
    }

    #[test]
    fn expands_the_home_prefix() {
        if let Some(home) = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")) {
            assert_eq!(expanduser("~/work"), PathBuf::from(home).join("work"));
        }
        assert_eq!(expanduser("/absolute"), PathBuf::from("/absolute"));
    }
}
