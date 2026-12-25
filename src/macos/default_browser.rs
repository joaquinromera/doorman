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
/// is. `on_settled` is called on the main thread once that is settled.
pub fn offer(on_settled: impl FnOnce(()) + 'static, mtm: MainThreadMarker) {
    let app = NSBundle::mainBundle();
    // Without an id it is the bare program, which macOS cannot give links to.
    if app.bundleIdentifier().is_none() || is_default(&app) {
        return on_settled(());
    }
    let url = app.bundleURL();
    // One after the other, as Chromium does: asked for https as well after a
    // refusal, macOS would put the question again.
    let then_https = move |set| match set {
        Ok(()) => set_for_scheme(&url, ns_string!("https"), reporting(on_settled), mtm),
        Err(_) => reporting(on_settled)(set),
    };
    set_for_scheme(&app.bundleURL(), ns_string!("http"), then_https, mtm);
}

/// `then`, after printing why Doorman was not made the default browser, if
/// it was not.
fn reporting(then: impl FnOnce(())) -> impl FnOnce(Result<(), String>) {
    move |set| {
        if let Err(why) = set {
            eprintln!("doorman: not made the default browser: {why}");
        }
        then(());
    }
}

/// Have macOS open the links of `scheme` with the app at `app`. It may ask
/// the user first; `on_end` is called on the main thread after that.
fn set_for_scheme(
    app: &NSURL,
    scheme: &NSString,
    on_end: impl FnOnce(Result<(), String>) + 'static,
    mtm: MainThreadMarker,
) {
    // macOS may answer on any thread: only the relay and the text of the
    // error, both fine to send, go from there to the main one.
    let on_end = Cell::new(Some(main_thread::relay(on_end, mtm)));
    let answered = RcBlock::new(move |error: *mut NSError| {
        // SAFETY: null, or an error that lives as long as this call.
        let error = unsafe { error.as_ref() };
        if let Some(on_end) = on_end.take() {
            on_end(error.map_or(Ok(()), |why| Err(why.to_string())));
        }
    });
    NSWorkspace::sharedWorkspace()
        .setDefaultApplicationAtURL_toOpenURLsWithScheme_completionHandler(
            app,
            scheme,
            Some(&answered),
        );
}

/// Whether web links, http and https alike, go to `app` or to another copy
/// of it.
fn is_default(app: &NSBundle) -> bool {
    let id = app.bundleIdentifier();
    let links = [
        ns_string!("http://example.com"),
        ns_string!("https://example.com"),
    ];
    id.is_some() && links.into_iter().all(|link| browser_id(link) == id)
}

/// The bundle id of the browser that `link` goes to.
fn browser_id(link: &NSString) -> Option<Retained<NSString>> {
    let link = NSURL::URLWithString(link)?;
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

    #[test]
    fn goes_on_after_reporting_whether_it_was_set_or_not() {
        for set in [Ok(()), Err("refused".to_string())] {
            let went_on = Cell::new(false);
            reporting(|()| went_on.set(true))(set);
            assert!(went_on.get());
        }
    }
}
