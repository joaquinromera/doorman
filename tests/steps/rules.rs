//! Looking for a rule that opens a link, in a file of 100 that do not.

use crate::scratch::Scratch;
use doorman::{
    choice::{Choice, Target},
    rules::open_by_rule,
};
use std::{
    fs,
    path::{Path, PathBuf},
};

pub const RULES: &str = "looking through 100 rules";

/// A file of 100 rules, none of which holds for the link looked up.
pub fn write_rules(scratch: &Scratch) -> PathBuf {
    let file = scratch.0.join("rules.json");
    let rule = r#"{"url":"nowhere.test","hours":"09:00-18:00","browser":"Chrome"}"#;
    fs::write(&file, format!("[{}]", vec![rule; 100].join(","))).unwrap();
    file
}

/// The row those rules name. One that held for the link would open it with
/// this harmless program, which `look_for_a_rule` then sees.
pub fn row_the_rules_name() -> Choice {
    let program = if cfg!(windows) {
        "whoami.exe"
    } else {
        "/usr/bin/true"
    };
    let (program, args) = (program.into(), vec![]);
    Choice {
        browser: "Chrome".into(),
        profile: None,
        app: String::new(),
        picture: None,
        target: Target::Run { program, args },
        id: String::new(),
    }
}

/// Looks through all the rules in `file`, given the `row` they name.
pub fn look_for_a_rule(file: &Path, row: &Choice) {
    let rows = std::slice::from_ref(row);
    assert!(open_by_rule(file, "https://example.com", None, rows).opened_nothing());
}

/// What `open_by_rule` answers with. The steps are also built against the
/// last release, to compare the counts, and up to v0.3.0 it said only whether
/// a rule opened the link; now it gives the row.
trait Answer {
    fn opened_nothing(&self) -> bool;
}

impl Answer for bool {
    fn opened_nothing(&self) -> bool {
        !self
    }
}

impl<T> Answer for Option<T> {
    fn opened_nothing(&self) -> bool {
        self.is_none()
    }
}
