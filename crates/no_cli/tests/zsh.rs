#![cfg(unix)]

use std::path::Path;
use std::process::Command;
use std::time::Duration;

use expectrl::Expect;
use expectrl::session::{OsProcess, OsStream, Session};
use expectrl::stream::log::LogStream;

type ZshSession = Session<OsProcess, LogStream<OsStream, std::fs::File>>;

struct Zsh {
    session: ZshSession,
    buffer: std::path::PathBuf,
    directory: std::path::PathBuf,
    log: std::path::PathBuf,
    _home: tempfile::TempDir,
    _config: tempfile::TempDir,
}

impl Zsh {
    fn start(env: &[(&str, &str)]) -> Option<Self> {
        if which::which("zsh").is_err() {
            return None;
        }

        let home = tempfile::tempdir().unwrap();
        let config = tempfile::tempdir().unwrap();
        let binary = env!("CARGO_BIN_EXE_no");

        let init = home.path().join("init.zsh");
        let output = Command::new(binary).args(["init", "zsh"]).output().unwrap();
        assert!(output.status.success());
        std::fs::write(&init, output.stdout).unwrap();

        let prompt = home.path().join("prompt.zsh");
        std::fs::write(&prompt, "PROMPT='PROMPT[%?]> '\n").unwrap();

        let buffer = home.path().join("buffer.txt");
        let directory = home.path().join("directory.txt");
        let dump = home.path().join("dump.zsh");
        std::fs::write(
            &dump,
            format!(
                "__no_dump() {{ print -r -- \"$BUFFER\" > {} }}\nzle -N __no_dump\nbindkey '^T' __no_dump\n__no_pwd() {{ print -r -- \"$PWD\" > {} }}\nzle -N __no_pwd\nbindkey '^G' __no_pwd\n",
                buffer.display(),
                directory.display()
            ),
        )
        .unwrap();

        let mut command = Command::new("zsh");
        command
            .args(["-f", "-i"])
            .env("HOME", home.path())
            .env("XDG_CONFIG_HOME", config.path())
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
        session.expect("% ").ok()?;
        for line in [
            format!("source {}", prompt.display()),
            format!("source {}", dump.display()),
            format!("source {}", init.display()),
        ] {
            session.send(format!("{line}\r").as_bytes()).unwrap();
        }
        session.expect("PROMPT[0]> ").ok()?;

        Some(Self {
            session,
            buffer,
            directory,
            log,
            _home: home,
            _config: config,
        })
    }

    fn line(&mut self, text: &str) {
        self.session.send(format!("{text}\r").as_bytes()).unwrap();
    }

    fn send(&mut self, text: &str) {
        self.session.send(text.as_bytes()).unwrap();
    }

    fn type_keys(&mut self, text: &str) {
        for character in text.chars() {
            self.session.send(character.to_string().as_bytes()).unwrap();
            std::thread::sleep(Duration::from_millis(100));
        }
    }

    fn expect(&mut self, needle: &str) {
        if let Err(error) = self.session.expect(needle) {
            let log = std::fs::read_to_string(&self.log).unwrap_or_default();
            let tail: String = log
                .chars()
                .rev()
                .take(1500)
                .collect::<String>()
                .chars()
                .rev()
                .collect();
            panic!("expected {needle:?}: {error}\n--- pty log tail ---\n{tail}");
        }
    }

    fn buffer(&mut self) -> String {
        let _ = std::fs::remove_file(&self.buffer);
        self.send("\u{14}");
        for _ in 0..50 {
            if self.buffer.exists() {
                break;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        std::fs::read_to_string(&self.buffer)
            .unwrap_or_default()
            .trim_end()
            .to_string()
    }

    fn directory(&mut self) -> String {
        let _ = std::fs::remove_file(&self.directory);
        self.send("\u{7}");
        for _ in 0..50 {
            if self.directory.exists() {
                break;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        std::fs::read_to_string(&self.directory)
            .unwrap_or_default()
            .trim_end()
            .to_string()
    }

    fn assert_buffer(&mut self, expected: &str) {
        let actual = self.buffer();
        if actual != expected {
            let log = std::fs::read_to_string(&self.log).unwrap_or_default();
            let tail: String = log
                .chars()
                .rev()
                .take(1500)
                .collect::<String>()
                .chars()
                .rev()
                .collect();
            panic!("buffer {actual:?} != {expected:?}\n--- pty log tail ---\n{tail}");
        }
    }
}

#[test]
fn inserts_a_single_confident_correction() {
    let Some(mut zsh) = Zsh::start(&[("NO_ERROR_MSG", "nothing to see")]) else {
        return;
    };
    zsh.line("cd cd /tmp");
    zsh.expect("PROMPT[1]> ");
    zsh.assert_buffer("cd /tmp");
}

#[test]
fn does_not_execute_the_correction() {
    let Some(mut zsh) = Zsh::start(&[("NO_ERROR_MSG", "nothing to see")]) else {
        return;
    };
    zsh.line("cd cd /tmp");
    zsh.expect("PROMPT[1]> ");
    zsh.assert_buffer("cd /tmp");
    assert_ne!(zsh.directory(), "/tmp");
}

#[test]
fn filters_and_selects_from_the_picker() {
    let Some(mut zsh) = Zsh::start(&[("NO_ERROR_MSG", "no changes added to commit")]) else {
        return;
    };
    zsh.line("git commit");
    zsh.expect("filter: ");
    zsh.type_keys("amend");
    zsh.expect("filter: amend");
    zsh.send("\r");
    zsh.expect("PROMPT[1]> ");
    zsh.assert_buffer("git commit --amend");
}

#[test]
fn leaves_normal_behaviour_alone() {
    let Some(mut zsh) = Zsh::start(&[]) else {
        return;
    };
    zsh.line("false");
    zsh.expect("PROMPT[1]> ");
    zsh.assert_buffer("");
}
