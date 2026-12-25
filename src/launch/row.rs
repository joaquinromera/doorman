//! Opening a link with a row of the picker, and saying which one failed.

use crate::{choice::Choice, launch::open_then};
use std::io;

/// Start the program that opens `url` with `choice`; `on_exit` then hears,
/// from another thread, how it ended: well, or why the link went nowhere.
/// Why, when it cannot be started; `on_exit` hears nothing then.
pub fn open_row_then(
    choice: &Choice,
    url: &str,
    on_exit: impl FnOnce(Result<(), String>) + Send + 'static,
) -> Result<(), String> {
    let title = choice.title().to_owned();
    let say_which = move |error| could_not_open(&title, &error);
    let on_exit = move |ended: io::Result<()>| on_exit(ended.map_err(say_which));
    open_then(&choice.target, url, on_exit).map_err(|error| could_not_open(choice.title(), &error))
}

fn could_not_open(title: &str, error: &io::Error) -> String {
    format!("could not open {title}: {error}")
}
