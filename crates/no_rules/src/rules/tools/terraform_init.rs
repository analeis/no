//! Initializes terraform before plan or apply.

use no_core::{Command, Context, RuleDef};

use crate::support::is_app;

/// The rule definition.
pub const RULE: RuleDef = RuleDef::new("terraform_init", 1000, true, true, matches, corrections);

fn matches(command: &Command, _: &Context) -> bool {
    is_app(command, &["terraform"])
        && command.output.as_deref().is_some_and(|output| {
            let output = output.to_lowercase();
            output.contains("this module is not yet installed")
                || output.contains("initialization required")
        })
}

fn corrections(command: &Command, context: &Context) -> Vec<String> {
    vec![context.shell.and("terraform init", &command.script)]
}

#[cfg(test)]
mod tests {
    use super::{corrections, matches};
    use crate::test_support::{command, with_context};

    #[test]
    fn matches_missing_initialization() {
        with_context(|context| {
            for (script, output) in [
                (
                    "terraform plan",
                    "Error: Initialization required. Please see the error message above.",
                ),
                (
                    "terraform plan",
                    "This module is not yet installed. Run \"terraform init\" to install all modules required by this configuration.",
                ),
                (
                    "terraform apply",
                    "Error: Initialization required. Please see the error message above.",
                ),
                (
                    "terraform apply",
                    "This module is not yet installed. Run \"terraform init\" to install all modules required by this configuration.",
                ),
            ] {
                assert!(matches(&command(script, output), context), "{script}");
            }
        });
    }

    #[test]
    fn ignores_working_commands() {
        with_context(|context| {
            for (script, output) in [
                ("terraform --version", "Terraform v0.12.2"),
                (
                    "terraform plan",
                    "No changes. Infrastructure is up-to-date.",
                ),
                (
                    "terraform apply",
                    "Apply complete! Resources: 0 added, 0 changed, 0 destroyed.",
                ),
            ] {
                assert!(!matches(&command(script, output), context), "{script}");
            }
        });
    }

    #[test]
    fn initializes_first() {
        with_context(|context| {
            assert_eq!(
                corrections(&command("terraform plan", ""), context),
                vec!["terraform init && terraform plan"]
            );
            assert_eq!(
                corrections(&command("terraform apply", ""), context),
                vec!["terraform init && terraform apply"]
            );
        });
    }
}
