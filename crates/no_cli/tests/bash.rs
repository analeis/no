#![cfg(unix)]

mod common;

use common::bash::Bash;

#[test]
fn hints_and_inserts_a_correction() {
    let Some(mut bash) = Bash::start(&[("NO_ERROR_MSG", "nothing to see")]) else {
        return;
    };
    bash.line("cd cd /tmp");
    bash.expect("no: cd /tmp");
    bash.send("\u{18}\u{12}");
    bash.assert_buffer("cd /tmp");
}

#[test]
fn filters_and_selects_from_the_picker() {
    let Some(mut bash) = Bash::start(&[("NO_ERROR_MSG", "no changes added to commit")]) else {
        return;
    };
    bash.line("git commit");
    bash.expect("no: ");
    bash.send("\u{18}\u{12}");
    if !common::bash::picker_supported() {
        let buffer = bash.buffer();
        assert!(buffer.starts_with("git commit"), "{buffer:?}");
        return;
    }
    bash.expect("filter: ");
    bash.send("amend");
    bash.expect("filter: amend");
    bash.send("\r");
    bash.assert_buffer("git commit --amend");
}

#[test]
fn cancelling_leaves_the_buffer_empty() {
    if !common::bash::picker_supported() {
        return;
    }
    let Some(mut bash) = Bash::start(&[("NO_ERROR_MSG", "no changes added to commit")]) else {
        return;
    };
    bash.line("git commit");
    bash.expect("no: ");
    bash.send("\u{18}\u{12}");
    bash.expect("filter: ");
    bash.send("\u{1b}");
    bash.assert_buffer("");
}

#[test]
fn does_not_execute_the_correction() {
    let Some(mut bash) = Bash::start(&[("NO_ERROR_MSG", "nothing to see")]) else {
        return;
    };
    bash.line("cd cd /tmp");
    bash.expect("no: cd /tmp");
    bash.send("\u{18}\u{12}");
    bash.assert_buffer("cd /tmp");
    assert_ne!(bash.directory(), "/tmp");
}

#[test]
fn leaves_normal_behaviour_alone() {
    let Some(mut bash) = Bash::start(&[]) else {
        return;
    };
    bash.line("false");
    bash.send("\u{18}\u{12}");
    bash.assert_buffer("");
}
