use no_core::{Command, RuleDef};

pub const RULE: RuleDef = RuleDef::new("sudo", 1000, true, true, matches, corrections);

const PATTERNS: &[&str] = &[
    "permission denied",
    "eacces",
    "pkg: insufficient privileges",
    "you cannot perform this operation unless you are root",
    "non-root users cannot",
    "operation not permitted",
    "not super-user",
    "superuser privilege",
    "root privilege",
    "this command has to be run under the root user.",
    "this operation requires root.",
    "requested operation requires superuser privilege",
    "must be run as root",
    "must run as root",
    "must be superuser",
    "must be root",
    "need to be root",
    "need root",
    "needs to be run as root",
    "only root can ",
    "you don't have access to the history db.",
    "authentication is required",
    "edspermissionerror",
    "you don't have write permissions",
    "use `sudo`",
    "sudorequirederror",
    "error: insufficient privileges",
    "updatedb: can not open a temporary file",
];

fn matches(command: &Command) -> bool {
    let starts_with_sudo = command.parts.first().is_some_and(|part| part == "sudo");
    let chained = command.parts.iter().any(|part| part == "&&");
    if starts_with_sudo && !chained {
        return false;
    }

    let Some(output) = command.output.as_deref() else {
        return false;
    };
    let output = output.to_lowercase();
    PATTERNS.iter().any(|pattern| output.contains(pattern))
}

fn corrections(command: &Command) -> Vec<String> {
    if command.script.contains("&&") {
        let parts: Vec<&str> = command
            .parts
            .iter()
            .filter(|part| part.as_str() != "sudo")
            .map(String::as_str)
            .collect();
        vec![format!("sudo sh -c \"{}\"", parts.join(" "))]
    } else if command.script.contains('>') {
        vec![format!(
            "sudo sh -c \"{}\"",
            command.script.replace('"', "\\\"")
        )]
    } else {
        vec![format!("sudo {}", command.script)]
    }
}

#[cfg(test)]
mod tests {
    use super::{corrections, matches};
    use no_core::Command;

    fn command(script: &str, output: &str) -> Command {
        Command::new(
            script,
            Some(output.to_string()),
            script.split_whitespace().map(String::from).collect(),
        )
    }

    #[test]
    fn matches_permission_errors() {
        for output in [
            "Permission denied",
            "permission denied",
            "npm ERR! Error: EACCES, unlink",
            "requested operation requires superuser privilege",
            "need to be root",
            "shutdown: NOT super-user",
            "updatedb: can not open a temporary file for `/var/lib/mlocate/mlocate.db",
            "You don't have access to the history DB.",
        ] {
            assert!(matches(&command("", output)), "{output}");
        }
    }

    #[test]
    fn does_not_match_without_an_error() {
        assert!(!matches(&command("", "")));
        assert!(!matches(&command("sudo ls", "Permission denied")));
    }

    #[test]
    fn prefixes_sudo() {
        assert_eq!(corrections(&command("ls", "")), vec!["sudo ls"]);
    }

    #[test]
    fn wraps_redirections() {
        assert_eq!(
            corrections(&command("echo a > b", "")),
            vec!["sudo sh -c \"echo a > b\""]
        );
        assert_eq!(
            corrections(&command("echo \"a\" >> b", "")),
            vec!["sudo sh -c \"echo \\\"a\\\" >> b\""]
        );
    }

    #[test]
    fn wraps_chained_commands() {
        assert_eq!(
            corrections(&command("mkdir && touch a", "")),
            vec!["sudo sh -c \"mkdir && touch a\""]
        );
    }
}
