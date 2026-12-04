//! What the Safari script asks Doorman to do in Safari with its
//! Accessibility permission.

use crate::{accessibility, safari_menu};

/// Safari answers a click only once the window is on its way.
const CLICK_TIMEOUT_SECONDS: f32 = 6.0;
// shortcut: a private window is recognised by its English title only, so in
// other languages it opens empty; add titles as people ask.
const PRIVATE_TITLE_END: &str = ", Private Browsing";

pub fn click_profile(item: &str) -> bool {
    let found = safari_menu::profile_item(item);
    found.is_some_and(|item| accessibility::press(&item, CLICK_TIMEOUT_SECONDS))
}

pub fn click_private(_: &str) -> bool {
    let found = safari_menu::private_window_item();
    found.is_some_and(|item| accessibility::press(&item, CLICK_TIMEOUT_SECONDS))
}

/// Prints yes or no; a window that cannot be read counts as not private.
pub fn print_whether_front_is_private(_: &str) -> bool {
    let title = safari_menu::front_window_title();
    let private = title.as_deref().is_some_and(is_private_title);
    println!("{}", if private { "yes" } else { "no" });
    true
}

fn is_private_title(title: &str) -> bool {
    title.ends_with(PRIVATE_TITLE_END)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_a_private_window_by_its_title() {
        assert!(is_private_title("Start Page, Private Browsing"));
        assert!(!is_private_title("Private Browsing"));
        assert!(!is_private_title("Start Page"));
    }
}
