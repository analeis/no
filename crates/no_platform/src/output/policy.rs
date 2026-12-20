pub(super) fn is_slow(parts: &[String], slow_commands: &[String]) -> bool {
    executable(parts)
        .is_some_and(|executable| slow_commands.iter().any(|command| command == executable))
}

const PREFIXES: &[&str] = &[
    "sudo", "doas", "env", "time", "command", "builtin", "nohup", "nice",
];

fn executable_index(parts: &[String]) -> Option<usize> {
    let mut index = 0;
    while index < parts.len() {
        let part = parts[index].as_str();
        if is_env_assignment(part) || PREFIXES.contains(&part) {
            index += 1;
            continue;
        }
        return Some(index);
    }
    None
}

fn executable(parts: &[String]) -> Option<&str> {
    executable_index(parts).map(|index| parts[index].as_str())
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

const ALWAYS_BLOCKING: &[&str] = &[
    "vim", "nvim", "nano", "emacs", "less", "more", "top", "htop", "btop", "watch", "fzf", "tmux",
    "screen", "zellij", "ssh", "telnet", "su", "passwd", "visudo", "man",
];

const INTERACTIVE_WITHOUT_ARGS: &[&str] = &[
    "python", "python3", "node", "ruby", "irb", "lua", "sqlite3", "psql", "mysql", "bash", "zsh",
    "fish", "sh",
];

pub(super) fn is_blocking(parts: &[String], blocking_commands: &[String]) -> bool {
    let Some(index) = executable_index(parts) else {
        return false;
    };
    let executable = parts[index].as_str();
    if blocking_commands
        .iter()
        .any(|command| command == executable)
    {
        return true;
    }
    ALWAYS_BLOCKING.contains(&executable)
        || (parts.len() == index + 1 && INTERACTIVE_WITHOUT_ARGS.contains(&executable))
}

#[cfg(test)]
mod tests {
    use super::{is_blocking, is_slow};

    #[test]
    fn detects_slow_commands() {
        let slow = vec![String::from("gradle")];
        let parts = vec![String::from("gradle"), String::from("build")];
        assert!(is_slow(&parts, &slow));
        assert!(!is_slow(&[String::from("ls")], &slow));
        assert!(!is_slow(&[], &slow));
    }

    #[test]
    fn detects_blocking_commands() {
        assert!(is_blocking(&[String::from("vim")], &[]));
        assert!(is_blocking(
            &[String::from("sudo"), String::from("vim")],
            &[]
        ));
        assert!(is_blocking(&[String::from("python")], &[]));
        assert!(is_blocking(
            &[String::from("sudo"), String::from("python")],
            &[]
        ));
        assert!(!is_blocking(
            &[String::from("python"), String::from("script.py")],
            &[]
        ));
        assert!(is_blocking(
            &[String::from("my-editor")],
            &[String::from("my-editor")]
        ));
        assert!(!is_blocking(&[], &[]));
    }

    #[test]
    fn looks_past_prefixes_for_slow_commands() {
        let slow = vec![String::from("gradle")];
        assert!(is_slow(
            &[
                String::from("sudo"),
                String::from("gradle"),
                String::from("build")
            ],
            &slow
        ));
        assert!(is_slow(
            &[String::from("FOO=bar"), String::from("gradle")],
            &slow
        ));
    }
}
