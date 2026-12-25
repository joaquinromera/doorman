//! Giving links to browsers, and hearing whether they got them.

use super::{app, link::Link, links::Links};
use doorman::{
    choice::Choice,
    launch::{self, NotOpened},
    link_queue::Queued,
};
use gtk::{gio, glib, prelude::*};
use std::{
    rc::Rc,
    sync::mpsc::{self, Receiver, RecvTimeoutError},
    time::{Duration, Instant},
};

/// How long the program started for a link may take to fail. Most are scripts
/// that start the browser, or `snap` or `flatpak`: without a browser to start
/// they end within a moment. One still running by then is the browser, which
/// ends when it is quit, whichever way.
const TIME_TO_FAIL: Duration = Duration::from_secs(3);

type Ended = Result<(), NotOpened>;

/// Open the link of `queued` as the rules say, and listen for its browser
/// failing. False when the picker has to ask.
pub fn opened_by_rule(
    app: &gtk::Application,
    links: &Rc<Links>,
    queued: &Queued<Link>,
    choices: &[Choice],
) -> bool {
    let (tell, told) = mpsc::channel();
    let on_exit = move |ended| _ = tell.send(ended);
    let row = queued.link.open_by_rule(&links.rules, choices, on_exit);
    row.inspect(|row| listen(app, links, queued, row, told))
        .is_some()
}

/// Open the link of `queued` with the row picked for it, and listen for its
/// browser failing. Why, when its program cannot even be started.
pub fn open_picked(
    app: &gtk::Application,
    links: &Rc<Links>,
    queued: &Queued<Link>,
    row: &Choice,
) -> Result<(), NotOpened> {
    let (tell, told) = mpsc::channel();
    launch::open_row_then(row, &queued.link.url, move |ended| _ = tell.send(ended))?;
    listen(app, links, queued, row, told);
    Ok(())
}

/// A program was started to open `queued`, the link taken last, with `row`.
/// If it fails, which `told` says, the link gets the picker, before those
/// that came later. The app stays until that is known.
fn listen(
    app: &gtk::Application,
    links: &Rc<Links>,
    queued: &Queued<Link>,
    row: &Choice,
    told: Receiver<Ended>,
) {
    links.queue.borrow_mut().started();
    links.launches.add(&row.id, Instant::now());
    let (app, links) = (app.clone(), links.clone());
    let (sent, row) = (queued.clone(), row.id.clone());
    let stay = app.hold();
    glib::spawn_future_local(async move {
        let ended = gio::spawn_blocking(move || failed_within(TIME_TO_FAIL, &told)).await;
        match ended.expect("waiting does not panic") {
            None => links.queue.borrow_mut().opened(),
            Some(why) => ask_again(&links, sent, row, why),
        }
        app::work_through_waiting_links(&app, &links);
        drop(stay);
    });
}

/// Why the program failed, if `told` says so within `limit`.
fn failed_within(limit: Duration, told: &Receiver<Ended>) -> Option<NotOpened> {
    let ended = told.recv_timeout(limit);
    let still_runs = |_: RecvTimeoutError| Ok(());
    ended.unwrap_or_else(still_runs).err()
}

/// Have `sent`, which `row` failed to open, wait for the picker.
fn ask_again(links: &Links, mut sent: Queued<Link>, row: String, why: NotOpened) {
    eprintln!("doorman: {why}");
    links.launches.failed(&row);
    sent.link.failed_with(row, why.reason);
    links.queue.borrow_mut().failed(sent);
}

#[cfg(test)]
mod tests;
