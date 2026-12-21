use std::path::Path;
use std::process::Command;
use std::time::Duration;

use expectrl::session::{OsProcess, OsStream, Session};
use expectrl::stream::log::LogStream;
use expectrl::{Expect, Regex};

type BashSession = Session<OsProcess, LogStream<OsStream, std::fs::File>>;

pub fn picker_supported() -> bool {
    Command::new("bash")
        .args(["-c", "(( BASH_VERSINFO[0] >= 4 ))"])
        .status()
        .is_ok_and(|status| status.success())
}

pub struct Bash {
    session: BashSession,
    buffer: std::path::PathBuf,
    directory: std::path::PathBuf,
    log: std::path::PathBuf,
    pub home: tempfile::TempDir,
}

impl Bash {
    pub fn start(env: &[(&str, &str)]) -> Option<Self> {
        if which::which("bash").is_err() {
            return None;
        }

        let home = tempfile::tempdir().unwrap();
        let binary = env!("CARGO_BIN_EXE_no");

        let init = home.path().join("init.sh");
        let output = Command::new(binary)
            .args(["init", "bash"])
            .output()
            .unwrap();
        assert!(output.status.success());
        std::fs::write(&init, output.stdout).unwrap();

        let prompt = home.path().join("prompt.sh");
        std::fs::write(&prompt, "PS1='PROMPT> '\n").unwrap();

        let buffer = home.path().join("buffer.txt");
        let directory = home.path().join("directory.txt");
        let dump = home.path().join("dump.sh");
        std::fs::write(
            &dump,
            format!(
                "__no_dump() {{ printf '%s' \"$READLINE_LINE\" > {}; }}\n\
                 bind -x '\"\\C-t\":__no_dump'\n\
                 __no_pwd() {{ printf '%s' \"$PWD\" > {}; }}\n\
                 bind -x '\"\\C-g\":__no_pwd'\n",
                buffer.display(),
                directory.display()
            ),
        )
        .unwrap();

        let mut command = Command::new("bash");
        command
            .args(["--noprofile", "--norc", "-i"])
            .current_dir(home.path())
            .env("HOME", home.path())
            .env("XDG_CONFIG_HOME", home.path())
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
        session.expect(Regex("[$#] ")).ok()?;
        for line in [
            format!("source {}", prompt.display()),
            format!("source {}", dump.display()),
            format!("source {}", init.display()),
        ] {
            session.send(format!("{line}\r").as_bytes()).unwrap();
        }
        session.expect("PROMPT> ").ok()?;

        Some(Self {
            session,
            buffer,
            directory,
            log,
            home,
        })
    }

    pub fn line(&mut self, text: &str) {
        self.session.send(format!("{text}\r").as_bytes()).unwrap();
    }

    pub fn send(&mut self, text: &str) {
        self.session.send(text.as_bytes()).unwrap();
    }

    pub fn type_keys(&mut self, text: &str) {
        for character in text.chars() {
            self.session.send(character.to_string().as_bytes()).unwrap();
            std::thread::sleep(Duration::from_millis(100));
        }
    }

    pub fn expect(&mut self, needle: &str) {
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

    pub fn buffer(&mut self) -> String {
        let _ = std::fs::remove_file(&self.buffer);
        self.send("\u{14}");
        super::wait_for(&self.buffer);
        std::fs::read_to_string(&self.buffer)
            .unwrap_or_default()
            .trim_end()
            .to_string()
    }

    pub fn directory(&mut self) -> String {
        let _ = std::fs::remove_file(&self.directory);
        self.send("\u{7}");
        super::wait_for(&self.directory);
        std::fs::read_to_string(&self.directory)
            .unwrap_or_default()
            .trim_end()
            .to_string()
    }

    pub fn assert_buffer(&mut self, expected: &str) {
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
