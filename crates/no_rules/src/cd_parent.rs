use no_core::{Command, RuleDef};

pub const RULE: RuleDef = RuleDef::new("cd_parent", 1000, true, true, matches, corrections);

fn matches(command: &Command) -> bool {
    command.script == "cd.."
}

fn corrections(_: &Command) -> Vec<String> {
    vec![String::from("cd ..")]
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
    fn matches_the_joined_form() {
        assert!(matches(&command("cd..", "cd..: command not found")));
        assert!(!matches(&command("", "")));
        assert!(!matches(&command("cd ..", "")));
    }

    #[test]
    fn adds_the_missing_space() {
        assert_eq!(corrections(&command("cd..", "")), vec!["cd .."]);
    }
}
