//! Giving links to browsers, and hearing whether they got them.

use super::{
    super::{link::Link, main_thread, quit},
    Delegate, Links,
};
use doorman::{
    choice::Choice,
    launch::{self, NotOpened},
    link_queue::Queued,
};
use objc2::{DefinedClass, MainThreadOnly, Message};
use objc2_app_kit::NSWorkspace;
use std::time::Instant;

impl Delegate {
    /// Open the link of `queued` as the rules say, and stay to hear whether
    /// its browser got it. False when the picker has to ask.
    pub(super) fn opened_by_rule(&self, queued: &Queued<Link>, choices: &[Choice]) -> bool {
        let on_end = self.hear_the_end(queued);
        let row = queued.link.open_by_rule(choices, on_end);
        row.inspect(|row| self.started(queued, row)).is_some()
    }

    /// Open the link of `queued` with the row picked for it, and stay to hear
    /// whether its browser got it.
    pub(super) fn open_picked(&self, queued: &Queued<Link>, choice: &Choice) {
        let on_end = self.hear_the_end(queued);
        self.started(queued, choice);
        if let Err(why) = launch::open_row_then(choice, &queued.link.url, on_end) {
            self.opening_ended(queued.clone(), Err(why));
        }
    }

    /// A program was started to open `queued`, the link taken last, with `row`.
    fn started(&self, queued: &Queued<Link>, row: &Choice) {
        let links = self.ivars();
        links.queue.borrow_mut().started();
        let mut launched = links.launched.borrow_mut();
        launched.add(queued.place(), &row.app, Instant::now());
    }

    /// What to tell how the program started for the link of `queued` ended.
    fn hear_the_end(
        &self,
        queued: &Queued<Link>,
    ) -> impl FnOnce(Result<(), NotOpened>) + Send + 'static {
        let (delegate, sent) = (self.retain(), queued.clone());
        let on_end = move |ended| delegate.opening_ended(sent, ended);
        main_thread::relay(on_end, self.mtm())
    }

    /// The program started for `sent` has ended. A link it failed to hand
    /// over gets the picker, before those that came later.
    fn opening_ended(&self, mut sent: Queued<Link>, ended: Result<(), NotOpened>) {
        let Links {
            queue, launched, ..
        } = self.ivars();
        launched.borrow_mut().ended(sent.place(), Instant::now());
        match ended {
            Ok(()) => queue.borrow_mut().opened(),
            Err(why) => {
                eprintln!("doorman: {why}");
                sent.link.ask_for_picker();
                queue.borrow_mut().failed(sent);
            }
        }
        // Nothing while a picker is up: it works through them when it is done.
        self.work_through_waiting_links(quit::when_idle);
    }

    /// Whether the app in front is a browser that came there for a link it was
    /// given, and not one the user went to.
    pub(super) fn browser_came(&self) -> bool {
        let mut launched = self.ivars().launched.borrow_mut();
        let front = NSWorkspace::sharedWorkspace().frontmostApplication();
        let bundle = front.and_then(|app| app.bundleURL()?.path());
        bundle.is_some_and(|app| launched.explains(&app.to_string(), Instant::now()))
    }
}
