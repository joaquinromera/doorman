//! The macOS app: takes the links Launch Services hands to the default
//! browser, opens each by rule or shows a picker for it, in turn, and quits
//! when none are left. It stays until each browser has its link: one that a
//! browser fails to open gets the picker, again if it was picked there.

use super::{link::Link, main_thread, picker::Picker, quit, sender};
use doorman::{
    choice::Choice,
    launch,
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

#[derive(Default)]
pub struct Links {
    /// The search started at launch, for the first link.
    early_choices: RefCell<Option<JoinHandle<Vec<Choice>>>>,
    queue: RefCell<LinkQueue<Link>>,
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
        fn did_finish_launching(&self, _notification: &NSNotification) {
            self.take_links(std::env::args().skip(1), None);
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
        let early_choices = RefCell::new(Some(early_choices));
        let this = Self::alloc(mtm).set_ivars(Links {
            early_choices,
            ..Links::default()
        });
        unsafe { msg_send![super(this), init] }
    }

    /// The browsers and profiles found at launch for the first link, found
    /// again for later ones so they see profiles added since.
    fn choices(&self) -> Vec<Choice> {
        let early = self
            .ivars()
            .early_choices
            .take()
            .and_then(|search| search.join().ok());
        early.unwrap_or_else(doorman::all_choices)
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
            let choices = found.take().unwrap_or_else(|| self.choices());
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

    /// Open the link of `queued` as the rules say, and stay to hear whether
    /// its browser got it. False when the picker has to ask.
    fn opened_by_rule(&self, queued: &Queued<Link>, choices: &[Choice]) -> bool {
        let on_end = self.hear_the_end(queued);
        let opened = queued.link.opened_by_rule(choices, on_end);
        if opened {
            self.ivars().queue.borrow_mut().started();
        }
        opened
    }

    /// Open the link of `queued` with the row picked for it, and stay to hear
    /// whether its browser got it.
    fn open_picked(&self, queued: &Queued<Link>, choice: &Choice) {
        let on_end = self.hear_the_end(queued);
        self.ivars().queue.borrow_mut().started();
        if let Err(why) = launch::open_row_then(choice, &queued.link.url, on_end) {
            self.opening_ended(queued.clone(), Err(why));
        }
    }

    /// What to tell how the program started for the link of `queued` ended.
    fn hear_the_end(
        &self,
        queued: &Queued<Link>,
    ) -> impl FnOnce(Result<(), String>) + Send + 'static {
        let (delegate, sent) = (self.retain(), queued.clone());
        let on_end = move |ended| delegate.opening_ended(sent, ended);
        main_thread::relay(on_end, self.mtm())
    }

    /// The program started for `sent` has ended. A link it failed to hand
    /// over gets the picker, before those that came later.
    fn opening_ended(&self, mut sent: Queued<Link>, ended: Result<(), String>) {
        let queue = &self.ivars().queue;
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

    fn next_link(&self) -> Option<Queued<Link>> {
        self.ivars().queue.borrow_mut().take_next()
    }

    fn show_picker(&self, queued: Queued<Link>, choices: Vec<Choice>) {
        self.ivars().queue.borrow_mut().picker_shown();
        let delegate = self.retain();
        // At the next turn: a picker also ends as Doorman loses the keyboard
        // to another app, and one shown in that same moment never gets it.
        let on_finish = move || {
            let next = delegate.retain();
            let finished = move |()| next.picker_finished();
            main_thread::relay(finished, delegate.mtm())(());
        };
        let on_finish = Box::new(on_finish);
        let (delegate, url) = (self.retain(), queued.link.url.clone());
        let on_pick = Box::new(move |choice: &Choice| delegate.open_picked(&queued, choice));
        let picker = Picker::show(&url, choices, on_pick, on_finish, self.mtm());
        timing::mark("panel shown");
        self.ivars().pickers.borrow_mut().push(picker);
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
