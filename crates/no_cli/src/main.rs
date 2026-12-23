#![warn(missing_docs)]

//! The `no` command line interface.
mod args;
mod probes;
mod selector;
mod user_rules;

use std::io::IsTerminal;
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Duration;

use clap::Parser;
use no_core::{Command, Confidence, Config, Context, Correction, Probes, Rule, Shell};
use no_shells::keys::KeySequence;
use no_shells::{Integration, detect};

use crate::args::{Cli, Mode, command_line};
use crate::probes::{ShellHistory, SystemFiles, SystemResolver};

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

fn run(cli: &Cli) -> Result<ExitCode, Box<dyn std::error::Error>> {
    if cli.command.first().is_some_and(|part| part == "init") {
        if cli.command.len() != 2 {
            eprintln!("no: usage: no init <shell>");
            return Ok(ExitCode::from(2));
        }
        let name = cli.command[1].as_str();
        let Some(shell) = no_shells::get(name) else {
            eprintln!("no: unsupported shell: {name}");
            return Ok(ExitCode::from(2));
        };
        let alias = cli.alias.as_deref().unwrap_or("no");
        let key = if let Some(value) = cli.key.as_deref() {
            let Some(key) = KeySequence::parse(value) else {
                eprintln!("no: invalid key sequence: {value}");
                return Ok(ExitCode::from(2));
            };
            key
        } else {
            KeySequence::default()
        };
        let recovery = shell.recovery_script("no", alias, &key);
        let cnf = shell.cnf_script("no", alias);
        if recovery.is_none() && cnf.is_none() {
            eprintln!("no: {name} does not support recovery yet");
            return Ok(ExitCode::from(2));
        }
        if let Some(script) = recovery {
            print!("{script}");
        }
        if let Some(script) = cnf {
            print!("{script}");
        }
        return Ok(ExitCode::SUCCESS);
    }

    let config = Config::load(config_path().as_deref())?;
    let shell = detect();

    if let Some(name) = &cli.alias {
        print!(
            "{}",
            shell.init_script("no", name, config.general.alter_history)
        );
        if cli.inline {
            print!("{}", shell.inline_script("no"));
        }
        return Ok(ExitCode::SUCCESS);
    }

    if cli.mode == Mode::CommandNotFound {
        eprintln!("no: command not found mode is not supported yet");
        return Ok(ExitCode::from(2));
    }

    let Some(script) = raw_command(cli, shell.as_ref()) else {
        eprintln!("no: no command to fix");
        return Ok(ExitCode::from(1));
    };

    let corrections = collect_corrections(cli, &config, shell.as_ref(), &script);
    if corrections.is_empty() && cli.mode != Mode::Recover {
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
            Ok(ExitCode::SUCCESS)
        }
        Mode::Inline => {
            println!("{}", corrections[0].script);
            Ok(ExitCode::SUCCESS)
        }
        Mode::Recover => {
            let confidence = Confidence::assess(&corrections);
            print!("{}", encode(confidence, &corrections));
            Ok(ExitCode::SUCCESS)
        }
        Mode::Suggest | Mode::NoConfirm => choose(cli, &config, &script, &corrections),
        // Handled before the pipeline.
        Mode::CommandNotFound => Ok(ExitCode::from(2)),
    }
}

/// Encodes the recovery protocol: confidence and commands, NUL separated.
fn encode(confidence: Confidence, corrections: &[Correction]) -> String {
    let mut encoded = String::from(confidence.as_str());
    for correction in corrections {
        encoded.push('\0');
        encoded.push_str(&correction.script);
    }
    encoded.push('\0');
    encoded
}

fn collect_corrections(
    cli: &Cli,
    config: &Config,
    shell: &dyn Integration,
    script: &str,
) -> Vec<Correction> {
    if cli.debug {
        eprintln!("no: fixing {script:?}");
    }

    let parts = shell.split(script);
    let output = if cli.mode == Mode::Inline {
        // Inline mode has no output, but rules that only read the script
        // should still run. Output dependent rules simply see an empty string.
        Some(String::new())
    } else {
        output_for(config, shell, script, &parts)
    };

    if cli.debug {
        eprintln!("no: output {:?}", output.as_deref().unwrap_or("<none>"));
    }

    let command = Command::new(script, output, parts);
    let aliases = shell.parse_aliases(&std::env::var("NO_SHELL_ALIASES").unwrap_or_default());
    let resolver = SystemResolver::new();
    let history = ShellHistory {
        shell,
        limit: config.history_limit(),
        lines: std::sync::OnceLock::new(),
    };
    let history_cache = no_core::HistoryCache::default();
    let files = SystemFiles;
    let context = Context {
        shell,
        config,
        probes: Probes {
            resolver: &resolver,
            aliases: &aliases,
            history: &history,

            history_cache: &history_cache,
            files: &files,
        },
    };
    let user_rules = user_rules::load(rules_path().as_deref(), cli.debug);
    let mut rules: Vec<&dyn Rule> = no_rules::rules()
        .iter()
        .map(|rule| rule as &dyn Rule)
        .collect();
    rules.extend(user_rules.iter().map(|rule| rule as &dyn Rule));
    let corrections = no_core::pipeline::correct(&command, &rules, &context);
    let corrections = if cli.mode == Mode::Recover {
        no_core::pipeline::rank_by_history(corrections, &context)
    } else {
        corrections
    };
    if cli.debug {
        for correction in &corrections {
            eprintln!("no: {} -> {}", correction.rule, correction.script);
        }
    }
    corrections
}

fn output_for(
    config: &Config,
    shell: &dyn Shell,
    script: &str,
    parts: &[String],
) -> Option<String> {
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
        script,
        parts,
        shell: shell.name(),
        timeouts: no_platform::Timeouts {
            command: Duration::from_secs(config.general.wait_command),
            slow_command: Duration::from_secs(config.general.wait_slow_command),
        },
        policy: no_platform::CommandPolicy {
            slow_commands: config.general.slow_commands.as_slice(),
            blocking_commands: config.general.blocking_commands.as_slice(),
        },
        prefix: prefix.as_deref(),
        env: &env,
    };
    chain.output(&request)
}

fn choose(
    cli: &Cli,
    config: &Config,
    script: &str,
    corrections: &[Correction],
) -> Result<ExitCode, Box<dyn std::error::Error>> {
    let confirm = cli.mode == Mode::Suggest
        && !cli.yes
        && config.general.require_confirmation
        && std::io::stdin().is_terminal();
    let index = if confirm {
        match selector::choose(script, corrections)? {
            Some(index) => index,
            None => return Ok(ExitCode::from(1)),
        }
    } else {
        0
    };

    println!("{}", corrections[index].script);
    Ok(ExitCode::SUCCESS)
}

fn config_path() -> Option<PathBuf> {
    no_core::paths::config_dir().map(|dir| dir.join("no").join("config.toml"))
}

fn rules_path() -> Option<PathBuf> {
    config_path().and_then(|path| path.parent().map(|dir| dir.join("rules")))
}

fn raw_command(cli: &Cli, shell: &dyn Shell) -> Option<String> {
    if let Some(command) = &cli.force_command {
        return Some(command.clone());
    }
    if !cli.command.is_empty() {
        return Some(script_from_args(&cli.command, shell));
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

/// Rebuilds a command from its arguments, keeping the quoting.
fn script_from_args(args: &[String], shell: &dyn Shell) -> String {
    if args.len() == 1 {
        return args[0].clone();
    }
    args.iter()
        .map(|arg| shell.quote(arg))
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use no_core::{Confidence, Correction, Shell};
    use no_shells::bash::Bash;

    use super::{encode, script_from_args};

    #[test]
    fn encodes_the_recovery_protocol() {
        let corrections = vec![Correction::new("git push", 1000, "git_push")];
        assert_eq!(encode(Confidence::High, &corrections), "high\0git push\0");
        assert_eq!(encode(Confidence::Low, &[]), "low\0");
    }

    #[test]
    fn keeps_the_quoting_of_multiple_arguments() {
        let shell = Bash;
        let args = ["git", "commit", "-m", "my message"]
            .map(String::from)
            .to_vec();
        let script = script_from_args(&args, &shell);
        assert_eq!(script, "git commit -m 'my message'");
        assert_eq!(shell.split(&script), args);
    }

    #[test]
    fn keeps_a_single_prompt_buffer_as_is() {
        let shell = Bash;
        let args = vec![String::from("cd cd foo")];
        assert_eq!(script_from_args(&args, &shell), "cd cd foo");
    }
}

#[cfg(test)]
mod property_tests {
    use no_core::Shell;
    use no_shells::bash::Bash;
    use proptest::prelude::*;

    use super::script_from_args;

    proptest! {
        #[test]
        fn quoted_arguments_round_trip(args in proptest::collection::vec("[ -~]{0,12}", 2..5)) {
            let shell = Bash;
            let script = script_from_args(&args, &shell);
            prop_assert_eq!(shell.split(&script), args);
        }
    }
}
