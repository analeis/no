//! Starts vagrant before ssh or rdp.

use no_core::{Command, Context, RuleDef};

use crate::support::is_app;

/// The rule definition.
pub const RULE: RuleDef = RuleDef::new("vagrant_up", 1000, true, true, matches, corrections);

fn matches(command: &Command, _: &Context) -> bool {
    is_app(command, &["vagrant"])
        && command
            .output
            .as_deref()
            .is_some_and(|output| output.to_lowercase().contains("run `vagrant up`"))
}

fn corrections(command: &Command, context: &Context) -> Vec<String> {
    let machine = (command.parts.len() >= 3).then(|| command.parts[2].clone());
    let start_all = context.shell.and("vagrant up", &command.script);

    match machine {
        Some(machine) => vec![
            context
                .shell
                .and(&format!("vagrant up {machine}"), &command.script),
            start_all,
        ],
        None => vec![start_all],
    }
}

#[cfg(test)]
mod tests {
    use super::{corrections, matches};
    use crate::test_support::{command, with_context};

    const SSH: &str = "VM must be running to open SSH connection. Run `vagrant up`\nto start the virtual machine.";
    const RDP: &str = "VM must be created before running this command. Run `vagrant up` first.";

    #[test]
    fn matches_a_stopped_machine() {
        with_context(|context| {
            for (script, output) in [
                ("vagrant ssh", SSH),
                ("vagrant ssh devbox", SSH),
                ("vagrant rdp", RDP),
                ("vagrant rdp devbox", RDP),
            ] {
                assert!(matches(&command(script, output), context), "{script}");
            }
        });
    }

    #[test]
    fn ignores_other_errors() {
        with_context(|context| {
            for (script, output) in [
                ("vagrant ssh", ""),
                (
                    "vagrant ssh jeff",
                    "The machine with the name 'jeff' was not found configured for this Vagrant environment.",
                ),
                ("", ""),
            ] {
                assert!(!matches(&command(script, output), context), "{script}");
            }
        });
    }

    #[test]
    fn starts_the_machine() {
        with_context(|context| {
            assert_eq!(
                corrections(&command("vagrant ssh", SSH), context),
                vec!["vagrant up && vagrant ssh"]
            );
            assert_eq!(
                corrections(&command("vagrant ssh devbox", SSH), context),
                vec![
                    "vagrant up devbox && vagrant ssh devbox",
                    "vagrant up && vagrant ssh devbox"
                ]
            );
        });
    }
}
