//! A link waiting to be opened, with what was only knowable as it arrived.

use doorman::{choice::Choice, launch::NotOpened, rules};
use gtk::{gdk, prelude::*};
use std::path::Path;

/// A link and whether the picker was asked for, noted when it arrived.
#[derive(Clone)]
pub struct Link {
    pub url: String,
    /// Alt was held, which asks for the picker whatever the rules say.
    asks_for_picker: bool,
    /// The last row that failed to open it, by the id of its choice, and why.
    pub failure: Option<(String, String)>,
}

impl Link {
    /// `url` arriving now.
    pub fn arriving(url: String) -> Self {
        let asks_for_picker = alt_is_held();
        Self {
            url,
            asks_for_picker,
            failure: None,
        }
    }

    /// Have the picker ask from now on, and say that `row` failed and why.
    pub fn failed_with(&mut self, row: String, reason: String) {
        self.asks_for_picker = true;
        self.failure = Some((row, reason));
    }

    /// Open it as the rules in `file` say, with the row returned; `on_exit`
    /// then hears, from another thread, how the program started for it ended.
    /// None when the picker has to ask.
    pub fn open_by_rule<'a>(
        &self,
        file: &Path,
        choices: &'a [Choice],
        on_exit: impl FnOnce(Result<(), NotOpened>) + Send + 'static,
    ) -> Option<&'a Choice> {
        // No sender: nothing on Linux says which app a link came from.
        let by_rule = || rules::open_by_rule_then(file, &self.url, None, choices, on_exit);
        (!self.asks_for_picker).then(by_rule).flatten()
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
