//! Handing links to the Doorman started first, or becoming that one.

use super::{
    first::Turn,
    mailbox::{A_LINK, CLASS},
    wide,
};
use std::{
    collections::VecDeque,
    ptr::null_mut,
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Foundation::{HWND, LPARAM},
    System::DataExchange::COPYDATASTRUCT,
    UI::WindowsAndMessaging::{
        AllowSetForegroundWindow, FindWindowExW, GetWindowThreadProcessId, HWND_MESSAGE,
        SMTO_NORMAL, SendMessageTimeoutW, WM_COPYDATA,
    },
};

/// Between two tries to reach a first Doorman that is starting or ending.
const PAUSE: Duration = Duration::from_millis(10);

/// Hand `urls` to the first Doorman of `name`, and give nothing. Gives the
/// turn when this is the first, or the first cannot be reached within
/// `patience`: rather two Doormans than a link lost. `urls` are then those
/// left to open.
pub fn unless_first(name: &str, urls: &mut VecDeque<String>, patience: Duration) -> Option<Turn> {
    let (turn, start) = (Turn::at(name), Instant::now());
    let mut pause = Duration::ZERO;
    let is_up = || patience.saturating_sub(start.elapsed()).is_zero();
    while !turn.is_mine(pause) && !is_up() {
        while urls.front().is_some_and(|url| hand_over(name, url)) {
            urls.pop_front();
        }
        if urls.is_empty() {
            return None;
        }
        pause = PAUSE;
    }
    Some(turn)
}

/// Send `url` to the mailbox of `name`; whether it was taken.
fn hand_over(name: &str, url: &str) -> bool {
    let (class, name) = (wide(CLASS), wide(name));
    // SAFETY: both texts end in a zero and outlive the call.
    let mailbox = unsafe { FindWindowExW(HWND_MESSAGE, null_mut(), class.as_ptr(), name.as_ptr()) };
    !mailbox.is_null() && {
        let_come_forward(mailbox);
        send(mailbox, url)
    }
}

/// Pass on the right to take the keyboard, which the program the link was
/// clicked in gave this one by starting it.
fn let_come_forward(mailbox: HWND) {
    let mut program = 0;
    // SAFETY: a number to write to.
    unsafe {
        GetWindowThreadProcessId(mailbox, &mut program);
        AllowSetForegroundWindow(program);
    }
}

fn send(mailbox: HWND, url: &str) -> bool {
    /// Longer than the first Doorman is ever busy, in milliseconds. It could
    /// still open a link given up on, which would then open twice.
    const TIME_TO_TAKE: u32 = 5000;
    let sent = COPYDATASTRUCT {
        dwData: A_LINK,
        cbData: url.len() as u32,
        lpData: url.as_ptr().cast_mut().cast(),
    };
    let (sent, mut taken) = (&raw const sent as LPARAM, 0);
    // SAFETY: `sent` and what it points to outlive the call, and are only
    // read.
    unsafe {
        SendMessageTimeoutW(
            mailbox,
            WM_COPYDATA,
            0,
            sent,
            SMTO_NORMAL,
            TIME_TO_TAKE,
            &mut taken,
        )
    };
    // Still 0 when there was no answer.
    taken != 0
}

#[cfg(test)]
mod tests;
