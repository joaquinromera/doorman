//! The rows just given a link. A row is a browser in one of its profiles, and
//! is about to put up or raise the window its links open in. The window
//! manager gives that window the keyboard, which a picker already up for the
//! next link then loses.

use std::{
    cell::{Cell, RefCell},
    collections::VecDeque,
    time::{Duration, Instant},
};

/// How long after it was given a link a row may still take the keyboard. A
/// running browser does within 100 ms and a closed one within a second, but
/// the first start of a Flatpak browser can take five.
const TIME_TO_SHOW: Duration = Duration::from_secs(5);

/// How long the keyboard may go on being taken once a row took it. One can
/// take it several times within some 20 ms: for each of the links it was
/// given, or as it starts.
const TIME_TO_SETTLE: Duration = Duration::from_millis(500);

#[derive(Default)]
pub struct Launches {
    /// The rows that may still take the keyboard, by the id of their choice,
    /// each once with when it was last given a link.
    waiting: RefCell<VecDeque<(String, Instant)>>,
    /// When a row was last taken off `waiting` for a lost keyboard.
    blamed: Cell<Option<Instant>>,
}

impl Launches {
    /// `row` was given a link at `now`. However many it is given, it is one
    /// row that may take the keyboard, counted from the last link.
    pub fn add(&self, row: &str, now: Instant) {
        let mut waiting = self.waiting.borrow_mut();
        waiting.retain(|(other, _)| other != row);
        waiting.push_back((row.into(), now));
    }

    /// `row` failed to open its link, so it puts up no window.
    pub fn failed(&self, row: &str) {
        self.waiting.borrow_mut().retain(|(other, _)| other != row);
    }

    /// Whether one of the rows may be why the keyboard was lost at `now`.
    /// That takes the row off those waiting, and the losses that follow until
    /// it has settled are put down to it as well. After that it is no reason
    /// any more, until it is given another link.
    pub fn blame_one(&self, now: Instant) -> bool {
        if !self.is_settling(now) {
            self.blamed.set(self.take_one(now).then_some(now));
        }
        self.is_settling(now)
    }

    fn is_settling(&self, now: Instant) -> bool {
        let blamed = self.blamed.get();
        blamed.is_some_and(|blamed| now - blamed <= TIME_TO_SETTLE)
    }

    /// Take the row that has waited longest off those that may still take the
    /// keyboard at `now`; whether there was one.
    fn take_one(&self, now: Instant) -> bool {
        let mut waiting = self.waiting.borrow_mut();
        waiting.retain(|(_, given)| now - *given <= TIME_TO_SHOW);
        waiting.pop_front().is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What `blame_one` says of a keyboard lost at each of `losses`, after
    /// each of `links` was given to a row. Times are in milliseconds.
    fn blamed<const N: usize>(links: &[(&str, u64)], losses: [u64; N]) -> [bool; N] {
        let (launches, zero) = (Launches::default(), Instant::now());
        let at = |ms| zero + Duration::from_millis(ms);
        links
            .iter()
            .for_each(|&(row, ms)| launches.add(row, at(ms)));
        losses.map(|ms| launches.blame_one(at(ms)))
    }

    #[test]
    fn no_row_is_to_blame_when_none_was_given_a_link() {
        assert_eq!(blamed(&[], [0]), [false]);
    }

    #[test]
    fn a_row_is_to_blame_up_to_five_seconds_after_its_link() {
        assert_eq!(blamed(&[("a", 1000)], [6000]), [true]);
        assert_eq!(blamed(&[("a", 1000)], [6001]), [false]);
    }

    #[test]
    fn a_row_stays_to_blame_for_half_a_second_and_no_longer() {
        // Counted from the first loss: those between do not prolong it.
        let losses = [100, 120, 600, 601];
        assert_eq!(blamed(&[("a", 0)], losses), [true, true, true, false]);
    }

    #[test]
    fn a_row_that_takes_the_keyboard_twice_leaves_another_its_turn() {
        // One was closed; the other is slower to start.
        let links = [("a", 0), ("b", 0)];
        let losses = [500, 520, 3000, 3501];
        assert_eq!(blamed(&links, losses), [true, true, true, false]);
    }

    #[test]
    fn a_row_given_several_links_is_to_blame_once_for_all() {
        // As a running browser takes it, once for each link.
        let links = [("a", 0), ("a", 1), ("a", 2)];
        let losses = [35, 42, 54, 1000];
        assert_eq!(blamed(&links, losses), [true, true, true, false]);
    }

    #[test]
    fn a_row_given_another_link_may_take_the_keyboard_later() {
        assert_eq!(blamed(&[("a", 0), ("a", 3000)], [7000]), [true]);
    }

    #[test]
    fn a_row_given_its_link_too_long_ago_leaves_the_blame_to_a_later_one() {
        let links = [("a", 0), ("b", 3000)];
        assert_eq!(blamed(&links, [6000, 7000]), [true, false]);
    }

    #[test]
    fn the_row_that_has_waited_longest_since_its_last_link_is_blamed_first() {
        // The first loss is put down to b, so a is left for the second.
        let links = [("a", 0), ("b", 1), ("a", 2000)];
        assert_eq!(blamed(&links, [2100, 7000]), [true, true]);
    }

    #[test]
    fn a_row_that_failed_is_not_to_blame() {
        let (launches, now) = (Launches::default(), Instant::now());
        ["a", "b"].iter().for_each(|row| launches.add(row, now));
        launches.failed("a");
        assert!(launches.blame_one(now), "b may still come");
        launches.failed("b");
        assert!(!launches.blame_one(now + TIME_TO_SHOW));
    }

    #[test]
    fn a_row_blamed_already_may_be_given_a_link_again() {
        let (launches, zero) = (Launches::default(), Instant::now());
        for start in [0, 1000].map(|ms| zero + Duration::from_millis(ms)) {
            launches.add("a", start);
            assert!(launches.blame_one(start));
        }
    }
}
