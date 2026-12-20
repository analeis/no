//! Helpers for reading command history.

use no_core::{Command, Context};

/// Every command name the shell can run: executables plus aliases.
#[must_use]
pub fn get_all_executables(context: &Context) -> Vec<String> {
    let mut executables: Vec<String> = context.probes.resolver.executables().to_vec();
    executables.extend(context.probes.aliases.keys().cloned());
    executables
}

/// History lines that are worth reusing for a correction.
#[must_use]
pub fn get_valid_history_without_current<'a>(
    command: &Command,
    context: &'a Context,
) -> &'a [String] {
    context
        .probes
        .history_cache
        .valid(|| compute_valid_history(command, context))
}

fn compute_valid_history(command: &Command, context: &Context) -> Vec<String> {
    let alias = std::env::var("NO_ALIAS").unwrap_or_else(|_| String::from("no"));
    let builtins = context.shell.builtins();
    let history = context.probes.history.lines();

    // Resolve each distinct program once, not once per history line.
    let resolvable: std::collections::HashSet<&str> = history
        .iter()
        .filter_map(|line| line.split(' ').next())
        .collect::<std::collections::HashSet<_>>()
        .into_iter()
        .filter(|first| {
            context.probes.resolver.resolves(first)
                || context.probes.aliases.contains_key(*first)
                || builtins.contains(first)
        })
        .collect();

    let mut valid = Vec::new();
    let mut previous: Option<&str> = None;
    for line in history {
        if let Some(previous) = previous {
            if line != &alias {
                valid.push(previous.to_string());
            }
        }
        previous = Some(line);
    }
    if let Some(last) = previous {
        valid.push(last.to_string());
    }

    valid
        .into_iter()
        .filter(|line| {
            !line.starts_with(&alias)
                && line != &command.script
                && line
                    .split(' ')
                    .next()
                    .is_some_and(|first| resolvable.contains(first))
        })
        .collect()
}
