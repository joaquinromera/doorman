//! Opening a link with a row of the picker, and saying which one failed.

use crate::{choice::Choice, launch::open_then};
use std::{fmt, io};

/// Start the program that opens `url` with `choice`; `on_exit` then hears,
/// from another thread, how it ended: well, or why the link went nowhere.
/// Why, when it cannot be started; `on_exit` hears nothing then.
pub fn open_row_then(
    choice: &Choice,
    url: &str,
    on_exit: impl FnOnce(Result<(), NotOpened>) + Send + 'static,
) -> Result<(), NotOpened> {
    let name = choice.name();
    let say_which = |name| move |error: io::Error| NotOpened::new(name, &error);
    let because = say_which(name.clone());
    let on_exit = move |ended: io::Result<()>| on_exit(ended.map_err(because));
    open_then(&choice.target, url, on_exit).map_err(say_which(name))
}

/// A link that went nowhere with a row.
#[derive(Debug, Clone, PartialEq)]
pub struct NotOpened {
    /// Which row, by all of its names.
    row: String,
    pub reason: String,
}

impl NotOpened {
    pub(crate) fn new(row: String, error: &io::Error) -> Self {
        let reason = error.to_string();
        Self { row, reason }
    }
}

impl fmt::Display for NotOpened {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "could not open {}: {}", self.row, self.reason)
    }
}
