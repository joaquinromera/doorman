//! The installed program, started the way a desktop starts it.
#![cfg(target_os = "linux")]

use std::process::Command;

#[test]
fn quits_at_once_when_given_nothing_it_can_open() {
    let status = Command::new(env!("CARGO_BIN_EXE_doorman"))
        .arg("javascript://alert(1)")
        .status()
        .unwrap();
    assert!(status.success());
}
