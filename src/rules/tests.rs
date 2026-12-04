use super::*;
use crate::choice::Target;
use std::path::PathBuf;

const MONDAY_NOON: Moment = Moment {
    weekday: 1,
    minute: 12 * 60,
};

fn rule(json: &str) -> Rule {
    parse::rules(&format!("[{json}]")).unwrap().remove(0)
}

fn slack() -> Sender {
    Sender {
        bundle_id: Some("com.tinyspeck.slackmacgap".into()),
        name: Some("Slack".into()),
    }
}

fn choice(profile: Option<&str>, program: &str) -> Choice {
    let (program, args) = (program.into(), vec![]);
    Choice {
        browser: "Brave".into(),
        profile: profile.map(String::from),
        app: String::new(),
        picture: None,
        target: Target::Run { program, args },
    }
}

/// A rules file of its own for one test, holding `json`.
fn file(name: &str, json: &str) -> PathBuf {
    let name = format!("doorman-rules-{name}-{}.json", std::process::id());
    let path = std::env::temp_dir().join(name);
    fs::write(&path, json).unwrap();
    path
}

fn opens(name: &str, json: &str, choices: &[Choice]) -> bool {
    let file = file(name, json);
    let opened = open_by_rule(&file, "https://x.y", None, choices);
    fs::remove_file(file).unwrap();
    opened
}

#[test]
fn matches_a_rule_without_conditions_always() {
    assert!(rule(r#"{"browser":"B"}"#).matches(None, MONDAY_NOON));
}

#[test]
fn matches_the_sender_by_name_or_bundle_id_in_any_case() {
    let by = |app: &str| rule(&format!(r#"{{"app":"{app}","browser":"B"}}"#));
    let matches = |app| by(app).matches(Some(&slack()), MONDAY_NOON);
    assert!(matches("slack"));
    assert!(matches("COM.TinySpeck.SlackMacGap"));
    assert!(!matches("Mail"));
    assert!(!by("Slack").matches(None, MONDAY_NOON));
    assert!(!by("").matches(Some(&Sender::default()), MONDAY_NOON));
}

#[test]
fn matches_only_on_the_days_given() {
    let on = |day: &str| rule(&format!(r#"{{"days":["{day}"],"browser":"B"}}"#));
    assert!(on("Mon").matches(None, MONDAY_NOON));
    assert!(!on("Tue").matches(None, MONDAY_NOON));
}

#[test]
fn includes_the_first_minute_of_the_hours_and_not_the_last() {
    let hours = Hours {
        start: 540,
        end: 1080,
    };
    let held = [539, 540, 1079, 1080].map(|minute| hours.contains(minute));
    assert_eq!(held, [false, true, true, false]);
}

#[test]
fn wraps_past_midnight_when_the_hours_start_later_than_they_end() {
    let night = Hours {
        start: 1320,
        end: 120,
    };
    let held = [1319, 1320, 0, 119, 120].map(|minute| night.contains(minute));
    assert_eq!(held, [false, true, true, true, false]);
}

#[test]
fn needs_every_condition_given_to_hold() {
    let all = rule(r#"{"app":"Slack","days":["Mon"],"hours":"09:00-18:00","browser":"B"}"#);
    let slack = slack();
    assert!(all.matches(Some(&slack), MONDAY_NOON));
    assert!(!all.matches(None, MONDAY_NOON));
    let tuesday = Moment {
        weekday: 2,
        ..MONDAY_NOON
    };
    assert!(!all.matches(Some(&slack), tuesday));
    let evening = Moment {
        minute: 1200,
        ..MONDAY_NOON
    };
    assert!(!all.matches(Some(&slack), evening));
}

#[test]
fn names_a_row_exactly_as_the_panel_does() {
    let rows = [choice(Some("Work"), "a"), choice(None, "b")];
    let title = |json: &str| rule(json).choice_in(&rows).map(Choice::title);
    assert_eq!(
        title(r#"{"browser":"Brave","profile":"Work"}"#),
        Some("Work")
    );
    assert_eq!(title(r#"{"browser":"Brave"}"#), Some("Brave"));
    assert_eq!(title(r#"{"browser":"Brave","profile":"work"}"#), None);
    assert_eq!(title(r#"{"browser":"brave"}"#), None);
}

#[test]
fn opens_with_the_first_rule_that_matches() {
    let json = r#"[{"app":"Slack","browser":"Brave","profile":"Broken"},
        {"browser":"Brave"},{"browser":"Brave","profile":"Broken"}]"#;
    let rows = [
        choice(Some("Broken"), "/nonexistent/browser"),
        choice(None, "/usr/bin/true"),
    ];
    assert!(opens("first", json, &rows));
}

#[test]
fn asks_when_the_matching_rule_names_a_row_that_is_gone() {
    let json = r#"[{"browser":"Brave","profile":"Gone"},{"browser":"Brave"}]"#;
    assert!(!opens("gone", json, &[choice(None, "/usr/bin/true")]));
}

#[test]
fn asks_when_the_browser_cannot_be_launched() {
    let rows = [choice(None, "/nonexistent/browser")];
    assert!(!opens("failed", r#"[{"browser":"Brave"}]"#, &rows));
}

#[test]
fn asks_without_a_rules_file_or_with_a_bad_one() {
    let rows = [choice(None, "/usr/bin/true")];
    assert!(!opens("bad", r#"[{"browser":"Brave"},{}]"#, &rows));
    let missing = Path::new("/nonexistent/rules.json");
    assert!(read(missing).is_empty());
    // A directory is there but cannot be read as a file.
    assert!(read(&std::env::temp_dir()).is_empty());
}
