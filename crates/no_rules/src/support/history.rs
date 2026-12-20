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
pub fn get_valid_history_without_current(command: &Command, context: &Context) -> Vec<String> {
    let alias = std::env::var("NO_ALIAS").unwrap_or_else(|_| String::from("no"));
    let builtins = context.shell.builtins();
    let history = context.probes.history.lines();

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
                && line.split(' ').next().is_some_and(|first| {
                    context.probes.resolver.resolves(first)
                        || context.probes.aliases.contains_key(first)
                        || builtins.contains(&first)
                })
        })
        .collect()
}
