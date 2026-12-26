use super::*;
use crate::windows::testing::in_time;
use std::{mem::size_of_val, thread, time::Duration};
use windows_sys::Win32::UI::WindowsAndMessaging::{IsWindow, PostQuitMessage, SendMessageW};

/// Send `bytes`, marked `kind`, to `mailbox`; whether they were taken.
fn send(mailbox: &Mailbox, kind: usize, bytes: &[u8]) -> bool {
    let sent = COPYDATASTRUCT {
        dwData: kind,
        cbData: size_of_val(bytes) as u32,
        lpData: bytes.as_ptr().cast_mut().cast(),
    };
    // SAFETY: what is sent outlives the call.
    unsafe { SendMessageW(mailbox.window(), WM_COPYDATA, 0, &raw const sent as LPARAM) != 0 }
}

fn urls(links: Vec<Link>) -> Vec<String> {
    links.into_iter().map(|link| link.url).collect()
}

#[test]
fn keeps_the_links_sent_until_they_are_taken() {
    let mailbox = Mailbox::open("DoormanTestKeeps");
    assert!(send(&mailbox, A_LINK, b"https://a.x"));
    assert!(send(&mailbox, A_LINK, b"https://b.x"));
    assert!(in_time(|| mailbox.wait()), "a link ends the wait");
    assert_eq!(urls(mailbox.take()), ["https://a.x", "https://b.x"]);
    assert!(mailbox.take().is_empty());
    assert!(send(&mailbox, A_LINK, b"https://c.x"));
    let window = mailbox.window();
    assert_eq!(urls(mailbox.close()), ["https://c.x"]);
    // SAFETY: takes any window, also one that is gone.
    assert_eq!(unsafe { IsWindow(window) }, 0, "links still go there");
}

#[test]
fn takes_nothing_but_links() {
    let mailbox = Mailbox::open("DoormanTestNothingElse");
    assert!(!send(&mailbox, A_LINK + 1, b"https://a.x"));
    assert!(!send(&mailbox, A_LINK, b"https://\xFF"));
    assert!(!send(&mailbox, A_LINK, b"") || mailbox.take().is_empty());
    // SAFETY: takes any window. This one stands up to nothing being sent.
    let taken = unsafe { SendMessageW(mailbox.window(), WM_COPYDATA, 0, 0) };
    assert_eq!(taken, 0);
    assert!(send(&mailbox, A_LINK, b"javascript://alert(1)"));
    assert!(mailbox.close().is_empty());
}

#[test]
fn a_waker_ends_the_wait_from_another_thread() {
    let mailbox = Mailbox::open("DoormanTestWaker");
    let waker = mailbox.waker();
    let other = thread::spawn(move || {
        thread::sleep(Duration::from_millis(20));
        waker.wake();
    });
    assert!(in_time(|| mailbox.wait()));
    other.join().unwrap();
    // SAFETY: takes a number.
    unsafe { PostQuitMessage(0) };
    assert!(!in_time(|| mailbox.wait()), "Windows ends the program");
}
