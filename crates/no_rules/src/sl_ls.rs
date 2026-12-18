use no_core::{Command, RuleDef};

pub const RULE: RuleDef = RuleDef::new("sl_ls", 1000, true, true, matches, corrections);

fn matches(command: &Command) -> bool {
    command.script == "sl"
}

fn corrections(_: &Command) -> Vec<String> {
    vec![String::from("ls")]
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
    fn matches_the_mistyped_listing() {
        assert!(matches(&command("sl")));
        assert!(!matches(&command("ls")));
    }

    #[test]
    fn swaps_to_ls() {
        assert_eq!(corrections(&command("sl")), vec!["ls"]);
    }
}
