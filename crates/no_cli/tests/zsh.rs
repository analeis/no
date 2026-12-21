#![cfg(unix)]

mod common;

use common::zsh::Zsh;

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
