use std::path::Path;

use crate::Context;

const PRIVILEGE_PREFIXES: &[&str] = &["sudo", "doas"];

/// Returns true when the first executable of the correction can run in the
/// current context.
#[must_use]
pub fn is_valid(correction: &str, context: &Context) -> bool {
    let parts = context.shell.split(correction);
    let Some(executable) = first_executable(&parts) else {
        return false;
    };

    if executable.contains('/') || executable.contains('\\') {
        return Path::new(executable).exists();
    }

    context.executables.contains(executable)
        || context.shell.builtins().contains(&executable)
        || context.aliases.contains_key(executable)
}

fn first_executable(parts: &[String]) -> Option<&str> {
    for part in parts {
        let part = part.as_str();
        if is_env_assignment(part) || PRIVILEGE_PREFIXES.contains(&part) {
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
    use std::collections::{HashMap, HashSet};

    use super::is_valid;
    use crate::{Config, Context, Shell};

    struct TestShell;

    impl Shell for TestShell {
        fn name(&self) -> &'static str {
            "test"
        }

        fn split(&self, script: &str) -> Vec<String> {
            script.split_whitespace().map(String::from).collect()
        }

        fn quote(&self, value: &str) -> String {
            value.to_string()
        }

        fn and(&self, left: &str, right: &str) -> String {
            format!("{left} && {right}")
        }

        fn init_script(&self, _binary: &str, _alias: &str) -> String {
            String::new()
        }

        fn inline_script(&self, _binary: &str) -> String {
            String::new()
        }
    }

    fn check(correction: &str, executables: &[&str], aliases: &[&str]) -> bool {
        let shell = TestShell;
        let config = Config::default();
        let executables: HashSet<String> = executables
            .iter()
            .map(|value| (*value).to_string())
            .collect();
        let aliases: HashMap<String, String> = aliases
            .iter()
            .map(|value| ((*value).to_string(), String::new()))
            .collect();
        let context = Context {
            shell: &shell,
            config: &config,
            executables: &executables,
            aliases: &aliases,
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
        assert!(!check("sudo missing", &["cargo"], &[]));
    }

    #[test]
    fn rejects_unknown_commands() {
        assert!(!check("definitely_missing --flag", &["cargo"], &[]));
        assert!(!check("", &[], &[]));
    }
}
