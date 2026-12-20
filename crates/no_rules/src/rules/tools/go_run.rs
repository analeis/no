//! Adds the `.go` extension to `go run`.

use no_core::{Command, Context, RuleDef};

use crate::support::is_app;

/// The rule definition.
pub const RULE: RuleDef = RuleDef::new("go_run", 1000, true, true, matches, corrections);

fn matches(command: &Command, _: &Context) -> bool {
    is_app(command, &["go"])
        && command.script.starts_with("go run ")
        && std::path::Path::new(&command.script)
            .extension()
            .is_none_or(|extension| extension != "go")
}

fn corrections(command: &Command, _: &Context) -> Vec<String> {
    vec![format!("{}.go", command.script)]
}

#[cfg(test)]
mod tests {
    use super::{corrections, matches};
    use crate::test_support::{command, with_context};

    #[test]
    fn matches_go_run_without_extension() {
        with_context(|context| {
            assert!(matches(&command("go run foo", ""), context));
            assert!(matches(&command("go run bar", ""), context));
            assert!(!matches(&command("go build foo", ""), context));
            assert!(!matches(&command("go run foo.go", ""), context));
        });
    }

    #[test]
    fn appends_the_extension() {
        with_context(|context| {
            assert_eq!(
                corrections(&command("go run foo", ""), context),
                vec!["go run foo.go"]
            );
        });
    }
}
