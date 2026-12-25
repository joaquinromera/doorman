//! Opening links by the rules in a file.

use super::*;
use crate::launch::tests::{ENDS_WELL, FAILS, HOW_IT_FAILS, PROGRAM_THAT_EXITS, target};
use std::{path::PathBuf, sync::mpsc};

/// A rules file of its own for one test, holding `json`.
fn file(name: &str, json: &str) -> PathBuf {
    let name = format!("doorman-rules-{name}-{}.json", std::process::id());
    let path = std::env::temp_dir().join(name);
    fs::write(&path, json).unwrap();
    path
}

fn opens(name: &str, json: &str, choices: &[Choice]) -> bool {
    row_opened(name, json, choices).is_some()
}

/// The row that opens the link under the rules in `json`.
fn row_opened<'a>(name: &str, json: &str, choices: &'a [Choice]) -> Option<&'a Choice> {
    let file = file(name, json);
    let row = open_by_rule(&file, LINK, None, choices);
    fs::remove_file(file).unwrap();
    row
}

/// What a caller hears of the program a rule starts for a row that opens
/// links with `opener`, or nothing when the rule cannot start it.
fn hears(name: &str, opener: Target) -> Option<Result<(), String>> {
    let file = file(name, r#"[{"browser":"Brave"}]"#);
    let row = Choice {
        target: opener,
        ..brave(None, "")
    };
    let (tell, told) = mpsc::channel();
    let on_exit = move |ended| tell.send(ended).unwrap();
    let started = open_by_rule_then(&file, LINK, None, &[row], on_exit).is_some();
    fs::remove_file(file).unwrap();
    // Nothing is told of a program that never started, and never will be.
    let heard = told.recv().ok();
    assert_eq!(started, heard.is_some());
    heard.map(|ended| ended.map_err(|why| why.to_string()))
}

#[test]
fn opens_with_the_first_rule_that_matches() {
    let json = r#"[{"app":"Slack","browser":"Brave","profile":"Broken"},
        {"browser":"Brave"},{"browser":"Brave","profile":"Broken"}]"#;
    let rows = [
        brave(Some("Broken"), "/nonexistent/browser"),
        brave(None, PROGRAM_THAT_EXITS),
    ];
    assert!(opens("first", json, &rows));
}

#[test]
fn tells_which_row_opened_the_link() {
    let rows = ["Home", "Work"].map(|p| brave(Some(p), PROGRAM_THAT_EXITS));
    let json = r#"[{"browser":"Brave","profile":"Work"}]"#;
    let row = row_opened("which", json, &rows);
    assert_eq!(row.map(Choice::title), Some("Work"));
}

#[test]
fn passes_over_a_rule_for_text_the_link_lacks() {
    let json = r#"[{"url":"github","browser":"Brave","profile":"Broken"},
        {"url":"X.Y","browser":"Brave"}]"#;
    let rows = [
        brave(Some("Broken"), "/nonexistent/browser"),
        brave(None, PROGRAM_THAT_EXITS),
    ];
    assert!(opens("url", json, &rows));
}

#[test]
fn asks_when_the_matching_rule_names_a_row_that_is_gone() {
    let json = r#"[{"browser":"Brave","profile":"Gone"},{"browser":"Brave"}]"#;
    assert!(!opens("gone", json, &[brave(None, PROGRAM_THAT_EXITS)]));
}

#[test]
fn asks_when_two_rows_share_the_names_the_rule_gives() {
    // Case does not tell them apart either.
    let rows = [
        brave(Some("Work"), PROGRAM_THAT_EXITS),
        brave(Some("WORK"), PROGRAM_THAT_EXITS),
    ];
    let json = r#"[{"browser":"Brave","profile":"Work"}]"#;
    assert!(!opens("twins", json, &rows));
}

#[test]
fn asks_when_the_browser_cannot_be_launched() {
    let rows = [brave(None, "/nonexistent/browser")];
    assert!(!opens("failed", r#"[{"browser":"Brave"}]"#, &rows));
}

#[test]
fn tells_how_the_browser_a_rule_started_ended() {
    assert_eq!(hears("well", target(ENDS_WELL)), Some(Ok(())));
    let why = format!("could not open Brave: {HOW_IT_FAILS}");
    assert_eq!(hears("badly", target(FAILS)), Some(Err(why)));
}

#[test]
fn tells_nothing_of_a_browser_a_rule_cannot_start() {
    assert_eq!(hears("unstarted", target(&["/nonexistent/browser"])), None);
}

#[test]
fn asks_without_a_rules_file_or_with_a_bad_one() {
    let rows = [brave(None, PROGRAM_THAT_EXITS)];
    assert!(!opens("bad", r#"[{"browser":"Brave"},{}]"#, &rows));
    let missing = Path::new("/nonexistent/rules.json");
    assert!(read(missing).is_empty());
    assert!(read(&a_folder()).is_empty());
}

#[test]
fn says_nothing_of_a_missing_rules_file_but_why_it_cannot_read_one() {
    // Most people write no rules, and a warning on every link would be noise.
    assert_eq!(rules_in(Path::new("/nonexistent/rules.json")), Ok(vec![]));
    assert!(rules_in(&a_folder()).is_err());
}

/// A folder that is there, which cannot be read as a file. Not temp_dir(),
/// which on Windows ends in a separator: Windows takes a path ending so as
/// one that is not found.
fn a_folder() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}
