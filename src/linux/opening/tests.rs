//! Opens links with stand-in programs, and checks which come back.

use super::*;
use crate::linux::testing::{application, choice, texts, wait_until};
use doorman::choice::Target;
use std::{env, fs, path::PathBuf};

/// Broken starts a program that ends with an error, Gone names one that is
/// not there, and Works starts one that ends well.
fn rows() -> Vec<Choice> {
    let row = |(title, program): (&str, &str)| {
        let (program, args) = (program.into(), vec![]);
        let target = Target::Run { program, args };
        let id = title.into();
        Choice {
            target,
            id,
            ..choice(title, None)
        }
    };
    let programs = [
        ("Broken", "/usr/bin/false"),
        ("Gone", "/nonexistent/browser"),
        ("Works", "/usr/bin/true"),
    ];
    programs.map(row).into()
}

/// The app with `urls` taken, under a rule for each row: links that contain
/// its title open with it.
struct Taken {
    app: gtk::Application,
    links: Rc<Links>,
    rules: PathBuf,
}

impl Drop for Taken {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.rules);
    }
}

fn take(test: &str, urls: &[&str]) -> Taken {
    let name = format!("doorman-opening-{test}-{}.json", std::process::id());
    let rules = env::temp_dir().join(name);
    let rule = |row: Choice| {
        let title = row.title();
        format!(r#"{{"url":"{title}","browser":"Chrome","profile":"{title}"}}"#)
    };
    let all: Vec<_> = rows().into_iter().map(rule).collect();
    fs::write(&rules, format!("[{}]", all.join(","))).unwrap();
    let (app, links) = (application(), Links::new(rules.clone(), rows));
    links.add(urls.iter().map(|url| url.to_string()));
    app::work_through_waiting_links(&app, &links);
    Taken { app, links, rules }
}

impl Taken {
    /// Everything the one picker up says, or nothing without one.
    fn says(&self) -> Vec<String> {
        let windows = self.app.windows();
        assert!(windows.len() <= 1, "one picker at a time");
        let content = windows.first().and_then(|window| window.child());
        content.map_or(vec![], |content| texts(&content))
    }

    fn wait_for_picker(&self, url: &str) {
        let up = || self.says().iter().any(|text| text == url);
        wait_until(&format!("a picker for {url}"), up);
    }

    /// The first line of the row that says it failed, and what it says.
    fn failed_row(&self) -> Option<(String, String)> {
        let says = self.says();
        let at = says
            .iter()
            .position(|text| text.starts_with("Could not open"))?;
        Some((says[at - 2].clone(), says[at].clone()))
    }

    fn close_picker(&self) {
        self.app.windows()[0].close();
    }

    /// Search for the row `title` in the picker that is up, and press Return.
    fn pick(&self, title: &str) {
        let content = self.app.windows()[0].child().unwrap();
        let search = content.first_child().and_downcast::<gtk::Entry>();
        let search = search.expect("the search field comes first");
        search.set_text(title);
        search.emit_activate();
    }

    /// Whether a row was given a link and may take the keyboard.
    fn has_launched(&self) -> bool {
        self.links.launches.blame_one(Instant::now())
    }
}

fn broken() -> Option<(String, String)> {
    let line = "Could not open: exit status: 1";
    Some(("Broken".into(), line.into()))
}

#[gtk::test]
fn asks_about_a_link_whose_rule_starts_a_browser_that_fails() {
    let taken = take("rule", &["https://Broken.x"]);
    assert!(taken.says().is_empty(), "nothing to ask yet");
    taken.wait_for_picker("https://Broken.x");
    assert_eq!(taken.failed_row(), broken());
    assert!(!taken.has_launched());
    taken.close_picker();
    assert!(taken.says().is_empty());
}

#[gtk::test]
fn asks_again_about_a_link_picked_for_a_browser_that_fails() {
    let taken = take("pick", &["https://a.x"]);
    taken.pick("Broken");
    assert!(taken.says().is_empty(), "the picker goes at once");
    taken.wait_for_picker("https://a.x");
    assert_eq!(taken.failed_row(), broken());
    taken.close_picker();
}

#[gtk::test]
fn a_link_that_failed_waits_behind_the_picker_that_is_up() {
    let urls = ["https://Broken.x", "https://b.x", "https://c.x"];
    let taken = take("order", &urls);
    taken.wait_for_picker("https://b.x");
    // Long enough for it to fail; the picker that is up stays.
    let later = Instant::now() + Duration::from_millis(300);
    wait_until("the first link fails", || Instant::now() > later);
    taken.wait_for_picker("https://b.x");
    taken.close_picker();
    taken.wait_for_picker("https://Broken.x");
    taken.close_picker();
    taken.wait_for_picker("https://c.x");
    assert_eq!(taken.failed_row(), None);
    taken.close_picker();
}

#[gtk::test]
fn is_done_with_a_link_its_browser_took() {
    let taken = take("well", &["https://Works.x"]);
    wait_until("it was opened", || taken.links.queue.borrow().is_done());
    assert!(taken.says().is_empty());
    assert!(taken.has_launched());
}

#[gtk::test]
fn says_at_once_that_a_picked_program_cannot_start() {
    let taken = take("gone", &["https://a.x"]);
    taken.pick("Gone");
    let (row, says) = taken.failed_row().expect("the picker stays");
    assert_eq!(row, "Gone");
    assert!(says.starts_with("Could not open: "));
    assert!(!taken.has_launched());
    taken.close_picker();
}

#[test]
fn a_program_still_running_when_time_is_up_has_the_link() {
    let (tell, told) = mpsc::channel();
    assert_eq!(failed_within(Duration::from_millis(1), &told), None);
    tell.send(Ok(())).unwrap();
    assert_eq!(failed_within(TIME_TO_FAIL, &told), None);
}
