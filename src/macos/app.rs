//! The macOS app: takes the links Launch Services hands to the default
//! browser, shows a picker for each in turn, and quits when none are left,
//! unless DOORMAN_RESIDENT is set, to measure staying running.

use super::picker::Picker;
use doorman::{choice::Choice, launch, timing};
use objc2::{
    DefinedClass, MainThreadMarker, MainThreadOnly, Message, define_class, msg_send, rc::Retained,
    runtime::ProtocolObject,
};
use objc2_app_kit::{NSApplication, NSApplicationActivationPolicy, NSApplicationDelegate};
use objc2_foundation::{NSArray, NSNotification, NSObject, NSObjectProtocol, NSURL};
use std::{
    cell::{Cell, RefCell},
    collections::VecDeque,
    thread::JoinHandle,
};

#[derive(Default)]
pub struct Links {
    /// The search started at launch, for the first link.
    early_choices: RefCell<Option<JoinHandle<Vec<Choice>>>>,
    waiting: RefCell<VecDeque<String>>,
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
            self.pick_for(std::env::args().skip(1));
        }

        #[unsafe(method(application:openURLs:))]
        fn open_urls(&self, _app: &NSApplication, urls: &NSArray<NSURL>) {
            timing::mark("link received");
            let urls = urls.iter().filter_map(|url| url.absoluteString());
            self.pick_for(urls.map(|url| url.to_string()));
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

    fn pick_for(&self, urls: impl Iterator<Item = String>) {
        let mut waiting = self.ivars().waiting.borrow_mut();
        waiting.extend(urls.filter(|url| launch::is_browsable(url)));
        let has_links = !waiting.is_empty();
        drop(waiting);
        if has_links && !self.ivars().picking.get() {
            self.show_next_picker();
        }
    }

    fn show_next_picker(&self) {
        let Some(url) = self.ivars().waiting.borrow_mut().pop_front() else {
            return self.go_idle();
        };
        self.ivars().picking.set(true);
        let delegate = self.retain();
        let on_finish = Box::new(move || delegate.picker_finished());
        let choices = self.choices();
        timing::mark("choices found");
        let picker = Picker::show(&url, choices, on_finish, self.mtm());
        timing::mark("panel shown");
        self.ivars().pickers.borrow_mut().push(picker);
    }

    /// No links left: quit, or when resident hide, which hands focus back
    /// to the previous app.
    fn go_idle(&self) {
        let app = NSApplication::sharedApplication(self.mtm());
        // shortcut: a prototype for measuring, with no way to quit but killing
        // it; see Speed in ROADMAP.md before offering it to users.
        if std::env::var_os("DOORMAN_RESIDENT").is_some() {
            app.hide(None);
        } else {
            app.terminate(None);
        }
    }

    fn picker_finished(&self) {
        self.ivars().picking.set(false);
        self.show_next_picker();
    }
}

/// Run the app; Launch Services starts it for each link and it quits after,
/// since it never sets DOORMAN_RESIDENT.
/// `early_choices` is the browser search already under way.
pub fn run(early_choices: JoinHandle<Vec<Choice>>) {
    let mtm = MainThreadMarker::new().expect("Doorman must start on the main thread");
    let app = NSApplication::sharedApplication(mtm);
    app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
    let delegate = Delegate::new(early_choices, mtm);
    app.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
    app.run();
}
