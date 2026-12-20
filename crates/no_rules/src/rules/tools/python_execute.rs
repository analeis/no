//! Adds the `.py` extension when running a module.

use no_core::{Command, Context, RuleDef};

use crate::support::is_app;

/// The rule definition.
pub const RULE: RuleDef = RuleDef::new("python_execute", 1000, true, true, matches, corrections);

fn matches(command: &Command, _: &Context) -> bool {
    is_app(command, &["python"])
        && std::path::Path::new(&command.script)
            .extension()
            .is_none_or(|extension| extension != "py")
}

fn corrections(command: &Command, _: &Context) -> Vec<String> {
    vec![format!("{}.py", command.script)]
}

#[cfg(test)]
mod tests {
    use super::{corrections, matches};
    use crate::test_support::{command, with_context};

    #[test]
    fn matches_python_without_the_extension() {
        with_context(|context| {
            assert!(matches(&command("python foo", "No such file"), context));
            assert!(!matches(&command("python foo.py", ""), context));
            assert!(!matches(&command("ls foo", ""), context));
        });
    }

    #[test]
    fn appends_the_extension() {
        with_context(|context| {
            assert_eq!(
                corrections(&command("python foo", ""), context),
                vec!["python foo.py"]
            );
        });
    }
}
