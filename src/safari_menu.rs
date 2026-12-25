//! Safari's File > New Window submenu, read in-process through the
//! Accessibility API: some 50 ms the first time a process asks and a few
//! after that, where asking System Events through osascript took about 200.

use objc2_app_kit::NSRunningApplication;
use objc2_application_services::{AXError, AXUIElement};
use objc2_core_foundation::{CFArray, CFRetained, CFString, CFType};
use objc2_foundation::NSString;
use std::ptr::{self, NonNull};

/// A busy Safari must not hold up the picker.
const MESSAGING_TIMEOUT_SECONDS: f32 = 0.3;
/// Menus by position, not title, so other languages work: 2 is File.
const FILE_MENU_POSITION: usize = 2;

/// The submenu's item titles, such as "New Work Window", none without
/// profiles. None when the menu cannot be read: Safari is not running or
/// too busy to answer, or Doorman lacks Accessibility.
pub fn profile_items() -> Option<Vec<String>> {
    let new_window = new_window_item()?;
    // Without profiles the item reads as having no children; a failed read
    // must not pass for that, or it would wipe the remembered profiles.
    let items = match children(&new_window)?.into_iter().next() {
        Some(submenu) => children(&submenu)?,
        None => vec![],
    };
    // Nor may a failed title read drop a profile.
    items.iter().map(|item| title(item)).collect()
}

fn new_window_item() -> Option<CFRetained<AXUIElement>> {
    let safari = safari()?;
    let menu_bar = element_attribute(&safari, "AXMenuBar")?;
    let file = children(&menu_bar)?.into_iter().nth(FILE_MENU_POSITION)?;
    let file_menu = first_child(&file)?;
    first_child(&file_menu)
}

fn safari() -> Option<CFRetained<AXUIElement>> {
    let bundle_id = NSString::from_str("com.apple.Safari");
    let running = NSRunningApplication::runningApplicationsWithBundleIdentifier(&bundle_id);
    // On the system-wide element it covers every element read, not just this.
    unsafe { AXUIElement::new_system_wide().set_messaging_timeout(MESSAGING_TIMEOUT_SECONDS) };
    let pid = running.firstObject()?.processIdentifier();
    Some(unsafe { AXUIElement::new_application(pid) })
}

fn first_child(element: &AXUIElement) -> Option<CFRetained<AXUIElement>> {
    children(element)?.into_iter().next()
}

/// None when the read fails; an element without children reads as empty.
fn children(element: &AXUIElement) -> Option<Vec<CFRetained<AXUIElement>>> {
    let array = attribute(element, "AXChildren")?
        .downcast::<CFArray>()
        .ok()?;
    // AXChildren always holds accessibility elements.
    let array = unsafe { CFRetained::cast_unchecked::<CFArray<AXUIElement>>(array) };
    Some(array.to_vec())
}

fn title(element: &AXUIElement) -> Option<String> {
    let title = attribute(element, "AXTitle")?.downcast::<CFString>().ok()?;
    Some(title.to_string())
}

fn element_attribute(element: &AXUIElement, name: &str) -> Option<CFRetained<AXUIElement>> {
    attribute(element, name)?.downcast::<AXUIElement>().ok()
}

fn attribute(element: &AXUIElement, name: &str) -> Option<CFRetained<CFType>> {
    let mut value: *const CFType = ptr::null();
    let name = CFString::from_str(name);
    let error = unsafe { element.copy_attribute_value(&name, NonNull::from(&mut value)) };
    let value = NonNull::new(value.cast_mut()).filter(|_| error == AXError::Success)?;
    // The Copy rule: the value comes retained and is ours to release.
    Some(unsafe { CFRetained::from_raw(value) })
}
