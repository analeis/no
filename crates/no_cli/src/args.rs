use clap::{Parser, ValueEnum};
use no_shells::ARGUMENT_PLACEHOLDER;

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Mode {
    /// Correct the previous command and ask before running
    Suggest,
    /// Correct the command in the current prompt buffer
    Inline,
    /// Print every correction, one per line
    Echo,
    /// Run the first correction without asking
    NoConfirm,
    /// Suggest from the command not found handler
    CommandNotFound,
    /// Emit ranked corrections for shell recovery
    Recover,
}

#[derive(Debug, Parser)]
#[command(name = "no", version, about = "Correct your previous command.")]
pub struct Cli {
    /// Print the shell function for the current shell
    #[arg(
        short = 'a',
        long = "alias",
        value_name = "name",
        num_args = 0..=1,
        default_missing_value = "no"
    )]
    pub alias: Option<String>,
    /// Run the first correction without confirmation
    #[arg(short = 'y', long = "yes", alias = "yeah")]
    pub yes: bool,
    /// Include the inline correction binding with the alias
    #[arg(long = "inline")]
    pub inline: bool,
    /// Key sequence for recovery, default C-x C-r
    #[arg(long = "key", value_name = "keys")]
    pub key: Option<String>,
    /// Print debug details to stderr
    #[arg(short = 'd', long = "debug")]
    pub debug: bool,
    /// Mode used by shell functions
    #[arg(long = "mode", value_enum, default_value = "suggest", hide = true)]
    pub mode: Mode,
    /// Fix this command instead of the previous one
    #[arg(long = "force-command", hide = true)]
    pub force_command: Option<String>,
    /// Command to fix
    #[arg(
        value_name = "command",
        trailing_var_arg = true,
        allow_hyphen_values = true
    )]
    pub command: Vec<String>,
}

pub fn command_line() -> Vec<String> {
    let mut args: Vec<String> = std::env::args().collect();
    let binary = args.remove(0);
    let mut prepared = prepare(args);
    prepared.insert(0, binary);
    prepared
}

/// Moves the arguments after the placeholder to the front, and protects the
/// command arguments from the parser.
fn prepare(args: Vec<String>) -> Vec<String> {
    if args.first().is_some_and(|arg| arg == "init") {
        // The trailing command argument would swallow our flags, so move a
        // key option in front of the positional arguments.
        if let Some(index) = args.iter().position(|arg| arg == "--key")
            && index + 1 < args.len()
        {
            let mut reordered = vec![String::from("--key"), args[index + 1].clone()];
            reordered.extend(args[..index].iter().cloned());
            reordered.extend(args[index + 2..].iter().cloned());
            return reordered;
        }
        return args;
    }

    if let Some(index) = args.iter().position(|arg| arg == ARGUMENT_PLACEHOLDER) {
        let before = args[..index].to_vec();
        let after = args[index + 1..].to_vec();
        let mut prepared = after;
        prepared.push(String::from("--"));
        prepared.extend(before);
        prepared
    } else if args
        .first()
        .is_some_and(|arg| !arg.starts_with('-') && arg != "--")
    {
        let mut prepared = vec![String::from("--")];
        prepared.extend(args);
        prepared
    } else {
        args
    }
}

#[cfg(test)]
mod tests {
    use super::prepare;
    use no_shells::ARGUMENT_PLACEHOLDER;

    #[test]
    fn moves_the_arguments_after_the_placeholder() {
        assert_eq!(
            prepare(vec![
                String::from("-y"),
                String::from(ARGUMENT_PLACEHOLDER),
                String::from("git"),
            ]),
            vec!["git", "--", "-y"]
        );
    }

    #[test]
    fn protects_a_plain_command() {
        assert_eq!(
            prepare(vec![String::from("git"), String::from("psuh")]),
            vec!["--", "git", "psuh"]
        );
    }

    #[test]
    fn keeps_init_arguments_for_the_parser() {
        assert_eq!(
            prepare(vec![
                String::from("init"),
                String::from("bash"),
                String::from("--key"),
                String::from("C-x C-r"),
            ]),
            vec!["--key", "C-x C-r", "init", "bash"]
        );
    }

    #[test]
    fn keeps_leading_flags() {
        assert_eq!(prepare(vec![String::from("-y")]), vec!["-y"]);
    }
}
