//! Finds things in Safari through the Accessibility API, in-process: a few
//! milliseconds, where asking System Events through osascript took about 200.

use crate::accessibility::{children, element, elements, first_child, is_trusted, number, text};
use objc2_app_kit::NSRunningApplication;
use objc2_application_services::AXUIElement;
use objc2_core_foundation::CFRetained;
use objc2_foundation::NSString;

/// A busy Safari must not hold up the picker.
const MESSAGING_TIMEOUT_SECONDS: f32 = 0.3;
/// Menus by position, not title, so other languages work: 2 is File.
const FILE_MENU_POSITION: usize = 2;

/// The profile submenu's item titles, such as "New Work Window", none without
/// profiles. None when the menu cannot be read: Safari is not running, or
/// Doorman lacks Accessibility.
pub fn profile_items() -> Option<Vec<String>> {
    if !is_trusted() {
        return None;
    }
    let items = new_window_entries()?.into_iter();
    Some(items.filter_map(|item| text(&item, "AXTitle")).collect())
}

/// The entry of File > New Window's submenu titled `title`.
pub fn profile_item(title: &str) -> Option<CFRetained<AXUIElement>> {
    let mut items = new_window_entries()?.into_iter();
    items.find(|item| text(item, "AXTitle").as_deref() == Some(title))
}

/// The File menu entry for a private window, found by its shortcut,
/// Shift-Command-N, so other languages work.
pub fn private_window_item() -> Option<CFRetained<AXUIElement>> {
    let mut items = children(&*file_menu()?).into_iter();
    items.find(|item| {
        let key = text(item, "AXMenuItemCmdChar");
        is_private_shortcut(key.as_deref(), number(item, "AXMenuItemCmdModifiers"))
    })
}

/// Safari lists its windows front to back.
pub fn front_window_title() -> Option<String> {
    let front = elements(&*safari()?, "AXWindows").into_iter().next()?;
    text(&front, "AXTitle")
}

/// Modifiers 1 is Shift, with Command implied.
fn is_private_shortcut(key: Option<&str>, modifiers: Option<i64>) -> bool {
    key == Some("N") && modifiers == Some(1)
}

fn new_window_entries() -> Option<Vec<CFRetained<AXUIElement>>> {
    let new_window = first_child(&*file_menu()?)?;
    Some(first_child(&new_window).map_or(vec![], |submenu| children(&submenu)))
}

fn file_menu() -> Option<CFRetained<AXUIElement>> {
    let menu_bar = element(&*safari()?, "AXMenuBar")?;
    let file = children(&menu_bar).into_iter().nth(FILE_MENU_POSITION)?;
    first_child(&file)
}

fn safari() -> Option<CFRetained<AXUIElement>> {
    let bundle_id = NSString::from_str("com.apple.Safari");
    let running = NSRunningApplication::runningApplicationsWithBundleIdentifier(&bundle_id);
    let safari =
        unsafe { AXUIElement::new_application(running.firstObject()?.processIdentifier()) };
    unsafe { safari.set_messaging_timeout(MESSAGING_TIMEOUT_SECONDS) };
    Some(safari)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_the_private_window_item_by_shift_command_n() {
        assert!(is_private_shortcut(Some("N"), Some(1)));
        assert!(!is_private_shortcut(Some("N"), Some(0)));
        assert!(!is_private_shortcut(Some("T"), Some(1)));
        assert!(!is_private_shortcut(None, None));
    }
}
