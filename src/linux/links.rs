//! The links waiting to be opened, those a picker or a browser has, and what
//! it takes to open them.

use super::{launches::Launches, link::Link};
use doorman::{choice::Choice, launch, link_queue::LinkQueue};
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
        browsable.for_each(|url| queue.arrive(Link::arriving(url)));
    }
}
