//! Opens links with stand-in programs, for a user who has answers ready.
//! None of the programs opens a window: a console would take the keyboard
//! from the picker of another test.

use super::*;
use crate::windows::{
    first::Turn,
    testing::{choice, in_time},
};
use doorman::choice::Target;
use std::{collections::VecDeque, env, fs, process};

/// Gone names a program that is not there, Breaks starts one that ends with
/// an error, and Works one that ends well.
fn rows() -> Vec<Choice> {
    // Given a link for a library, it ends with an error and says nothing.
    let breaks = Target::Run {
        program: "regsvr32.exe".into(),
        args: vec!["/s".into()],
    };
    vec![
        choice("Gone", "/nonexistent"),
        Choice {
            target: breaks,
            ..choice("Breaks", "breaks.exe")
        },
        choice("Works", "dllhost.exe"),
    ]
}

/// Whatever keys another test holds down.
fn arrived(url: &str) -> Link {
    Link::arriving(url.into(), false)
}

/// Answers with these rows in turn, then with none. Notes what it is asked
/// and told.
#[derive(Default)]
struct Script {
    answers: RefCell<VecDeque<Option<usize>>>,
    noted: RefCell<Vec<String>>,
    /// Whether a browser came up for a link already, at each question.
    explained: RefCell<Vec<bool>>,
}

impl User for &Script {
    fn ask(
        &self,
        url: &str,
        choices: &mut [Choice],
        launched: &RefCell<Launched>,
    ) -> Option<usize> {
        assert_eq!(choices.len(), rows().len());
        self.noted.borrow_mut().push(format!("asked for {url}"));
        let explains = launched
            .borrow_mut()
            .explains("dllhost.exe", Instant::now());
        self.explained.borrow_mut().push(explains);
        self.answers.borrow_mut().pop_front().flatten()
    }

    fn tell(&self, failure: &NotOpened) {
        let said = failure.to_string();
        let row = said.split(": ").next().unwrap();
        self.noted.borrow_mut().push(row.into());
    }

    fn leave_alone(&self) {
        self.noted.borrow_mut().push("left alone".into());
    }
}

/// What a user with `answers` notes when `urls` arrive, with `rules`.
fn noted(name: &str, rules: &str, urls: &[&str], answers: &[Option<usize>]) -> Script {
    let file = env::temp_dir().join(format!("doorman-{name}-{}.json", process::id()));
    fs::write(&file, rules).unwrap();
    let script = Script::default();
    script.answers.borrow_mut().extend(answers);
    let mailbox = Mailbox::open(&format!("DoormanTestApp{name}"));
    let mut app = App::new(&script, &mailbox, file.clone(), rows);
    let links = urls.iter().map(|url| arrived(url));
    in_time(|| app.open(links.collect()));
    drop(app);
    fs::remove_file(file).unwrap();
    script
}

#[test]
fn asks_about_each_link_in_turn() {
    let user = noted(
        "Turns",
        "[]",
        &["https://a.x", "https://b.x"],
        &[None, Some(2)],
    );
    let noted = user.noted.take();
    assert_eq!(
        noted[..2],
        ["asked for https://a.x", "asked for https://b.x"]
    );
    // Once there is no more to ask, and again when the browser has its link.
    assert_eq!(noted[2..], ["left alone", "left alone"]);
}

#[test]
fn asks_again_at_once_when_a_program_cannot_start() {
    let user = noted("Gone", "[]", &["https://a.x"], &[Some(0), None]);
    let asked = "asked for https://a.x";
    let failed = "could not open Browser Gone";
    assert_eq!(user.noted.take(), [asked, failed, asked, "left alone"]);
}

#[test]
fn a_link_its_browser_failed_to_open_comes_back_with_why() {
    let user = noted("Breaks", "[]", &["https://a.x"], &[Some(1), None]);
    let asked = "asked for https://a.x";
    let failed = "could not open Browser Breaks";
    let noted = user.noted.take();
    assert_eq!(noted, [asked, "left alone", failed, asked, "left alone"]);
}

#[test]
fn rules_open_a_link_unasked_and_the_user_hears_when_that_fails() {
    let works = r#"[{"url":"a.x","browser":"Browser","profile":"Works"}]"#;
    let user = noted("Rule", works, &["https://a.x"], &[]);
    assert_eq!(user.noted.take(), ["left alone", "left alone"]);
    let breaks = r#"[{"browser":"Browser","profile":"Breaks"}]"#;
    let user = noted("RuleBreaks", breaks, &["https://a.x"], &[None]);
    let failed = "could not open Browser Breaks";
    let asked = "asked for https://a.x";
    assert_eq!(
        user.noted.take(),
        ["left alone", failed, asked, "left alone"]
    );
}

#[test]
fn a_browser_just_given_a_link_may_come_up_during_the_next_picker() {
    let user = noted(
        "Comes",
        "[]",
        &["https://a.x", "https://b.x"],
        &[Some(2), None],
    );
    assert_eq!(user.explained.take(), [false, true]);
}

#[test]
fn opens_links_that_arrive_while_it_waits_for_a_browser() {
    let (name, script) = ("DoormanTestAppArrives", Script::default());
    let turn = Turn::at(name);
    assert!(turn.is_mine(Duration::ZERO));
    let mailbox = Mailbox::open(name);
    let mut app = App::new(&script, &mailbox, PathBuf::from("/nonexistent"), rows);
    // A browser still has a link, until the other thread says it opened it.
    app.queue.arrive(arrived("https://a.x"));
    let sent = app.queue.take_next().unwrap();
    app.queue.started();
    let (report, waker) = (app.outcomes.0.clone(), mailbox.waker());
    let other = thread::spawn(move || {
        let mut urls = VecDeque::from(["https://late.x".into()]);
        assert!(hand_over::unless_first(name, &mut urls, PATIENCE).is_none());
        let (row, failure) = ("Works".into(), None);
        _ = report.send(Outcome { sent, row, failure });
        waker.wake();
    });
    in_time(|| app.open(vec![]));
    other.join().unwrap();
    let noted = script.noted.take();
    assert!(
        noted.contains(&"asked for https://late.x".into()),
        "{noted:?}"
    );
}
