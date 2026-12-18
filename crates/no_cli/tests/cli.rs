use assert_cmd::Command;
use predicates::prelude::*;

#[test]
fn prints_the_version() {
    Command::cargo_bin("no")
        .unwrap()
        .arg("--version")
        .assert()
        .success()
        .stdout(predicate::str::contains("no"));
}

#[test]
fn prints_the_bash_alias() {
    Command::cargo_bin("no")
        .unwrap()
        .env("NO_SHELL", "bash")
        .arg("--alias")
        .assert()
        .success()
        .stdout(predicate::str::contains("command no"));
}

#[cfg(unix)]
#[test]
fn corrects_a_repeated_word() {
    let config = tempfile::tempdir().unwrap();
    Command::cargo_bin("no")
        .unwrap()
        .env("NO_SHELL", "bash")
        .env("XDG_CONFIG_HOME", config.path())
        .args(["-y", "cd", "cd", "foo"])
        .assert()
        .success()
        .stdout("cd foo\n");
}
