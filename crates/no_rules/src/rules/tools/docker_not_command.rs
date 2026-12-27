//! Suggests similar docker commands.

use no_core::{Command, Context, RuleDef};

use crate::support::{is_app, replace_command, restore_sudo, strip_sudo};

/// The rule definition.
pub const RULE: RuleDef =
    RuleDef::new("docker_not_command", 1000, true, true, matches, corrections);

// Built-in command names provide a fallback when the error has no usage list.
const COMMANDS: &str = "attach build builder commit config container context cp create diff events exec export history image images import info inspect kill load login logout logs network node pause plugin port ps pull push rename restart rm rmi run save search secret service stack start stats stop swarm system tag top trust unpause update version volume wait";

fn wrong_command(output: &str) -> Option<&str> {
    let (_, tail) = output.split_once("docker: '")?;
    let (name, _) = tail.split_once("' is not a docker command")?;
    Some(name)
}

fn usage_commands(output: &str) -> Vec<String> {
    output
        .lines()
        .skip_while(|line| *line != "Commands:")
        .skip(1)
        .take_while(|line| !line.trim().is_empty())
        .filter_map(|line| line.split_whitespace().next())
        .map(String::from)
        .collect()
}

fn matches(command: &Command, context: &Context) -> bool {
    let (command, _) = strip_sudo(command, context);
    is_app(&command, &["docker"])
        && command.output.as_deref().is_some_and(|output| {
            output.contains("is not a docker command") || output.contains("Usage:\tdocker")
        })
}

fn corrections(command: &Command, context: &Context) -> Vec<String> {
    let (command, had_sudo) = strip_sudo(command, context);
    let Some(output) = command.output.as_deref() else {
        return Vec::new();
    };
    let (broken, candidates) = if let Some(broken) = wrong_command(output) {
        (
            broken,
            COMMANDS.split_whitespace().map(String::from).collect(),
        )
    } else {
        let Some(broken) = command.parts.get(2) else {
            return Vec::new();
        };
        (broken.as_str(), usage_commands(output))
    };
    restore_sudo(
        replace_command(
            &command.script,
            broken,
            &candidates,
            context.config.general.num_close_matches,
        ),
        had_sudo,
    )
}

#[cfg(test)]
mod tests {
    use super::{corrections, matches};
    use crate::test_support::{command, with_context};

    const USAGE: &str = "\nUsage:\tdocker swarm COMMAND\n\nCommands:\n  ca          Display and rotate the root CA\n  init        Initialize a swarm\n  join        Join a swarm as a node or manager\n";

    #[test]
    fn matches_a_wrong_docker_command() {
        with_context(|context| {
            assert!(matches(
                &command(
                    "docker pes",
                    "docker: 'pes' is not a docker command.\nSee 'docker --help'."
                ),
                context
            ));
        });
    }

    #[test]
    fn suggests_the_usage_subcommands() {
        with_context(|context| {
            assert_eq!(
                corrections(&command("docker swarm int", USAGE), context),
                ["docker swarm init", "docker swarm join"]
            );
        });
    }
}
