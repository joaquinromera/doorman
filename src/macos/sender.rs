//! Which app sent the link being opened, as the Apple event carrying it says.

use doorman::rules::Sender;
use objc2::{msg_send, rc::Retained};
use objc2_app_kit::NSRunningApplication;
use objc2_foundation::{NSAppleEventDescriptor, NSAppleEventManager};

/// keySenderPIDAttr.
const SENDER_PID: u32 = u32::from_be_bytes(*b"spid");

/// The sender of the Apple event being handled, so only right while handling
/// one. None outside of that, or when the process is not an app.
pub fn current() -> Option<Sender> {
    let event = NSAppleEventManager::sharedAppleEventManager().currentAppleEvent()?;
    app_with_pid(pid_in(&event)?)
}

fn pid_in(event: &NSAppleEventDescriptor) -> Option<i32> {
    // The typed method needs another crate for the keyword's type.
    let pid: Option<Retained<NSAppleEventDescriptor>> =
        unsafe { msg_send![event, attributeDescriptorForKeyword: SENDER_PID] };
    Some(pid?.int32Value())
}

fn app_with_pid(pid: i32) -> Option<Sender> {
    let app = NSRunningApplication::runningApplicationWithProcessIdentifier(pid)?;
    Some(Sender {
        bundle_id: app.bundleIdentifier().map(|id| id.to_string()),
        name: app.localizedName().map(|name| name.to_string()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    // Also checks that the message sent by hand has the types the system
    // expects, which debug builds verify.
    #[test]
    fn finds_no_sender_without_an_event_carrying_one() {
        assert_eq!(pid_in(&NSAppleEventDescriptor::nullDescriptor()), None);
        assert!(current().is_none());
    }

    #[test]
    fn finds_no_app_for_a_process_that_is_not_one() {
        assert!(app_with_pid(-1).is_none());
    }
}
