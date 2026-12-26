//! The links waiting to be opened, those a picker or a browser has, and what
//! it takes to open them.

use super::launches::Launches;
use doorman::{choice::Choice, launch, link::Link, link_queue::LinkQueue};
use gtk::{gdk, prelude::*};
use std::{cell::RefCell, path::PathBuf, rc::Rc};

pub struct Links {
    pub queue: RefCell<LinkQueue<Link>>,
    /// The rows just given a link, by a rule or by a picker.
    pub launches: Rc<Launches>,
    /// The rules that open a link without a picker; tests give their own.
    pub rules: PathBuf,
    /// Finds the rows there are to open a link with; tests give their own.
    pub find_choices: fn() -> Vec<Choice>,
}

impl Links {
    pub fn new(rules: PathBuf, find_choices: fn() -> Vec<Choice>) -> Rc<Self> {
        let (queue, launches) = Default::default();
        Rc::new(Self {
            queue,
            launches,
            rules,
            find_choices,
        })
    }

    /// Queue the links that can be browsed.
    pub fn add(&self, urls: impl Iterator<Item = String>) {
        let browsable = urls.filter(|url| launch::is_browsable(url));
        let mut queue = self.queue.borrow_mut();
        browsable.for_each(|url| queue.arrive(Link::arriving(url, alt_is_held())));
    }
}

/// Whether Alt is down right now. Only X11 says so before a window of ours
/// has the keyboard; on Wayland this is false, and the rules apply.
fn alt_is_held() -> bool {
    let seat = gdk::Display::default().and_then(|display| display.default_seat());
    let keyboard = seat.and_then(|seat| seat.keyboard());
    let alt = gdk::ModifierType::ALT_MASK;
    keyboard.is_some_and(|keys| keys.modifier_state().contains(alt))
}
