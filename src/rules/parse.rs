//! Reads the rules file's JSON. Anything it does not understand rejects the
//! whole file: a rule half read could open links where nobody asked.

use super::{Hours, Rule};
use serde_json::{Map, Value};

const KEYS: [&str; 5] = ["app", "days", "hours", "browser", "profile"];
/// In the order of `Moment::weekday`.
const DAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];

/// The rules in `json`, or what is wrong with it.
pub(super) fn rules(json: &str) -> Result<Vec<Rule>, String> {
    let value: Value = serde_json::from_str(json).map_err(|e| e.to_string())?;
    let list = value.as_array().ok_or("not a list of rules")?;
    list.iter().map(rule).collect()
}

fn rule(value: &Value) -> Result<Rule, String> {
    let object = value.as_object().ok_or("a rule is not an object")?;
    if let Some(key) = object.keys().find(|k| !KEYS.contains(&k.as_str())) {
        return Err(format!("unknown key \"{key}\""));
    }
    Ok(Rule {
        app: text(object, "app")?,
        days: object.get("days").map(days).transpose()?,
        hours: text(object, "hours")?.map(|h| hours(&h)).transpose()?,
        browser: text(object, "browser")?.ok_or("a rule has no browser")?,
        profile: text(object, "profile")?,
    })
}

fn text(object: &Map<String, Value>, key: &str) -> Result<Option<String>, String> {
    let string = |value: &Value| {
        let text = value.as_str().map(String::from);
        text.ok_or_else(|| format!("\"{key}\" is not a string"))
    };
    object.get(key).map(string).transpose()
}

fn days(value: &Value) -> Result<Vec<u8>, String> {
    let list = value.as_array().ok_or("\"days\" is not a list")?;
    list.iter().map(day).collect()
}

fn day(value: &Value) -> Result<u8, String> {
    let found = DAYS.iter().position(|&day| value.as_str() == Some(day));
    let number = found.map(|number| number as u8);
    number.ok_or_else(|| format!("unknown day {value}"))
}

fn hours(text: &str) -> Result<Hours, String> {
    let ends = text.split_once('-');
    let ends = ends.and_then(|(start, end)| Some((minute(start)?, minute(end)?)));
    // The same time twice would be a range that never holds.
    let range = ends.filter(|(start, end)| start != end);
    let hours = range.map(|(start, end)| Hours { start, end });
    hours.ok_or_else(|| format!("bad hours \"{text}\""))
}

/// Minutes since midnight for "HH:MM".
fn minute(text: &str) -> Option<u16> {
    let (hour, minute) = text.split_once(':')?;
    Some(two_digits(hour, 24)? * 60 + two_digits(minute, 60)?)
}

fn two_digits(text: &str, below: u16) -> Option<u16> {
    let digits = text.len() == 2 && text.bytes().all(|b| b.is_ascii_digit());
    let number = text.parse().ok().filter(|&n| n < below);
    number.filter(|_| digits)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_every_key_of_a_rule() {
        let json = r#"[{"app":"Slack","days":["Sun","Sat"],"hours":"09:00-18:30",
            "browser":"Brave","profile":"Work"}]"#;
        let rule = Rule {
            app: Some("Slack".into()),
            days: Some(vec![0, 6]),
            hours: Some(Hours {
                start: 540,
                end: 1110,
            }),
            browser: "Brave".into(),
            profile: Some("Work".into()),
        };
        assert_eq!(rules(json), Ok(vec![rule]));
        assert_eq!(rules("[]"), Ok(vec![]));
    }

    #[test]
    fn says_what_is_wrong_with_the_file() {
        let bad = [
            ("{}", "not a list of rules"),
            ("[1]", "a rule is not an object"),
            (r#"[{"browser":"B","url":"x"}]"#, "unknown key \"url\""),
            (r#"[{"app":"Slack"}]"#, "a rule has no browser"),
            (r#"[{"browser":1}]"#, "\"browser\" is not a string"),
            (
                r#"[{"browser":"B","profile":null}]"#,
                "\"profile\" is not a string",
            ),
            (
                r#"[{"browser":"B","days":"Mon"}]"#,
                "\"days\" is not a list",
            ),
            (r#"[{"browser":"B","days":["mon"]}]"#, "unknown day \"mon\""),
            (
                r#"[{"browser":"B","hours":9}]"#,
                "\"hours\" is not a string",
            ),
        ];
        for (json, reason) in bad {
            assert_eq!(rules(json), Err(reason.into()), "{json}");
        }
        assert!(rules("[").is_err());
    }

    #[test]
    fn rejects_hours_it_cannot_read() {
        let bad = [
            "09:00",
            "9:00-18:00",
            "09:00-24:00",
            "09:60-18:00",
            "09-18",
            "+9:00-18:00",
            "09:00-09:00",
        ];
        for text in bad {
            assert!(hours(text).is_err(), "{text}");
        }
    }

    #[test]
    fn rejects_the_whole_file_for_one_bad_rule() {
        let json = r#"[{"browser":"B"},{"browser":"B","hour":"09:00-10:00"}]"#;
        assert!(rules(json).is_err());
    }
}
