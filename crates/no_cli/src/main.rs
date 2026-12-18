mod selector;

use std::io::IsTerminal;
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Duration;

use clap::{Parser, ValueEnum};
use no_core::{Command, Config, Context};
use no_shells::{ARGUMENT_PLACEHOLDER, detect};

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum Mode {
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
}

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
    /// Include the inline correction binding with the alias
    #[arg(long = "inline")]
    inline: bool,
    /// Print debug details to stderr
    #[arg(short = 'd', long = "debug")]
    debug: bool,
    /// Mode used by shell functions
    #[arg(long = "mode", value_enum, default_value = "suggest", hide = true)]
    mode: Mode,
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
        print!("{}", shell.init_script("no", name));
        if cli.inline {
            print!("{}", shell.inline_script("no"));
        }
        return Ok(ExitCode::SUCCESS);
    }

    if cli.mode == Mode::CommandNotFound {
        eprintln!("no: command not found mode is not supported yet");
        return Ok(ExitCode::from(2));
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
    let output = if cli.mode == Mode::Inline {
        // Inline mode has no output, but rules that only read the script
        // should still run. Output dependent rules simply see an empty string.
        Some(String::new())
    } else {
        let prefix = std::env::var("NO_PREFIX").ok();
        let env: Vec<(String, String)> = config
            .general
            .env
            .iter()
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect();
        let chain = no_platform::OutputChain::new(vec![
            Box::new(no_platform::Provided),
            Box::new(no_platform::MultiplexerSource),
            Box::new(no_platform::Rerun),
        ]);
        let request = no_platform::OutputRequest {
            script: &script,
            parts: &parts,
            shell: shell.name(),
            timeout: Duration::from_secs(config.general.wait_command),
            slow_timeout: Duration::from_secs(config.general.wait_slow_command),
            slow_commands: config.general.slow_commands.as_slice(),
            blocking_commands: config.general.blocking_commands.as_slice(),
            prefix: prefix.as_deref(),
            env: &env,
        };
        chain.output(&request)
    };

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
        if cli.mode != Mode::Inline {
            eprintln!("no: no corrections found");
        }
        return Ok(if cli.mode == Mode::Inline {
            ExitCode::SUCCESS
        } else {
            ExitCode::from(1)
        });
    }

    match cli.mode {
        Mode::Echo => {
            for correction in &corrections {
                println!("{}", correction.script);
            }
        }
        Mode::Inline => {
            println!("{}", corrections[0].script);
        }
        Mode::Suggest | Mode::NoConfirm => {
            let confirm = cli.mode == Mode::Suggest
                && !cli.yes
                && config.general.require_confirmation
                && std::io::stdin().is_terminal();
            let index = if confirm {
                match selector::choose(&corrections)? {
                    Some(index) => index,
                    None => return Ok(ExitCode::from(1)),
                }
            } else {
                0
            };
            println!("{}", corrections[index].script);
        }
        Mode::CommandNotFound => unreachable!("handled before the pipeline"),
    }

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
