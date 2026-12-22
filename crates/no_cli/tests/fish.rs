#![cfg(unix)]

mod common;

use common::fish::Fish;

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
    let Some(mut fish) = Fish::start(&[("NO_ERROR_MSG", "no changes added to commit")]) else {
        return;
    };
    fish.line("git commit");
    fish.expect("filter: ");
    fish.type_keys("amend");
    fish.expect("filter: amend");
    fish.send("\r");
    fish.expect("PROMPT[1]> ");
    fish.assert_buffer("git commit --amend");
}

#[test]
fn cancelling_leaves_the_buffer_empty() {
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
    fish.expect("filter: ");
    fish.type_keys("amend");
    fish.expect("filter: amend");
    fish.send("\r");
    fish.expect("PROMPT[1]> ");
    let buffer = fish.buffer();
    assert_ne!(buffer, "");
    fish.send("\u{3}");
    fish.expect("PROMPT[1]> ");

    let history_file = fish.home.path().join("history.txt");
    fish.line(&format!("history > {}", history_file.display()));
    common::wait_for(&history_file);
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

#[test]
fn command_not_found_inserts_a_correction() {
    let Some(mut fish) = Fish::start(&[]) else {
        return;
    };
    fish.line("gti commit");
    let buffer = fish.buffer();
    assert!(buffer.contains("commit"), "{buffer}");
}
