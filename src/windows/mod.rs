//! The Windows front end: a window that pops up for each link, drawn with
//! what Windows brings.

mod app;
mod arrival;
mod at_once;
mod browser_icon;
mod circle;
mod colors;
mod default_browser;
mod errand;
mod file_link;
mod first;
mod fonts;
mod frame;
mod front;
mod hand_over;
mod hint;
mod hold;
mod keys;
mod layout;
mod mailbox;
mod message;
mod paint;
mod picker;
mod pictures;
mod pointer;
mod registration;
mod registry;
mod rows;
mod screen;
mod search;
mod shell;
#[cfg(test)]
mod testing;
mod user;
mod view;
mod window;

use errand::Errand;
use registry::Registry;
use std::process::ExitCode;

/// Do what Doorman was started for.
pub fn run() -> ExitCode {
    // What is no Unicode is nothing it takes, but not nothing either.
    let args = std::env::args_os().skip(1);
    let args: Vec<_> = args
        .map(|arg| arg.into_string().unwrap_or_default())
        .collect();
    screen::draw_at_its_own_scale();
    Errand::of(&args).run(&Registry::of_this_user(), shell::open)
}

/// `text` as Windows takes it: UTF-16, ended by a zero.
fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn ends_a_text_with_a_zero() {
        assert_eq!(super::wide("aé𝄞"), [0x61, 0xE9, 0xD834, 0xDD1E, 0]);
    }
}
