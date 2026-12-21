#![cfg(unix)]

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use expectrl::Expect;
use expectrl::session::{OsProcess, OsStream, Session};
use expectrl::stream::log::LogStream;

type LoggedSession = Session<OsProcess, LogStream<OsStream, std::fs::File>>;

struct Fish {
    session: LoggedSession,
    buffer: PathBuf,
    log: PathBuf,
    home: tempfile::TempDir,
    _config: tempfile::TempDir,
}

impl Fish {
    fn start(env: &[(&str, &str)]) -> Option<Self> {
        if which::which("fish").is_err() {
            return None;
        }

        let home = tempfile::tempdir().unwrap();
        let config = tempfile::tempdir().unwrap();
        let binary = env!("CARGO_BIN_EXE_no");

        let init = home.path().join("init.fish");
        let output = Command::new(binary)
            .args(["init", "fish"])
            .output()
            .unwrap();
        assert!(output.status.success());
        std::fs::write(&init, output.stdout).unwrap();

        // The prompt includes the last status, so waiting for it is race free.
        let prompt = home.path().join("prompt.fish");
        std::fs::write(
            &prompt,
            "function fish_prompt; printf 'PROMPT[%s]> ' $status; end\n",
        )
        .unwrap();

        let mut command = Command::new("fish");
        command
            .args(["-N", "-i"])
            .env("HOME", home.path())
            .env("XDG_CONFIG_HOME", config.path())
            .env("XDG_DATA_HOME", home.path().join("data"))
            .env("TERM", "xterm")
            .env(
                "PATH",
                format!(
                    "{}:{}",
                    Path::new(binary).parent().unwrap().display(),
                    std::env::var("PATH").unwrap_or_default()
                ),
            );
        for (key, value) in env {
            command.env(key, value);
        }

        let base = Session::spawn(command).ok()?;
        let log = home.path().join("session.log");
        let log_file = std::fs::File::create(&log).unwrap();
        let mut session = expectrl::session::log(base, log_file).unwrap();
        session.set_expect_timeout(Some(Duration::from_secs(10)));

        let buffer = home.path().join("buffer.txt");
        let mut fish = Self {
            session,
            buffer,
            log,
            home,
            _config: config,
        };

        // Wait for the first prompt so fish has set up its terminal.
        fish.session.expect("> ").ok()?;
        fish.line(&format!("source {}", prompt.display()));
        fish.expect("PROMPT[0]> ");
        fish.line(&format!("source {}", init.display()));
        fish.expect("PROMPT[0]> ");

        let marker = fish.home.path().join("hook.txt");
        fish.line(&format!(
            "functions -q __no_recover; and functions -q __no_postexec; and echo ok > {}; or echo missing > {}",
            marker.display(),
            marker.display()
        ));
        wait_for(&marker);
        assert_eq!(
            std::fs::read_to_string(&marker).unwrap_or_default().trim(),
            "ok",
            "the recovery hook was not defined"
        );

        fish.line(&format!(
            "function __no_dump; commandline > {}; end",
            fish.buffer.display()
        ));
        fish.line("bind \\ct __no_dump");
        fish.expect("PROMPT[0]> ");

        Some(fish)
    }

    fn line(&mut self, text: &str) {
        self.session.send(format!("{text}\r").as_bytes()).unwrap();
    }

    fn send(&mut self, text: &str) {
        self.session.send(text.as_bytes()).unwrap();
    }

    /// Types one key at a time, like a person, so each read gets one key.
    fn type_keys(&mut self, text: &str) {
        for character in text.chars() {
            self.session.send(character.to_string().as_bytes()).unwrap();
            std::thread::sleep(Duration::from_millis(100));
        }
    }

    fn expect(&mut self, needle: &str) {
        if let Err(error) = self.session.expect(needle) {
            let log = std::fs::read_to_string(&self.log).unwrap_or_default();
            let tail = log;
            panic!("expected {needle:?}: {error}\n--- pty log tail ---\n{tail}");
        }
    }

    fn assert_buffer(&mut self, expected: &str) {
        let actual = self.buffer();
        if actual != expected {
            let log = std::fs::read_to_string(&self.log).unwrap_or_default();
            panic!("buffer {actual:?} != {expected:?}\n--- pty log ---\n{log}");
        }
    }

    /// Reads the current prompt buffer through the bound key.
    fn buffer(&mut self) -> String {
        let _ = std::fs::remove_file(&self.buffer);
        self.send("\u{14}");
        wait_for(&self.buffer);
        std::fs::read_to_string(&self.buffer)
            .unwrap_or_default()
            .trim_end()
            .to_string()
    }
}

fn wait_for(path: &Path) {
    for _ in 0..50 {
        if path.exists() {
            return;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

fn picker_supported() -> bool {
    let Ok(output) = Command::new("fish").arg("--version").output() else {
        return false;
    };
    let text = String::from_utf8_lossy(&output.stdout);
    let version = text.split_whitespace().last().unwrap_or_default();
    let mut parts = version.split('.');
    let major: u32 = parts.next().and_then(|part| part.parse().ok()).unwrap_or(0);
    let minor: u32 = parts.next().and_then(|part| part.parse().ok()).unwrap_or(0);
    major > 4 || (major == 4 && minor >= 9)
}

fn top_candidate(env: &[(&str, &str)], command: &[&str]) -> String {
    let mut process = Command::new(env!("CARGO_BIN_EXE_no"));
    process
        .env("NO_SHELL", "bash")
        .env("NO_HISTFILE", "/definitely/missing/history")
        .args(["--mode", "recover", "--"])
        .args(command);
    for (key, value) in env {
        process.env(key, value);
    }
    let output = process.output().unwrap().stdout;
    let text = String::from_utf8(output).unwrap();
    text.split('\0').nth(1).unwrap_or_default().to_string()
}

#[test]
fn inserts_a_single_confident_correction() {
    let Some(mut fish) = Fish::start(&[("NO_ERROR_MSG", "nothing to see")]) else {
        return;
    };
    fish.line("cd cd /tmp");
    fish.expect("PROMPT[1]> ");
    fish.assert_buffer("cd /tmp");
}

#[test]
fn filters_and_selects_from_the_picker() {
    let env = [("NO_ERROR_MSG", "no changes added to commit")];
    let Some(mut fish) = Fish::start(&env) else {
        return;
    };
    fish.line("git commit");
    if picker_supported() {
        fish.expect("filter: ");
        fish.type_keys("amend");
        fish.expect("filter: amend");
        fish.send("\r");
        fish.expect("PROMPT[1]> ");
        fish.assert_buffer("git commit --amend");
    } else {
        fish.expect("PROMPT[1]> ");
        let expected = top_candidate(&env, &["git", "commit"]);
        fish.assert_buffer(&expected);
    }
}

#[test]
fn cancelling_leaves_the_buffer_empty() {
    if !picker_supported() {
        return;
    }
    let Some(mut fish) = Fish::start(&[("NO_ERROR_MSG", "no changes added to commit")]) else {
        return;
    };
    fish.line("git commit");
    fish.expect("filter: ");
    fish.send("\u{1b}");
    fish.expect("PROMPT[1]> ");
    fish.assert_buffer("");
}

#[test]
fn does_not_execute_the_correction() {
    let Some(mut fish) = Fish::start(&[("NO_ERROR_MSG", "nothing to see")]) else {
        return;
    };
    fish.line("cd cd /tmp");
    fish.expect("PROMPT[1]> ");
    fish.assert_buffer("cd /tmp");
    fish.send("\u{3}");
    fish.expect("PROMPT[1]> ");
    fish.line("if test (pwd) = /tmp; echo CHANGED; else; echo UNCHANGED; end");
    fish.expect("UNCHANGED");
}

#[test]
fn does_not_pollute_history() {
    let Some(mut fish) = Fish::start(&[("NO_ERROR_MSG", "no changes added to commit")]) else {
        return;
    };
    fish.line("git commit");
    if picker_supported() {
        fish.expect("filter: ");
        fish.type_keys("amend");
        fish.expect("filter: amend");
        fish.send("\r");
    }
    fish.expect("PROMPT[1]> ");
    let buffer = fish.buffer();
    assert_ne!(buffer, "");
    fish.send("\u{3}");
    fish.expect("PROMPT[1]> ");

    let history_file = fish.home.path().join("history.txt");
    fish.line(&format!("history > {}", history_file.display()));
    wait_for(&history_file);
    let history = std::fs::read_to_string(&history_file).unwrap_or_default();
    assert!(!history.contains(&buffer), "history contains {buffer:?}");
}

#[test]
fn leaves_normal_behaviour_alone() {
    let Some(mut fish) = Fish::start(&[]) else {
        return;
    };
    fish.line("false");
    fish.expect("PROMPT[1]> ");
    fish.assert_buffer("");
}
