//! The Windows app: takes the links of every Doorman started, opens each by
//! rule or asks what opens it, in turn, and ends when none are left. It stays
//! until each browser has its link: one that fails to open it gets asked
//! about again.

use super::{
    arrival, hand_over,
    mailbox::Mailbox,
    user::{AtTheScreen, User},
};
use doorman::{
    all_choices,
    choice::Choice,
    launch::{self, NotOpened},
    launched::Launched,
    link::Link,
    link_queue::{LinkQueue, Queued},
};
use std::{
    cell::RefCell,
    collections::VecDeque,
    path::PathBuf,
    sync::mpsc::{self, Receiver, Sender},
    thread,
    time::{Duration, Instant},
};

/// What the turn and the mailbox go by.
const NAME: &str = "Doorman";

/// How long to try to reach the first Doorman before doing without it.
const PATIENCE: Duration = Duration::from_secs(5);

/// Open `urls`. Windows starts a Doorman for each link.
pub fn run(mut urls: VecDeque<String>) {
    let Some(_turn) = hand_over::unless_first(NAME, &mut urls, PATIENCE) else {
        return;
    };
    let mut links: Vec<_> = urls.into_iter().filter_map(arrival::of).collect();
    // Another link may arrive in the moment the last one is done.
    while !links.is_empty() {
        let mailbox = Mailbox::open(NAME);
        let user = AtTheScreen::default();
        App::new(user, &mailbox, doorman::rules_file(), all_choices).open(links);
        links = mailbox.close();
    }
}

struct App<'a, U> {
    user: U,
    mailbox: &'a Mailbox,
    rules: PathBuf,
    find_choices: fn() -> Vec<Choice>,
    queue: LinkQueue<Link>,
    /// The browsers just given a link, by a rule or by the user.
    launched: RefCell<Launched>,
    outcomes: (Sender<Outcome>, Receiver<Outcome>),
}

/// How giving a link to a browser went.
struct Outcome {
    sent: Queued<Link>,
    /// The id of the row it was opened with.
    row: String,
    failure: Option<NotOpened>,
}

/// Tells how the program started for a link ended.
type Told = Receiver<Result<(), NotOpened>>;

impl<'a, U: User> App<'a, U> {
    fn new(
        user: U,
        mailbox: &'a Mailbox,
        rules: PathBuf,
        find_choices: fn() -> Vec<Choice>,
    ) -> Self {
        Self {
            user,
            mailbox,
            rules,
            find_choices,
            queue: LinkQueue::default(),
            launched: RefCell::default(),
            outcomes: mpsc::channel(),
        }
    }

    /// Open `links` and those that arrive meanwhile, until none is left that
    /// waits or could come back.
    fn open(&mut self, links: Vec<Link>) {
        links.into_iter().for_each(|link| self.queue.arrive(link));
        loop {
            self.hear_news();
            if let Some(queued) = self.queue.take_next() {
                self.open_one(queued);
                continue;
            }
            self.user.leave_alone();
            if self.queue.is_done() || !self.mailbox.wait() {
                return;
            }
        }
    }

    /// Queue the links that arrived, and those a browser failed to open.
    fn hear_news(&mut self) {
        let arrived = self.mailbox.take();
        arrived.into_iter().for_each(|link| self.queue.arrive(link));
        for Outcome {
            mut sent,
            row,
            failure,
        } in self.outcomes.1.try_iter()
        {
            let Some(why) = failure else {
                self.queue.opened();
                continue;
            };
            sent.link.failed_with(row, why);
            self.queue.failed(sent);
        }
    }

    /// Open the link of `queued` as the rules or else the user say, if they
    /// do, and listen for its browser failing.
    fn open_one(&mut self, queued: Queued<Link>) {
        let mut choices = (self.find_choices)();
        if let Some((row, told)) = self.open_by_rule(&queued.link, &choices) {
            return self.listen(queued, row, told);
        }
        if let Some((row, told)) = self.open_as_picked(&queued.link, &mut choices) {
            self.listen(queued, row, told);
        }
    }

    fn open_by_rule<'c>(&self, link: &Link, choices: &'c [Choice]) -> Option<(&'c Choice, Told)> {
        let (tell, told) = mpsc::channel();
        let row = link.open_by_rule(&self.rules, choices, move |ended| _ = tell.send(ended))?;
        Some((row, told))
    }

    /// Ask until a program could be started, or the user wants none.
    fn open_as_picked<'c>(
        &self,
        link: &Link,
        choices: &'c mut [Choice],
    ) -> Option<(&'c Choice, Told)> {
        let earlier = link.failure.iter();
        earlier.for_each(|(_, why)| self.user.tell(why));
        loop {
            let row = self.user.ask(&link.url, choices, &self.launched)?;
            let (tell, told) = mpsc::channel();
            match launch::open_row_then(&choices[row], &link.url, move |ended| _ = tell.send(ended))
            {
                Ok(()) => return Some((&choices[row], told)),
                Err(why) => self.user.tell(&why),
            }
        }
    }

    /// A program was started to open `queued` with `row`. If it fails, which
    /// `told` says, the link waits again, before those that came later.
    fn listen(&mut self, queued: Queued<Link>, row: &Choice, told: Told) {
        self.queue.started();
        self.note_launch(queued.place(), &row.app);
        let (report, waker) = (self.outcomes.0.clone(), self.mailbox.waker());
        let (sent, row) = (queued, row.id.clone());
        thread::spawn(move || {
            let failure = launch::failure_told(&told);
            _ = report.send(Outcome { sent, row, failure });
            waker.wake();
        });
    }

    /// `app` was given the link at `place`, and is about to come up for it.
    fn note_launch(&self, place: usize, app: &str) {
        let (mut launched, now) = (self.launched.borrow_mut(), Instant::now());
        launched.add(place, app, now);
        // The program started is the browser, so when it ends says nothing.
        launched.ended(place, now);
    }
}

#[cfg(test)]
mod tests;
