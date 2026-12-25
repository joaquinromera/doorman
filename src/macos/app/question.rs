//! macOS's question whether Doorman should be the default browser. Doorman
//! stays open for its answer, as it does for the links.

use super::{
    super::{default_browser, quit},
    Delegate,
};
use doorman::link_queue::LinkQueue;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, Message};
use std::cell::Cell;

#[derive(Default)]
pub(super) struct Question {
    pending: Cell<bool>,
}

impl Question {
    fn asked(&self) {
        self.pending.set(true);
    }

    fn settled(&self) {
        self.pending.set(false);
    }

    /// Whether neither the question nor any of `links` needs Doorman open.
    fn lets_go_with<L>(&self, links: &LinkQueue<L>) -> bool {
        !self.pending.get() && links.is_done()
    }
}

impl Delegate {
    /// Have macOS ask, and quit once that is settled and no link is left.
    pub(super) fn offer_to_be_default_browser(&self) {
        // A quit already waiting would not know of the question.
        quit::cancel(self.mtm());
        self.ivars().question.asked();
        let delegate = self.retain();
        let on_settled = move |()| {
            delegate.ivars().question.settled();
            delegate.quit_if_done(quit::when_idle);
        };
        default_browser::offer(on_settled, self.mtm());
    }

    /// `quit`, unless a link or the question still needs Doorman. The end of
    /// whichever comes last asks again.
    pub(super) fn quit_if_done(&self, quit: fn(MainThreadMarker)) {
        let links = self.ivars();
        if links.question.lets_go_with(&links.queue.borrow()) {
            quit(self.mtm());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Links of which one has arrived and is with a program.
    fn one_opening() -> LinkQueue<&'static str> {
        let mut links = LinkQueue::default();
        links.arrive("a");
        links.take_next();
        links.started();
        links
    }

    #[test]
    fn lets_go_when_nothing_was_asked_and_no_link_is_left() {
        let mut links = one_opening();
        assert!(!Question::default().lets_go_with(&links));
        links.opened();
        assert!(Question::default().lets_go_with(&links));
    }

    #[test]
    fn a_link_done_while_the_question_is_pending_does_not_let_go() {
        let (question, mut links) = (Question::default(), one_opening());
        question.asked();
        links.opened();
        assert!(!question.lets_go_with(&links));
        question.settled();
        assert!(question.lets_go_with(&links));
    }

    #[test]
    fn an_answer_while_a_link_is_opening_does_not_let_go() {
        let (question, mut links) = (Question::default(), one_opening());
        question.asked();
        question.settled();
        assert!(!question.lets_go_with(&links));
        links.opened();
        assert!(question.lets_go_with(&links));
    }
}
