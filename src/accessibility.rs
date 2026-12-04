//! The few calls of the Accessibility API that Doorman makes.

use objc2_application_services::{AXError, AXIsProcessTrusted, AXUIElement};
use objc2_core_foundation::{CFArray, CFNumber, CFRetained, CFString, CFType};
use std::ptr::{self, NonNull};

/// Whether Doorman has the Accessibility permission. Never prompts for it.
pub fn is_trusted() -> bool {
    unsafe { AXIsProcessTrusted() }
}

pub fn children(element: &AXUIElement) -> Vec<CFRetained<AXUIElement>> {
    elements(element, "AXChildren")
}

pub fn first_child(element: &AXUIElement) -> Option<CFRetained<AXUIElement>> {
    children(element).into_iter().next()
}

/// The elements in the list attribute `name`, such as AXChildren.
pub fn elements(element: &AXUIElement, name: &str) -> Vec<CFRetained<AXUIElement>> {
    let Some(array) = attribute(element, name).and_then(|v| v.downcast::<CFArray>().ok()) else {
        return vec![];
    };
    // The lists asked for here always hold accessibility elements.
    let array = unsafe { CFRetained::cast_unchecked::<CFArray<AXUIElement>>(array) };
    array.to_vec()
}

pub fn element(element: &AXUIElement, name: &str) -> Option<CFRetained<AXUIElement>> {
    attribute(element, name)?.downcast::<AXUIElement>().ok()
}

pub fn text(element: &AXUIElement, name: &str) -> Option<String> {
    let text = attribute(element, name)?.downcast::<CFString>().ok()?;
    Some(text.to_string())
}

pub fn number(element: &AXUIElement, name: &str) -> Option<i64> {
    let number = attribute(element, name)?.downcast::<CFNumber>().ok()?;
    number.as_i64()
}

/// Click `element`, waiting up to `timeout_seconds` for its app to answer.
pub fn press(element: &AXUIElement, timeout_seconds: f32) -> bool {
    // A timeout only counts for the element it is set on.
    unsafe { element.set_messaging_timeout(timeout_seconds) };
    let press = CFString::from_str("AXPress");
    unsafe { element.perform_action(&press) == AXError::Success }
}

fn attribute(element: &AXUIElement, name: &str) -> Option<CFRetained<CFType>> {
    let mut value: *const CFType = ptr::null();
    let name = CFString::from_str(name);
    let error = unsafe { element.copy_attribute_value(&name, NonNull::from(&mut value)) };
    let value = NonNull::new(value.cast_mut()).filter(|_| error == AXError::Success)?;
    // The Copy rule: the value comes retained and is ours to release.
    Some(unsafe { CFRetained::from_raw(value) })
}
