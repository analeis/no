//! Spellchecks each component of a failed `cd`.

use std::path::{Path, PathBuf};

use no_core::{Command, Context, Files, RuleDef};

use crate::rules::shell::cd_mkdir;
use crate::support::{get_close_matches, is_app, restore_sudo, strip_sudo};

const MAX_ALLOWED_DIFF: f64 = 0.6;

/// The rule definition.
pub const RULE: RuleDef = RuleDef::new("cd_correction", 1000, true, true, matches, corrections);

fn sub_dirs(files: &dyn Files, parent: &Path) -> Vec<String> {
    files
        .read_dir(parent)
        .into_iter()
        .filter(|child| files.is_dir(&parent.join(child)))
        .collect()
}

fn matches(command: &Command, context: &Context) -> bool {
    let (command, _) = strip_sudo(command, context);
    is_app(&command, &["cd"])
        && command.script.starts_with("cd ")
        && command.output.as_deref().is_some_and(|output| {
            let output = output.to_lowercase();
            output.contains("no such file or directory")
                || output.contains("cd: can't cd to")
                || output.contains("does not exist")
        })
}

fn corrections(command: &Command, context: &Context) -> Vec<String> {
    let (command, had_sudo) = strip_sudo(command, context);
    let Some(destination) = command.parts.get(1) else {
        return Vec::new();
    };

    let mut components: Vec<&str> = destination.split(['/', '\\']).collect();
    if components.last() == Some(&"") {
        components.pop();
    }
    let mut cwd = if components.first() == Some(&"") {
        components.remove(0);
        PathBuf::from(std::path::MAIN_SEPARATOR.to_string())
    } else {
        context.probes.files.current_dir()
    };

    for directory in components {
        match directory {
            "." => continue,
            ".." => {
                if let Some(parent) = cwd.parent() {
                    cwd = parent.to_path_buf();
                }
                continue;
            }
            _ => {}
        }

        let children = sub_dirs(context.probes.files, &cwd);
        let best = get_close_matches(
            directory,
            &children,
            context.config.general.num_close_matches,
            MAX_ALLOWED_DIFF,
        );
        match best.first() {
            Some(best) => cwd.push(best),
            None => return restore_sudo(cd_mkdir::corrections(&command, context), had_sudo),
        }
    }

    #[cfg(windows)]
    let path = cwd.display().to_string().replace('\\', "/");
    #[cfg(not(windows))]
    let path = cwd.display().to_string();

    restore_sudo(vec![format!("cd \"{path}\"")], had_sudo)
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::path::PathBuf;

    use super::{corrections, matches};
    use crate::test_support::{TestContext, TestFiles, command, context_with, with_context};

    fn setup() -> TestContext {
        TestContext {
            files: TestFiles {
                dirs: HashMap::from([
                    (
                        PathBuf::from("/"),
                        vec![String::from("foo"), String::from("bar")],
                    ),
                    (PathBuf::from("/foo"), vec![String::from("baz")]),
                    (PathBuf::from("/foo/baz"), Vec::new()),
                    (PathBuf::from("/bar"), Vec::new()),
                ]),
                cwd: PathBuf::from("/"),
                ..TestFiles::default()
            },
            ..TestContext::default()
        }
    }

    #[test]
    fn matches_cd_errors() {
        with_context(|context| {
            for (script, output) in [
                ("cd foo", "cd: foo: No such file or directory"),
                ("cd foo/bar/baz", "cd: foo: No such file or directory"),
                ("cd foo/bar/baz", "cd: can't cd to foo/bar/baz"),
                (
                    "cd /foo/bar/",
                    "cd: The directory \"/foo/bar/\" does not exist",
                ),
            ] {
                assert!(matches(&command(script, output), context), "{script}");
            }
            assert!(!matches(&command("cd foo", ""), context));
            assert!(!matches(&command("", ""), context));
        });
    }

    #[test]
    fn corrects_each_component() {
        let setup = setup();
        context_with(&setup, |context| {
            assert_eq!(
                corrections(&command("cd fo", "No such file or directory"), context),
                vec!["cd \"/foo\""]
            );
            assert_eq!(
                corrections(&command("cd foo/bz", "No such file or directory"), context),
                vec!["cd \"/foo/baz\""]
            );
        });
    }

    #[test]
    fn falls_back_to_mkdir() {
        let setup = setup();
        context_with(&setup, |context| {
            assert_eq!(
                corrections(&command("cd missing", "No such file or directory"), context),
                vec!["mkdir -p missing && cd missing"]
            );
        });
    }
}
