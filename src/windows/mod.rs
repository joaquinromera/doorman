//! The Windows front end: a window that pops up for each link, drawn with
//! what Windows brings.

mod app;
mod arrival;
mod first;
mod fonts;
mod front;
mod hand_over;
mod layout;
mod mailbox;
mod message;
mod paint;
mod picker;
mod screen;
#[cfg(test)]
mod testing;
mod user;
mod view;
mod window;

pub use app::run;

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
