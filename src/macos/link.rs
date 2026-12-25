//! A link waiting to be opened, with what was only knowable as it arrived.

use doorman::{
    choice::Choice,
    launch::NotOpened,
    rules::{self, Sender},
};
use objc2_app_kit::{NSEvent, NSEventModifierFlags};

/// A link, who sent it and whether the picker was asked for, noted when it
/// arrived.
#[derive(Clone)]
pub struct Link {
    pub url: String,
    sender: Option<Sender>,
    /// Option was held, which asks for the picker whatever the rules say.
    asks_for_picker: bool,
}

impl Link {
    /// `url` arriving now from `sender`.
    pub fn arriving(url: String, sender: Option<Sender>) -> Self {
        let held = NSEvent::modifierFlags_class();
        let asks_for_picker = held.contains(NSEventModifierFlags::Option);
        Self {
            url,
            sender,
            asks_for_picker,
        }
    }

    /// Have the picker ask from now on: the browser it was given to failed.
    pub fn ask_for_picker(&mut self) {
        self.asks_for_picker = true;
    }

    /// Open it as the rules say; `on_exit` then hears, from another thread,
    /// how the program that hands it to the browser ended. The row it opens
    /// with, or none when the picker has to ask.
    pub fn open_by_rule<'a>(
        &self,
        choices: &'a [Choice],
        on_exit: impl FnOnce(Result<(), NotOpened>) + Send + 'static,
    ) -> Option<&'a Choice> {
        let (file, sender) = (doorman::rules_file(), self.sender.as_ref());
        let by_rule = || rules::open_by_rule_then(&file, &self.url, sender, choices, on_exit);
        (!self.asks_for_picker).then(by_rule).flatten()
    }
}
