mod selector;

use std::io::IsTerminal;
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Duration;

use clap::Parser;
use no_core::{Command, Config, Context};
use no_shells::{ARGUMENT_PLACEHOLDER, detect};

#[derive(Debug, Parser)]
#[command(name = "no", version, about = "Correct your previous command.")]
struct Cli {
    /// Print the shell function for the current shell
    #[arg(
        short = 'a',
        long = "alias",
        value_name = "name",
        num_args = 0..=1,
        default_missing_value = "no"
    )]
    alias: Option<String>,
    /// Run the first correction without confirmation
    #[arg(short = 'y', long = "yes", alias = "yeah")]
    yes: bool,
    /// Print debug details to stderr
    #[arg(short = 'd', long = "debug")]
    debug: bool,
    /// Fix this command instead of the previous one
    #[arg(long = "force-command", hide = true)]
    force_command: Option<String>,
    /// Command to fix
    #[arg(
        value_name = "command",
        trailing_var_arg = true,
        allow_hyphen_values = true
    )]
    command: Vec<String>,
}

fn main() -> ExitCode {
    let cli = Cli::parse_from(command_line());
    match run(&cli) {
        Ok(code) => code,
        Err(error) => {
            eprintln!("no: {error}");
            ExitCode::from(1)
        }
    }
}

fn command_line() -> Vec<String> {
    let mut args: Vec<String> = std::env::args().collect();
    let binary = args.remove(0);
    let mut prepared = prepare(args);
    prepared.insert(0, binary);
    prepared
}

/// Moves the arguments after the placeholder to the front, and protects the
/// command arguments from the parser.
fn prepare(args: Vec<String>) -> Vec<String> {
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

fn run(cli: &Cli) -> Result<ExitCode, Box<dyn std::error::Error>> {
    let shell = detect();

    if let Some(name) = &cli.alias {
        print!("{}", shell.app_alias(name));
        return Ok(ExitCode::SUCCESS);
    }

    let config = Config::load(config_path().as_deref())?;
    let Some(script) = raw_command(cli) else {
        eprintln!("no: no command to fix");
        return Ok(ExitCode::from(1));
    };

    if cli.debug {
        eprintln!("no: fixing {script:?}");
    }

    let parts = shell.split(&script);
    let timeout = Duration::from_secs(config.general.wait_command);
    let output = capture_output(&script, timeout);

    if cli.debug {
        eprintln!("no: output {:?}", output.as_deref().unwrap_or("<none>"));
    }

    let command = Command::new(script, output, parts);
    let executables = no_platform::executables();
    let aliases = shell.parse_aliases(&std::env::var("NO_SHELL_ALIASES").unwrap_or_default());
    let context = Context {
        shell: shell.as_ref(),
        config: &config,
        executables: &executables,
        aliases: &aliases,
    };
    let corrections = no_core::pipeline::correct(&command, no_rules::rules(), &context);

    if corrections.is_empty() {
        eprintln!("no: no corrections found");
        return Ok(ExitCode::from(1));
    }

    let index =
        if cli.yes || !config.general.require_confirmation || !std::io::stdin().is_terminal() {
            0
        } else {
            match selector::choose(&corrections)? {
                Some(index) => index,
                None => return Ok(ExitCode::from(1)),
            }
        };

    println!("{}", corrections[index].script);
    Ok(ExitCode::SUCCESS)
}

fn config_path() -> Option<PathBuf> {
    dirs::config_dir().map(|dir| dir.join("no").join("config.toml"))
}

fn raw_command(cli: &Cli) -> Option<String> {
    if let Some(command) = &cli.force_command {
        return Some(command.clone());
    }
    if !cli.command.is_empty() {
        return Some(cli.command.join(" "));
    }

    let history = std::env::var("NO_HISTORY").ok()?;
    let alias = std::env::var("NO_ALIAS").unwrap_or_else(|_| String::from("no"));
    history
        .lines()
        .rev()
        .map(str::trim)
        .find(|line| !line.is_empty() && *line != alias && !line.starts_with(&format!("{alias} ")))
        .map(String::from)
}

#[cfg(unix)]
fn capture_output(script: &str, timeout: Duration) -> Option<String> {
    no_platform::capture("sh", &["-c", script], timeout)
        .ok()
        .flatten()
}

#[cfg(windows)]
fn capture_output(script: &str, timeout: Duration) -> Option<String> {
    no_platform::capture("cmd", &["/C", script], timeout)
        .ok()
        .flatten()
}

#[cfg(test)]
mod tests {
    use super::prepare;

    const PLACEHOLDER: &str = "NO_ARGUMENT_PLACEHOLDER";

    #[test]
    fn moves_the_arguments_after_the_placeholder() {
        assert_eq!(
            prepare(vec![
                String::from("-y"),
                String::from(PLACEHOLDER),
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
    fn keeps_leading_flags() {
        assert_eq!(prepare(vec![String::from("-y")]), vec!["-y"]);
    }
}
