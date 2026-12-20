use std::path::Path;

use crate::Context;

const PREFIXES: &[&str] = &[
    "sudo", "doas", "env", "time", "command", "builtin", "nohup", "nice", "!",
];

/// Returns true when the first executable of the correction can run in the
/// current context.
#[must_use]
pub fn is_valid(correction: &str, context: &Context) -> bool {
    let parts = context.shell.split(correction);
    let Some(executable) = first_executable(&parts) else {
        return false;
    };

    if executable.contains('/') || executable.contains('\\') {
        return context.probes.files.exists(Path::new(executable));
    }

    context.probes.resolver.resolves(executable)
        || context.shell.builtins().contains(&executable)
        || context.probes.aliases.contains_key(executable)
}

fn first_executable(parts: &[String]) -> Option<&str> {
    for part in parts {
        let part = part.as_str();
        if is_env_assignment(part) || PREFIXES.contains(&part) {
            continue;
        }
        if is_operator(part) {
            return None;
        }
        return Some(part);
    }
    None
}

fn is_env_assignment(part: &str) -> bool {
    let Some((name, _)) = part.split_once('=') else {
        return false;
    };
    !name.is_empty()
        && name.starts_with(|character: char| character.is_ascii_alphabetic() || character == '_')
        && name
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || character == '_')
}

fn is_operator(part: &str) -> bool {
    matches!(part, "&&" | "||" | ";" | "|" | "&")
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::is_valid;
    use crate::test_support::{TestFiles, TestHistory, TestResolver, TestShell};
    use crate::{Config, Context, Probes};

    fn check(correction: &str, executables: &[&'static str], aliases: &[&str]) -> bool {
        let shell = TestShell;
        let config = Config::default();
        let resolver = TestResolver(
            executables
                .iter()
                .map(|value| (*value).to_string())
                .collect(),
        );
        let history = TestHistory(Vec::new());
        let history_cache = crate::HistoryCache::default();
        let files = TestFiles {
            files: std::collections::HashSet::from([std::path::PathBuf::from("./Cargo.toml")]),
            ..TestFiles::default()
        };
        let aliases: HashMap<String, String> = aliases
            .iter()
            .map(|value| ((*value).to_string(), String::new()))
            .collect();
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
        is_valid(correction, &context)
    }

    #[test]
    fn accepts_known_executables() {
        assert!(check("cargo test", &["cargo"], &[]));
    }

    #[test]
    fn accepts_builtins() {
        assert!(check("cd /tmp", &[], &[]));
    }

    #[test]
    fn accepts_aliases() {
        assert!(check("gco main", &[], &["gco"]));
    }

    #[test]
    fn accepts_existing_paths() {
        assert!(check("./Cargo.toml", &[], &[]));
        assert!(!check("./missing_file", &[], &[]));
    }

    #[test]
    fn looks_past_prefixes() {
        assert!(check("sudo cargo test", &["cargo"], &[]));
        assert!(check("FOO=bar cargo test", &["cargo"], &[]));
        assert!(check("env FOO=bar cargo test", &["cargo"], &[]));
        assert!(check("time cargo test", &["cargo"], &[]));
        assert!(check("nohup cargo test", &["cargo"], &[]));
        assert!(check("! cargo test", &["cargo"], &[]));
        assert!(!check("sudo missing", &["cargo"], &[]));
    }

    #[test]
    fn rejects_unknown_commands() {
        assert!(!check("definitely_missing --flag", &["cargo"], &[]));
        assert!(!check("", &[], &[]));
    }
}
