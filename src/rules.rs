//! Rules that skip the panel: the first one that matches a link says which
//! choice opens it.

mod parse;

use crate::{
    choice::Choice,
    launch,
    local_time::{self, Moment},
};
use std::{fs, io::ErrorKind, path::Path};

/// The app a link came from, as far as the system names it.
#[derive(Clone, Debug, Default)]
pub struct Sender {
    pub bundle_id: Option<String>,
    pub name: Option<String>,
}

/// One entry of the rules file. Every condition given has to hold.
#[derive(Debug, PartialEq)]
struct Rule {
    app: Option<String>,
    /// Days since Sunday.
    days: Option<Vec<u8>>,
    hours: Option<Hours>,
    browser: String,
    profile: Option<String>,
}

/// Minutes since midnight, `start` included and `end` not.
#[derive(Debug, PartialEq)]
struct Hours {
    start: u16,
    end: u16,
}

/// Open `url` as the rules in `file` say. False when the panel has to ask:
/// no rule matches, its row is gone, or it could not be launched.
pub fn open_by_rule(file: &Path, url: &str, sender: Option<&Sender>, choices: &[Choice]) -> bool {
    let Some(now) = local_time::now() else {
        return false;
    };
    let rules = read(file);
    let rule = rules.iter().find(|rule| rule.matches(sender, now));
    let choice = rule.and_then(|rule| rule.choice_in(choices));
    choice.is_some_and(|choice| launched(choice, url))
}

/// The rules in `file`, read afresh for each link. None without the file, or
/// when anything in it is wrong.
fn read(file: &Path) -> Vec<Rule> {
    let rules = match fs::read_to_string(file) {
        Ok(json) => parse::rules(&json),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(vec![]),
        Err(error) => Err(error.to_string()),
    };
    rules.unwrap_or_else(|reason| {
        eprintln!("doorman: ignoring {}: {reason}", file.display());
        vec![]
    })
}

// shortcut: only a program that cannot start counts as failed. One that starts
// and then fails, like Safari's script, loses the link; wait for its exit if
// that happens in practice.
fn launched(choice: &Choice, url: &str) -> bool {
    let opened = launch::open(&choice.target, url);
    if let Err(error) = &opened {
        eprintln!("doorman: could not open {}: {error}", choice.title());
    }
    opened.is_ok()
}

impl Rule {
    fn matches(&self, sender: Option<&Sender>, now: Moment) -> bool {
        let app = self.app.as_deref();
        let days = self.days.as_ref();
        app.is_none_or(|app| sender.is_some_and(|s| s.is_called(app)))
            && days.is_none_or(|days| days.contains(&now.weekday))
            && self.hours.as_ref().is_none_or(|h| h.contains(now.minute))
    }

    /// The row this rule names, by the names the panel shows.
    fn choice_in<'a>(&self, choices: &'a [Choice]) -> Option<&'a Choice> {
        let named = |c: &&Choice| c.browser == self.browser && c.profile == self.profile;
        choices.iter().find(named)
    }
}

impl Sender {
    /// Whether `app` is this app's name or bundle id, ignoring case.
    fn is_called(&self, app: &str) -> bool {
        let wanted = app.to_lowercase();
        let names = [&self.bundle_id, &self.name];
        names
            .into_iter()
            .flatten()
            .any(|n| n.to_lowercase() == wanted)
    }
}

impl Hours {
    /// A start later than the end wraps past midnight.
    fn contains(&self, minute: u16) -> bool {
        let (after_start, before_end) = (minute >= self.start, minute < self.end);
        if self.start < self.end {
            after_start && before_end
        } else {
            after_start || before_end
        }
    }
}

#[cfg(test)]
mod tests;
