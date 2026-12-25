//! The macOS app: takes the links Launch Services hands to the default
//! browser, opens each by rule or shows a picker for it, in turn, and quits
//! when none are left. It stays until each browser has its link: one that a
//! browser fails to open gets the picker, again if it was picked there.

use super::{
    default_browser,
    early_choices::EarlyChoices,
    link::Link,
    main_thread,
    picker::{Answers, Picker},
    quit, sender,
};
use doorman::{
    choice::Choice,
    launch,
    launched::Launched,
    link_queue::{LinkQueue, Queued},
    rules::Sender,
    timing,
};
use objc2::{
    DefinedClass, MainThreadMarker, MainThreadOnly, Message, define_class, msg_send, rc::Retained,
    runtime::ProtocolObject,
};
use objc2_app_kit::{NSApplication, NSApplicationActivationPolicy, NSApplicationDelegate};
use objc2_foundation::{NSArray, NSNotification, NSObject, NSObjectProtocol, NSURL};
use std::{cell::RefCell, thread::JoinHandle};

mod opening;

#[derive(Default)]
pub struct Links {
    choices: EarlyChoices,
    queue: RefCell<LinkQueue<Link>>,
    launched: RefCell<Launched>,
    /// Kept until the app quits, so none is freed while its panel calls it.
    pickers: RefCell<Vec<Retained<Picker>>>,
}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "DoormanDelegate"]
    #[ivars = Links]
    struct Delegate;

    unsafe impl NSObjectProtocol for Delegate {}

    unsafe impl NSApplicationDelegate for Delegate {
        #[unsafe(method(applicationWillFinishLaunching:))]
        fn will_finish_launching(&self, _notification: &NSNotification) {
            timing::mark("will finish launching");
        }

        // Lets `doorman <url>` try the picker from a terminal.
        #[unsafe(method(applicationDidFinishLaunching:))]
        fn did_finish_launching(&self, notification: &NSNotification) {
            self.take_links(std::env::args().skip(1), None);
            let no_links = self.ivars().queue.borrow().is_done();
            if no_links && default_browser::opened_by_itself(notification) {
                self.offer_to_be_default_browser();
            }
        }

        #[unsafe(method(application:openURLs:))]
        fn open_urls(&self, _app: &NSApplication, urls: &NSArray<NSURL>) {
            timing::mark("link received");
            // Only readable now, while the event that brought the links is current.
            let sender = sender::current();
            let urls = urls.iter().filter_map(|url| url.absoluteString());
            self.take_links(urls.map(|url| url.to_string()), sender);
        }
    }
);

impl Delegate {
    fn new(early_choices: JoinHandle<Vec<Choice>>, mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(Links {
            choices: EarlyChoices::from_search(early_choices),
            ..Links::default()
        });
        unsafe { msg_send![super(this), init] }
    }

    /// Quits once answered, unless links came meanwhile: their end quits.
    fn offer_to_be_default_browser(&self) {
        let delegate = self.retain();
        let quit_if_done = move |()| {
            if delegate.ivars().queue.borrow().is_done() {
                quit::when_idle(delegate.mtm());
            }
        };
        default_browser::offer(quit_if_done, self.mtm());
    }

    /// Queue the links that can be browsed and, unless a picker is up, work
    /// through them.
    fn take_links(&self, urls: impl Iterator<Item = String>, sender: Option<Sender>) {
        let queue = &self.ivars().queue;
        for url in urls.filter(|url| launch::is_browsable(url)) {
            let link = Link::arriving(url, sender.clone());
            queue.borrow_mut().arrive(link);
        }
        if queue.borrow().has_next() {
            // They end the wait an earlier link left, and leave one of their
            // own: more may be queued behind, and quitting while one is
            // handled would drop them.
            quit::cancel(self.mtm());
            self.work_through_waiting_links(quit::when_idle);
        }
    }

    /// Open the waiting links as the rules say, up to one that needs the
    /// picker, and show it; `quit` when none is left.
    fn work_through_waiting_links(&self, quit: fn(MainThreadMarker)) {
        // Found once: nothing changes between links opened back to back.
        let mut found = None;
        while let Some(queued) = self.next_link() {
            let choices = found
                .take()
                .unwrap_or_else(|| self.ivars().choices.or_newer());
            timing::mark("choices found");
            if !self.opened_by_rule(&queued, &choices) {
                return self.show_picker(queued, choices);
            }
            found = Some(choices);
        }
        // One still on its way may need the picker yet: its end quits.
        if self.ivars().queue.borrow().is_done() {
            quit(self.mtm());
        }
    }

    fn next_link(&self) -> Option<Queued<Link>> {
        self.ivars().queue.borrow_mut().take_next()
    }

    fn show_picker(&self, queued: Queued<Link>, choices: Vec<Choice>) {
        self.ivars().queue.borrow_mut().picker_shown();
        let url = queued.link.url.clone();
        let picker = Picker::show(&url, choices, self.answers(queued), self.mtm());
        timing::mark("panel shown");
        self.ivars().pickers.borrow_mut().push(picker);
    }

    /// What the picker for `queued` asks and tells.
    fn answers(&self, queued: Queued<Link>) -> Answers {
        let [picked, gone, asked] = [(); 3].map(|()| self.retain());
        // At the next turn: a picker also ends as Doorman loses the keyboard
        // to another app, and one shown in that same moment never gets it.
        let finish_later = move || {
            let delegate = gone.retain();
            let finish = move |()| delegate.picker_finished();
            main_thread::relay(finish, gone.mtm())(());
        };
        Answers {
            on_pick: Box::new(move |choice| picked.open_picked(&queued, choice)),
            on_finish: Box::new(finish_later),
            browser_came: Box::new(move || asked.browser_came()),
        }
    }

    fn picker_finished(&self) {
        self.ivars().queue.borrow_mut().picker_gone();
        // Links that came while the picker was up are in the queue by now.
        self.work_through_waiting_links(quit::now);
        if !self.ivars().queue.borrow().is_picking() {
            // Doorman stays to hear how a browser started, and until it goes
            // or hides, the app in use before does not get the keyboard back.
            NSApplication::sharedApplication(self.mtm()).hide(None);
        }
    }
}

/// Run the app; Launch Services starts it for each link and it quits after.
/// `early_choices` is the browser search already under way.
pub fn run(early_choices: JoinHandle<Vec<Choice>>) {
    let mtm = MainThreadMarker::new().expect("Doorman must start on the main thread");
    let app = NSApplication::sharedApplication(mtm);
    app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
    let delegate = Delegate::new(early_choices, mtm);
    app.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
    app.run();
}
