use super::*;
use crate::choice::Target;

const MONDAY_NOON: Moment = Moment {
    weekday: 1,
    minute: 12 * 60,
};
const LINK: &str = "https://x.y";

fn rule(json: &str) -> Rule {
    parse::rules(&format!("[{json}]")).unwrap().remove(0)
}

fn sender(names: &[&str]) -> Sender {
    let names = names.iter().map(|name| (*name).into()).collect();
    Sender { names }
}

fn slack() -> Sender {
    sender(&["com.tinyspeck.slackmacgap", "Slack"])
}

pub(super) fn brave(profile: Option<&str>, program: &str) -> Choice {
    let (program, args) = (program.into(), vec![]);
    Choice {
        browser: "Brave".into(),
        profile: profile.map(String::from),
        app: String::new(),
        picture: None,
        target: Target::Run { program, args },
        id: String::new(),
    }
}

#[test]
fn matches_a_rule_without_conditions_always() {
    assert!(rule(r#"{"browser":"B"}"#).matches(LINK, None, MONDAY_NOON));
}

#[test]
fn matches_the_sender_by_name_or_bundle_id_in_any_case() {
    let by = |app: &str| rule(&format!(r#"{{"app":"{app}","browser":"B"}}"#));
    let matches = |app| by(app).matches(LINK, Some(&slack()), MONDAY_NOON);
    assert!(matches("slack"));
    assert!(matches("COM.TinySpeck.SlackMacGap"));
    assert!(!matches("Mail"));
    assert!(!by("Slack").matches(LINK, None, MONDAY_NOON));
    assert!(!by("").matches(LINK, Some(&Sender::default()), MONDAY_NOON));
}

#[test]
fn matches_the_sender_by_any_of_its_names() {
    // WhatsApp shows its name behind a mark nobody sees or types.
    let names = ["net.whatsapp.WhatsApp", "\u{200e}WhatsApp", "WhatsApp"];
    let named = rule(r#"{"app":"whatsapp","browser":"B"}"#);
    assert!(named.matches(LINK, Some(&sender(&names)), MONDAY_NOON));
    assert!(!named.matches(LINK, Some(&sender(&names[..2])), MONDAY_NOON));
}

#[test]
fn matches_text_anywhere_in_the_link_in_any_case() {
    let with = |text: &str| rule(&format!(r#"{{"url":"{text}","browser":"B"}}"#));
    let matches = |text, link| with(text).matches(link, None, MONDAY_NOON);
    assert!(matches("github", "https://github.com/rust-lang/rust"));
    assert!(matches("GitHub.com/", "https://GITHUB.com/"));
    let wrapped = "https://slack-redir.net/link?url=https%3A%2F%2Fgithub.com";
    assert!(matches("github", wrapped));
    assert!(!matches("github", "https://gitlab.com/"));
}

#[test]
fn matches_only_on_the_days_given() {
    let on = |day: &str| rule(&format!(r#"{{"days":["{day}"],"browser":"B"}}"#));
    assert!(on("Mon").matches(LINK, None, MONDAY_NOON));
    assert!(!on("Tue").matches(LINK, None, MONDAY_NOON));
}

#[test]
fn needs_every_condition_given_to_hold() {
    let all =
        rule(r#"{"url":"x.y","app":"Slack","days":["Mon"],"hours":"09:00-18:00","browser":"B"}"#);
    let slack = slack();
    assert!(all.matches(LINK, Some(&slack), MONDAY_NOON));
    assert!(!all.matches("https://a.b", Some(&slack), MONDAY_NOON));
    assert!(!all.matches(LINK, None, MONDAY_NOON));
    let tuesday = Moment {
        weekday: 2,
        ..MONDAY_NOON
    };
    assert!(!all.matches(LINK, Some(&slack), tuesday));
    let evening = Moment {
        minute: 1200,
        ..MONDAY_NOON
    };
    assert!(!all.matches(LINK, Some(&slack), evening));
}

#[test]
fn names_a_row_as_the_panel_does_in_any_case() {
    let rows = [brave(Some("Work"), "a"), brave(None, "b")];
    let title = |json: &str| rule(json).row.only_in(&rows).ok().map(Choice::title);
    assert_eq!(
        title(r#"{"browser":"Brave","profile":"Work"}"#),
        Some("Work")
    );
    assert_eq!(title(r#"{"browser":"Brave"}"#), Some("Brave"));
    assert_eq!(
        title(r#"{"browser":"brave","profile":"WORK"}"#),
        Some("Work")
    );
    assert_eq!(title(r#"{"browser":"Brave","profile":"Home"}"#), None);
    assert_eq!(title(r#"{"browser":"Chrome"}"#), None);
}

#[test]
fn says_why_a_rule_finds_no_single_row_and_which_rows_there_are() {
    let rows = [
        brave(Some("Work"), "a"),
        brave(Some("WORK"), "b"),
        brave(None, "c"),
    ];
    let reason = |json: &str| rule(json).row.only_in(&rows).err().unwrap();
    let named = "the rows are Brave Work, Brave WORK, Brave";
    assert_eq!(
        reason(r#"{"browser":"Brave","profile":"work"}"#),
        format!("a rule needs one row named Brave work, there are 2; {named}")
    );
    assert_eq!(
        reason(r#"{"browser":"Chrome"}"#),
        format!("a rule needs one row named Chrome, there are 0; {named}")
    );
}

mod on_disk;
