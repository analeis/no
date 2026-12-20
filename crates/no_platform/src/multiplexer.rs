use std::collections::HashMap;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::output::{OutputRequest, OutputSource};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Multiplexer {
    Tmux,
    Screen,
    Zellij,
}

/// Reads the last command output from the terminal multiplexer, when one is
/// running.
pub struct MultiplexerSource;

impl OutputSource for MultiplexerSource {
    fn output(&self, request: &OutputRequest) -> Option<String> {
        let env: HashMap<String, String> = std::env::vars().collect();
        let multiplexer = detect(&env)?;
        let text = pane_text(multiplexer)?;
        parse_pane(&text, request.script, request.prefix)
    }
}

fn detect(env: &HashMap<String, String>) -> Option<Multiplexer> {
    if env.contains_key("TMUX") {
        Some(Multiplexer::Tmux)
    } else if env.contains_key("STY") {
        Some(Multiplexer::Screen)
    } else if env.contains_key("ZELLIJ") {
        Some(Multiplexer::Zellij)
    } else {
        None
    }
}

fn pane_text(multiplexer: Multiplexer) -> Option<String> {
    match multiplexer {
        Multiplexer::Tmux => run("tmux", &["capture-pane", "-pS", "-"]),
        Multiplexer::Zellij => run("zellij", &["action", "dump-screen", "--full"]),
        Multiplexer::Screen => {
            let path = std::env::temp_dir().join(format!(
                "no_pane_{}_{}",
                std::process::id(),
                SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map(|elapsed| elapsed.as_nanos())
                    .unwrap_or_default()
            ));
            let path_text = path.to_string_lossy().into_owned();
            let _ = run("screen", &["-X", "hardcopy", &path_text]);
            let text = std::fs::read_to_string(&path).ok();
            let _ = std::fs::remove_file(&path);
            text
        }
    }
}

fn run(program: &str, args: &[&str]) -> Option<String> {
    crate::capture(program, args, Duration::from_secs(1))
        .ok()
        .flatten()
}

/// Extracts the output that follows the last run of `script` in the pane.
#[must_use]
pub fn parse_pane(text: &str, script: &str, prefix: Option<&str>) -> Option<String> {
    let text = strip_ansi(text);
    let lines: Vec<&str> = text.lines().collect();
    let prompt = prefix.map(|prefix| {
        let prefix = strip_ansi(prefix);
        prefix
            .lines()
            .last()
            .unwrap_or_default()
            .trim_end()
            .to_string()
    });
    let marker = prompt.as_deref().and_then(|prompt| {
        prompt
            .chars()
            .rev()
            .find(|character| !character.is_whitespace())
    });

    let start = lines
        .iter()
        .rposition(|line| line.contains(script) && is_prompt(line, prompt.as_deref()))
        .or_else(|| lines.iter().rposition(|line| line.contains(script)))?;

    let after = &lines[start + 1..];
    let exact_prompt = after.iter().any(|line| is_prompt(line, prompt.as_deref()));

    let mut output: Vec<&str> = Vec::new();
    for line in after {
        let finished = if exact_prompt {
            is_prompt(line, prompt.as_deref())
        } else {
            is_marker(line, marker)
        };
        if finished {
            break;
        }
        output.push(line);
    }
    while output.last().is_some_and(|line| line.trim().is_empty()) {
        output.pop();
    }

    let output = output.join("\n").trim().to_string();
    (!output.is_empty()).then_some(output)
}

fn is_prompt(line: &str, prompt: Option<&str>) -> bool {
    prompt.is_some_and(|prompt| !prompt.is_empty() && line.trim_end().starts_with(prompt))
}

/// Prompts usually end with the marker, so a line that does is treated as a
/// new prompt when the exact prompt text changed.
fn is_marker(line: &str, marker: Option<char>) -> bool {
    marker.is_some_and(|marker| line.trim_end().ends_with(marker))
}

fn strip_ansi(text: &str) -> String {
    let mut result = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();

    while let Some(character) = chars.next() {
        if character == '\u{1b}' {
            match chars.peek() {
                Some('[') => {
                    chars.next();
                    for next in chars.by_ref() {
                        if ('@'..='~').contains(&next) {
                            break;
                        }
                    }
                }
                Some(']') => {
                    chars.next();
                    while let Some(next) = chars.next() {
                        if next == '\u{7}' {
                            break;
                        }
                        if next == '\u{1b}' && chars.peek() == Some(&'\\') {
                            chars.next();
                            break;
                        }
                    }
                }
                _ => {
                    chars.next();
                }
            }
        } else if character != '\r' {
            result.push(character);
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::{Multiplexer, detect, parse_pane, strip_ansi};

    fn env(values: &[(&str, &str)]) -> HashMap<String, String> {
        values
            .iter()
            .map(|(key, value)| ((*key).to_string(), (*value).to_string()))
            .collect()
    }

    #[test]
    fn detects_the_multiplexer() {
        assert_eq!(
            detect(&env(&[("TMUX", "/tmp/tmux")])),
            Some(Multiplexer::Tmux)
        );
        assert_eq!(
            detect(&env(&[("STY", "1234.pts")])),
            Some(Multiplexer::Screen)
        );
        assert_eq!(detect(&env(&[("ZELLIJ", "0")])), Some(Multiplexer::Zellij));
        assert_eq!(detect(&env(&[])), None);
    }

    #[test]
    fn strips_ansi_sequences() {
        assert_eq!(strip_ansi("\u{1b}[31mred\u{1b}[0m plain"), "red plain");
        assert_eq!(strip_ansi("\u{1b}]0;title\u{7}text"), "text");
        assert_eq!(strip_ansi("line\r\n"), "line\n");
    }

    #[test]
    fn parses_the_output_after_the_command() {
        let pane = "user@host ~ $ git psuh\ngit: 'psuh' is not a git command.\nuser@host ~ $ ";
        assert_eq!(
            parse_pane(pane, "git psuh", Some("user@host ~ $ ")),
            Some(String::from("git: 'psuh' is not a git command."))
        );
    }

    #[test]
    fn keeps_multiline_output() {
        let pane = "$ make\nline one\nline two\n$ ";
        assert_eq!(
            parse_pane(pane, "make", Some("$ ")),
            Some(String::from("line one\nline two"))
        );
    }

    #[test]
    fn works_without_a_prefix() {
        let pane = "git psuh\nfatal: nope\n";
        assert_eq!(
            parse_pane(pane, "git psuh", None),
            Some(String::from("fatal: nope"))
        );
    }

    #[test]
    fn falls_back_to_the_marker_when_the_prompt_changed() {
        let pane = "newhost ~ % git psuh\nfatal: nope\nnewhost ~ % ";
        assert_eq!(
            parse_pane(pane, "git psuh", Some("oldhost ~ % ")),
            Some(String::from("fatal: nope"))
        );
    }

    #[test]
    fn keeps_output_lines_that_only_contain_the_marker() {
        let pane = "newhost ~ % git psuh\nfatal: 100% broken\nnewhost ~ % ";
        assert_eq!(
            parse_pane(pane, "git psuh", Some("oldhost ~ % ")),
            Some(String::from("fatal: 100% broken"))
        );
    }

    #[test]
    fn returns_none_without_output() {
        let pane = "$ git psuh\n$ ";
        assert_eq!(parse_pane(pane, "git psuh", Some("$ ")), None);
        assert_eq!(parse_pane("$ ls\n", "git psuh", Some("$ ")), None);
    }
}
