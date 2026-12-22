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
            panic!(
                "expected {needle:?}: {error}\n--- pty log tail ---\n{}",
                super::log_tail(&self.log, 1500)
            );
        }
    }

    pub fn buffer(&mut self) -> String {
        super::dump(&mut self.session, "\u{14}", &self.buffer)
    }

    pub fn directory(&mut self) -> String {
        super::dump(&mut self.session, "\u{7}", &self.directory)
    }

    pub fn assert_buffer(&mut self, expected: &str) {
        let actual = self.buffer();
        assert!(
            actual == expected,
            "buffer {actual:?} != {expected:?}\n--- pty log tail ---\n{}",
            super::log_tail(&self.log, 1500)
        );
    }
}
