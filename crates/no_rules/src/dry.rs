use no_core::{Command, RuleDef};

pub const RULE: RuleDef = RuleDef::new("dry", 900, true, true, matches, corrections);

fn matches(command: &Command) -> bool {
    command.parts.len() >= 2 && command.parts[0] == command.parts[1]
}

fn corrections(command: &Command) -> Vec<String> {
    vec![command.parts[1..].join(" ")]
}

#[cfg(test)]
mod tests {
    use super::{corrections, matches};
    use no_core::Command;

    fn command(script: &str) -> Command {
        Command::new(
            script,
            Some(String::new()),
            script.split_whitespace().map(String::from).collect(),
        )
    }

    #[test]
    fn matches_a_repeated_word() {
        assert!(matches(&command("cd cd foo")));
        assert!(matches(&command("git git push origin/master")));
        assert!(!matches(&command("git push")));
    }

    #[test]
    fn removes_the_repetition() {
        assert_eq!(corrections(&command("cd cd foo")), vec!["cd foo"]);
        assert_eq!(
            corrections(&command("git git push origin/master")),
            vec!["git push origin/master"]
        );
    }
}
