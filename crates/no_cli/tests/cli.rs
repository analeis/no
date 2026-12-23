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

#[test]
fn prints_the_inline_binding_with_the_alias() {
    Command::cargo_bin("no")
        .unwrap()
        .env("NO_SHELL", "bash")
        .args(["--alias", "--inline"])
        .assert()
        .success()
        .stdout(predicate::str::contains("bind -x"));
}

#[test]
fn echo_mode_prints_every_correction() {
    Command::cargo_bin("no")
        .unwrap()
        .env("NO_SHELL", "bash")
        .args(["--mode", "echo", "--", "cd cd foo"])
        .assert()
        .success()
        .stdout(predicate::str::starts_with("cd foo\n"));
}

#[test]
fn inline_mode_does_not_need_output() {
    Command::cargo_bin("no")
        .unwrap()
        .env("NO_SHELL", "bash")
        .args(["--mode", "inline", "--", "cd.."])
        .assert()
        .success()
        .stdout("cd ..\n");
}

#[test]
fn no_confirm_mode_picks_the_first_correction() {
    Command::cargo_bin("no")
        .unwrap()
        .env("NO_SHELL", "bash")
        .args(["--mode", "no-confirm", "--", "cd cd foo"])
        .assert()
        .success()
        .stdout(predicate::str::starts_with("cd foo\n"));
}

#[test]
fn command_not_found_mode_reports_that_it_is_unsupported() {
    Command::cargo_bin("no")
        .unwrap()
        .env("NO_SHELL", "bash")
        .args(["--mode", "command-not-found", "--", "missing"])
        .assert()
        .code(2)
        .stderr(predicate::str::contains("not supported"));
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

#[test]
fn recover_mode_emits_a_confident_candidate() {
    let config = tempfile::tempdir().unwrap();
    Command::cargo_bin("no")
        .unwrap()
        .env("NO_SHELL", "bash")
        .env("NO_HISTFILE", "/definitely/missing/history")
        .env("NO_ERROR_MSG", "nothing to see")
        .env("XDG_CONFIG_HOME", config.path())
        .args(["--mode", "recover", "--", "cd", "cd", "/tmp"])
        .assert()
        .success()
        .stdout(predicate::eq("high\0cd /tmp\0"));
}

#[test]
fn recover_mode_reports_several_candidates() {
    let config = tempfile::tempdir().unwrap();
    Command::cargo_bin("no")
        .unwrap()
        .env("NO_SHELL", "bash")
        .env("NO_HISTFILE", "/definitely/missing/history")
        .env("NO_ERROR_MSG", "no changes added to commit")
        .env("XDG_CONFIG_HOME", config.path())
        .args(["--mode", "recover", "--", "git", "commit"])
        .assert()
        .success()
        .stdout(predicate::str::starts_with("medium\0"));
}

#[test]
fn recover_mode_reports_nothing() {
    let config = tempfile::tempdir().unwrap();
    Command::cargo_bin("no")
        .unwrap()
        .env("NO_SHELL", "bash")
        .env("NO_HISTFILE", "/definitely/missing/history")
        .env("XDG_CONFIG_HOME", config.path())
        .args(["--mode", "recover", "--", "echo", "hello"])
        .assert()
        .success()
        .stdout("low\0");
}

#[test]
fn prints_the_fish_recovery_script() {
    Command::cargo_bin("no")
        .unwrap()
        .args(["init", "fish"])
        .assert()
        .success()
        .stdout(predicate::str::contains("fish_postexec"));
}

#[test]
fn rejects_unknown_init_shells() {
    Command::cargo_bin("no")
        .unwrap()
        .args(["init", "nope"])
        .assert()
        .code(2)
        .stderr(predicate::str::contains("unsupported shell"));

    Command::cargo_bin("no")
        .unwrap()
        .arg("init")
        .assert()
        .code(2)
        .stderr(predicate::str::contains("usage"));

    Command::cargo_bin("no")
        .unwrap()
        .args(["init", "fish", "extra"])
        .assert()
        .code(2)
        .stderr(predicate::str::contains("usage"));
}

#[test]
fn prints_the_bash_recovery_script_with_a_custom_key() {
    Command::cargo_bin("no")
        .unwrap()
        .args(["init", "bash", "--key", "C-a C-b"])
        .assert()
        .success()
        .stdout(predicate::str::contains("\\C-a\\C-b"))
        .stdout(predicate::str::contains("C-a C-b"));
}

#[test]
fn rejects_invalid_keys() {
    Command::cargo_bin("no")
        .unwrap()
        .args(["init", "bash", "--key", "C-"])
        .assert()
        .code(2)
        .stderr(predicate::str::contains("invalid key sequence"));
}

#[test]
fn loads_user_rules_from_the_config_directory() {
    let config = tempfile::tempdir().unwrap();
    let rules = config.path().join("no").join("rules");
    std::fs::create_dir_all(&rules).unwrap();
    std::fs::write(
        rules.join("custom.toml"),
        "name = \"custom\"\npriority = 1\n[match]\napp = [\"touch\"]\nerror = [\"denied\"]\n[[suggest]]\nrun = \"echo user-rule\"\n",
    )
    .unwrap();

    Command::cargo_bin("no")
        .unwrap()
        .env("NO_SHELL", "bash")
        .env("NO_HISTFILE", "/definitely/missing/history")
        .env("NO_ERROR_MSG", "permission denied")
        .env("XDG_CONFIG_HOME", config.path())
        .env("APPDATA", config.path())
        .args(["-y", "touch", "file"])
        .assert()
        .success()
        .stdout("echo user-rule\n");
}
