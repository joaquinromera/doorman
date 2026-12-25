//! Making Doorman the default browser. System Settings may leave it out of
//! its list, as it is not signed by a registered developer.

use super::main_thread;
use block2::RcBlock;
use objc2::{MainThreadMarker, rc::Retained, runtime::AnyObject};
use objc2_app_kit::{NSApplicationLaunchIsDefaultLaunchKey, NSWorkspace};
use objc2_foundation::{NSBundle, NSError, NSNotification, NSNumber, NSString, NSURL, ns_string};
use std::cell::Cell;

/// Whether the app was opened by itself, not to open a link, as the
/// notification that it finished launching says.
pub fn opened_by_itself(launched: &NSNotification) -> bool {
    // SAFETY: a constant of AppKit's.
    let key: &AnyObject = unsafe { NSApplicationLaunchIsDefaultLaunchKey };
    let value = launched.userInfo().and_then(|info| info.objectForKey(key));
    let by_itself = value.and_then(|value| value.downcast::<NSNumber>().ok());
    by_itself.is_some_and(|by_itself| by_itself.boolValue())
}

/// Have macOS ask whether Doorman should be the default browser, unless it
/// is. `on_answer` is called on the main thread once that is settled.
pub fn offer(on_answer: impl FnOnce(()) + 'static, mtm: MainThreadMarker) {
    let app = NSBundle::mainBundle();
    // Without an id it is the bare program, which macOS cannot give links to.
    if app.bundleIdentifier().is_none() || is_default(&app) {
        return on_answer(());
    }
    let on_answer = Cell::new(Some(main_thread::relay(on_answer, mtm)));
    // A refusal comes as an error, and needs nothing done.
    let answered = RcBlock::new(move |_error: *mut NSError| {
        if let Some(on_answer) = on_answer.take() {
            on_answer(());
        }
    });
    // macOS asks once for the browser, and gives it https along with http.
    NSWorkspace::sharedWorkspace()
        .setDefaultApplicationAtURL_toOpenURLsWithScheme_completionHandler(
            &app.bundleURL(),
            ns_string!("http"),
            Some(&answered),
        );
}

/// Whether web links go to `app`, or to another copy of it.
fn is_default(app: &NSBundle) -> bool {
    let id = browser_id();
    id.is_some() && id == app.bundleIdentifier()
}

/// The bundle id of the browser web links go to.
fn browser_id() -> Option<Retained<NSString>> {
    let link = NSURL::URLWithString(ns_string!("http://example.com"))?;
    let browser = NSWorkspace::sharedWorkspace().URLForApplicationToOpenURL(&link)?;
    NSBundle::bundleWithURL(&browser)?.bundleIdentifier()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_not_opened_by_itself_unless_the_notification_says_so() {
        // SAFETY: no object goes with it.
        let silent =
            unsafe { NSNotification::notificationWithName_object(ns_string!("launched"), None) };
        assert!(!opened_by_itself(&silent));
    }

    #[test]
    fn a_program_without_a_bundle_id_is_not_the_default_browser() {
        assert!(!is_default(&NSBundle::mainBundle()));
    }
}
