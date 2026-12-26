//! A thread stands for another Doorman.

use super::*;
use crate::windows::{mailbox::Mailbox, testing::in_time};
use std::{sync::mpsc, thread};

const LONG: Duration = Duration::from_secs(10);

fn links() -> VecDeque<String> {
    ["https://a.x", "https://b.x"].map(String::from).into()
}

/// Whether a second Doorman of `name` got rid of its links, in time.
fn second(name: &'static str, patience: Duration) -> thread::JoinHandle<(bool, VecDeque<String>)> {
    thread::spawn(move || {
        let mut urls = links();
        (unless_first(name, &mut urls, patience).is_none(), urls)
    })
}

/// Be the first of `name` until the second is done; what arrives.
fn taken_from(
    second: &thread::JoinHandle<(bool, VecDeque<String>)>,
    mailbox: &Mailbox,
) -> VecDeque<String> {
    let mut taken = VecDeque::new();
    while taken.len() < 2 && !second.is_finished() {
        in_time(|| mailbox.wait());
        taken.extend(mailbox.take().into_iter().map(|link| link.url));
    }
    taken
}

#[test]
fn the_first_keeps_its_links_and_gets_those_of_the_second() {
    let (name, mut own) = ("DoormanTestHands", links());
    let _turn = unless_first(name, &mut own, LONG).expect("nobody else is");
    assert_eq!(own, links());
    // Not there yet when the second starts, which tries again.
    let second = second(name, LONG);
    thread::sleep(Duration::from_millis(50));
    let mailbox = Mailbox::open(name);
    assert_eq!(taken_from(&second, &mailbox), links());
    assert_eq!(in_time(|| second.join().unwrap()), (true, VecDeque::new()));
}

#[test]
fn the_second_becomes_first_when_that_one_ends() {
    let name = "DoormanTestEnds";
    let turn = unless_first(name, &mut links(), LONG);
    let second = second(name, LONG);
    thread::sleep(Duration::from_millis(50));
    assert!(!second.is_finished());
    drop(turn);
    assert_eq!(in_time(|| second.join().unwrap()), (false, links()));
}

#[test]
fn does_without_a_first_that_cannot_be_reached() {
    let name = "DoormanTestDeaf";
    let _turn = unless_first(name, &mut links(), LONG);
    let (tell, told) = mpsc::channel();
    let start = Instant::now();
    let second = second(name, Duration::from_millis(100));
    thread::spawn(move || tell.send(second.join().unwrap()));
    assert_eq!(told.recv_timeout(LONG).unwrap(), (false, links()));
    assert!(start.elapsed() >= Duration::from_millis(100));
}
