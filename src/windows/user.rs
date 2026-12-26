//! The one at the screen, asked with a picker and told with a box.

use super::{front, message, picker, window::Window};
use doorman::{choice::Choice, launch::NotOpened, launched::Launched};
use std::{
    cell::{Cell, RefCell},
    time::Instant,
};
use windows_sys::Win32::Foundation::HWND;

/// Who says what opens a link; tests answer themselves.
pub trait User {
    /// Which of `choices` opens `url`, if any, in the order they are left in,
    /// which the user can change. The browsers of `launched`
    /// may come up meanwhile, which is no answer.
    fn ask(&self, url: &str, choices: &mut [Choice], launched: &RefCell<Launched>)
    -> Option<usize>;

    /// Say why a link was not opened.
    fn tell(&self, failure: &NotOpened);

    /// There is nothing to ask for now.
    fn leave_alone(&self);
}

/// The last picker stays up until the next one is, or none is needed: with
/// no window in between, the keyboard would go to another program.
#[derive(Default)]
pub struct AtTheScreen {
    last: Cell<Option<Window>>,
}

impl User for AtTheScreen {
    fn ask(
        &self,
        url: &str,
        choices: &mut [Choice],
        launched: &RefCell<Launched>,
    ) -> Option<usize> {
        // Windows does not tell the picker who takes its keyboard, but has
        // them in front by then.
        let came = || came_for_a_link(front::window(), launched);
        let (row, window) = picker::ask(url, choices, self.last.take(), &came)?;
        self.last.set(Some(window));
        Some(row)
    }

    fn tell(&self, failure: &NotOpened) {
        self.last.take();
        message::show_failure(failure);
    }

    fn leave_alone(&self) {
        front::give();
        self.last.take();
    }
}

/// Whether `window` belongs to a browser of `launched` that may come up now.
fn came_for_a_link(window: HWND, launched: &RefCell<Launched>) -> bool {
    let explains = |app: String| launched.borrow_mut().explains(&app, Instant::now());
    front::program_of(window).is_some_and(explains)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::windows::{
        mailbox::Mailbox,
        testing::{
            choice, in_time,
            on_screen::{dismiss_box, painted_picker, picker_on_screen, post},
            one_at_a_time, wait_for,
        },
    };
    use doorman::launch;
    use std::{ptr::null_mut, thread};
    use windows_sys::Win32::UI::{
        Input::KeyboardAndMouse::VK_RETURN,
        WindowsAndMessaging::{WA_INACTIVE, WM_ACTIVATE, WM_KEYDOWN},
    };

    /// What `user` answers when `message` comes to the picker, with `detail`.
    fn answer_to(user: &AtTheScreen, message: u32, detail: u32) -> Option<usize> {
        let keys = thread::spawn(move || post(painted_picker(), message, detail));
        let mut rows = [choice("One", "one.exe")];
        let picked = in_time(|| user.ask("https://x.y", &mut rows, &RefCell::default()));
        keys.join().unwrap();
        picked
    }

    #[test]
    fn the_picker_stays_until_the_next_one_or_none_is_needed() {
        let (_alone, user) = (one_at_a_time(), AtTheScreen::default());
        assert_eq!(answer_to(&user, WM_KEYDOWN, VK_RETURN.into()), Some(0));
        assert!(picker_on_screen().is_some(), "the keyboard went elsewhere");
        user.leave_alone();
        assert!(picker_on_screen().is_none());
        assert_eq!(answer_to(&user, WM_KEYDOWN, VK_RETURN.into()), Some(0));
        // The next picker takes its place, and leaves none when closed.
        // Another program's window that came for no link closes it.
        assert_eq!(answer_to(&user, WM_ACTIVATE, WA_INACTIVE), None);
        assert!(picker_on_screen().is_none());
    }

    #[test]
    fn a_message_takes_the_place_of_the_picker() {
        let (_alone, user) = (one_at_a_time(), AtTheScreen::default());
        answer_to(&user, WM_KEYDOWN, VK_RETURN.into());
        let gone = choice("Gone", "/nonexistent");
        let failure = launch::open_row_then(&gone, "https://x.y", |_| ()).unwrap_err();
        let text = format!("Doorman {failure}");
        let other = thread::spawn(move || (picker_is_gone(), dismiss_box(&text)));
        in_time(|| user.tell(&failure));
        assert_eq!(other.join().unwrap(), (true, true));
    }

    fn picker_is_gone() -> bool {
        wait_for(|| picker_on_screen().is_none().then_some(())).is_some()
    }

    #[test]
    fn only_a_browser_given_a_link_comes_for_one() {
        // A window of this program, which stands for the browser.
        let mailbox = Mailbox::open("DoormanTestCame");
        let this = std::env::current_exe().unwrap();
        let launched = RefCell::<Launched>::default();
        assert!(!came_for_a_link(mailbox.window(), &launched));
        let app = this.to_str().unwrap();
        launched.borrow_mut().add(0, app, Instant::now());
        assert!(came_for_a_link(mailbox.window(), &launched));
        assert!(!came_for_a_link(null_mut(), &launched));
    }
}
