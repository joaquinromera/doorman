//! The macOS app: takes the links Launch Services hands to the default
//! browser, opens each by rule or shows a picker for it, in turn, and quits
//! when none are left.

use super::{picker::Picker, sender};
use doorman::{
    choice::Choice,
    launch,
    rules::{self, Sender},
    timing,
};
use objc2::{
    DefinedClass, MainThreadMarker, MainThreadOnly, Message, define_class, msg_send, rc::Retained,
    runtime::ProtocolObject,
};
use objc2_app_kit::{
    NSApplication, NSApplicationActivationPolicy, NSApplicationDelegate, NSEvent,
    NSEventModifierFlags,
};
use objc2_foundation::{NSArray, NSNotification, NSObject, NSObjectProtocol, NSURL};
use std::{
    cell::{Cell, RefCell},
    collections::VecDeque,
    thread::JoinHandle,
};

/// A link and who sent it, noted when it arrived.
struct Link {
    url: String,
    sender: Option<Sender>,
}

#[derive(Default)]
pub struct Links {
    /// The search started at launch, for the first link.
    early_choices: RefCell<Option<JoinHandle<Vec<Choice>>>>,
    waiting: RefCell<VecDeque<Link>>,
    picking: Cell<bool>,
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
            self.pick_for(std::env::args().skip(1), None);
        }

        #[unsafe(method(application:openURLs:))]
        fn open_urls(&self, _app: &NSApplication, urls: &NSArray<NSURL>) {
            timing::mark("link received");
            // Only readable now, while the event that brought the links is current.
            let sender = sender::current();
            let urls = urls.iter().filter_map(|url| url.absoluteString());
            self.pick_for(urls.map(|url| url.to_string()), sender);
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

    fn pick_for(&self, urls: impl Iterator<Item = String>, sender: Option<Sender>) {
        let mut waiting = self.ivars().waiting.borrow_mut();
        let browsable = urls.filter(|url| launch::is_browsable(url));
        waiting.extend(browsable.map(|url| Link {
            url,
            sender: sender.clone(),
        }));
        let has_links = !waiting.is_empty();
        drop(waiting);
        if has_links && !self.ivars().picking.get() {
            self.show_next_picker();
        }
    }

    /// Show the picker for the next link no rule opens, or quit when none is
    /// left.
    // shortcut: links a rule opens go out back to back, so two for Safari
    // profiles run their scripts at once; wait for each if they collide.
    fn show_next_picker(&self) {
        while let Some(link) = self.next_link() {
            let choices = self.choices();
            timing::mark("choices found");
            if !opened_by_rule(&link, &choices) {
                return self.show_picker(&link.url, choices);
            }
        }
        NSApplication::sharedApplication(self.mtm()).terminate(None);
    }

    fn next_link(&self) -> Option<Link> {
        self.ivars().waiting.borrow_mut().pop_front()
    }

    fn show_picker(&self, url: &str, choices: Vec<Choice>) {
        self.ivars().picking.set(true);
        let delegate = self.retain();
        let on_finish = Box::new(move || delegate.picker_finished());
        let picker = Picker::show(url, choices, on_finish, self.mtm());
        timing::mark("panel shown");
        self.ivars().pickers.borrow_mut().push(picker);
    }

    fn picker_finished(&self) {
        self.ivars().picking.set(false);
        self.show_next_picker();
    }
}

/// Holding Option asks for the panel, whatever the rules say.
fn opened_by_rule(link: &Link, choices: &[Choice]) -> bool {
    let option_held = NSEvent::modifierFlags_class().contains(NSEventModifierFlags::Option);
    let (file, sender) = (doorman::rules_file(), link.sender.as_ref());
    !option_held && rules::open_by_rule(&file, &link.url, sender, choices)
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
