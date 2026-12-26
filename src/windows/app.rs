//! The Windows app: shows a picker for the link it was started with, opens
//! the link with the row picked, and ends.

use super::{message, picker, screen};
use doorman::{
    all_choices,
    choice::Choice,
    launch::{self, NotOpened},
};

/// Run the app, which Windows starts once for each link.
// shortcut: rules are not looked at, and of links clicked together all but
// the last can be lost, as each picker closes the one before it. Both until
// one Doorman takes all links.
pub fn run() {
    screen::draw_at_its_own_scale();
    // One that is no Unicode is no link either.
    let args = std::env::args_os().skip(1);
    let urls = args.filter_map(|arg| arg.into_string().ok());
    for url in urls.filter(|url| launch::is_browsable(url)) {
        open(&url, &all_choices(), picker::ask, message::show_failure);
    }
}

/// `ask` which of `choices` opens `url`, and open it. When that cannot be
/// started, `tell` why and ask again, so the link is not lost.
///
/// What `ask` gives along with the row, the picker's window, is kept until
/// the browser is started: only what the program in front starts may come to
/// the front in turn.
fn open<Window>(
    url: &str,
    choices: &[Choice],
    ask: impl Fn(&str, &[Choice]) -> Option<(usize, Window)>,
    tell: impl Fn(&NotOpened),
) {
    while let Some((picked, window)) = ask(url, choices) {
        let opened = launch::open_row_then(&choices[picked], url, |_| ());
        drop(window);
        match opened {
            Ok(()) => return,
            Err(failure) => tell(&failure),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{super::testing::choice, *};
    use std::cell::RefCell;

    /// What `open` tells when the rows of `answers` are picked in turn, and
    /// then none. The first row cannot be started; the second can.
    fn told(answers: &[usize]) -> (Vec<String>, usize) {
        let choices = [
            choice("Gone", "/nonexistent"),
            // Without a window: a console would take the keyboard from the
            // picker of another test.
            choice("Works", "dllhost.exe"),
        ];
        let (told, left) = (RefCell::new(vec![]), RefCell::new(answers.iter()));
        let ask = |url: &str, _: &[Choice]| {
            assert_eq!(url, "https://x.y");
            left.borrow_mut().next().map(|&row| (row, ()))
        };
        let tell = |why: &NotOpened| told.borrow_mut().push(why.to_string());
        open("https://x.y", &choices, ask, tell);
        (told.into_inner(), left.into_inner().count())
    }

    #[test]
    fn asks_until_a_row_can_be_started() {
        let (told, unasked) = told(&[0, 0, 1, 1]);
        assert_eq!(told.len(), 2);
        assert!(
            told[0].starts_with("could not open Browser Gone: "),
            "{told:?}"
        );
        assert_eq!(unasked, 1, "asked again after the link was opened");
    }

    #[test]
    fn opens_nothing_when_none_is_picked() {
        assert_eq!(told(&[]), (vec![], 0));
    }
}
