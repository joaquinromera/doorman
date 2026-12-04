//! The installed program, started the way a desktop starts it.
#![cfg(any(target_os = "linux", target_os = "windows"))]

use std::process::Command;

#[cfg(target_os = "linux")]
#[test]
fn quits_at_once_when_given_nothing_it_can_open() {
    let status = Command::new(env!("CARGO_BIN_EXE_doorman"))
        .arg("javascript://alert(1)")
        .status()
        .unwrap();
    assert!(status.success());
}

#[cfg(target_os = "windows")]
#[test]
fn says_it_has_no_picker_and_fails() {
    let output = Command::new(env!("CARGO_BIN_EXE_doorman"))
        .arg("https://example.com")
        .output()
        .unwrap();
    assert!(!output.status.success());
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(error.contains("no picker on Windows yet"));
}
