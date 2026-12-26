//! What is noted of a link as it arrives.

use doorman::{launch, link::Link};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_MENU};

/// The link `url` arriving now, unless it is none that can be browsed.
pub fn of(url: String) -> Option<Link> {
    launch::is_browsable(&url).then(|| Link::arriving(url, alt_is_held()))
}

/// Whether Alt is down right now, in whichever program.
fn alt_is_held() -> bool {
    // SAFETY: takes a constant. Negative stands for down.
    unsafe { GetAsyncKeyState(VK_MENU.into()) < 0 }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::windows::testing::one_at_a_time;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{KEYEVENTF_KEYUP, keybd_event};

    #[test]
    fn lets_only_links_in() {
        assert_eq!(of("https://x.y".into()).unwrap().url, "https://x.y");
        assert!(of("--profile-directory=x".into()).is_none());
    }

    #[test]
    fn knows_whether_alt_is_held() {
        // Keys go to whichever window has the keyboard.
        let _alone = one_at_a_time();
        let alt_goes = |how| {
            // SAFETY: takes numbers.
            unsafe { keybd_event(VK_MENU as u8, 0, how, 0) };
        };
        assert!(!alt_is_held());
        alt_goes(0);
        let held = alt_is_held();
        alt_goes(KEYEVENTF_KEYUP);
        assert!(held);
    }
}
