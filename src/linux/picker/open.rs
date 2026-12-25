//! Opening a picked row, and saying on a row that it failed.

use super::Picker;
use gtk::prelude::*;

impl Picker {
    /// Open the choice at `index`, if there is one, and go away, or stay to
    /// pick another if its program cannot be started.
    pub(super) fn open(&self, index: Option<usize>) {
        let Some(index) = index else {
            return;
        };
        let row = &self.choices.borrow()[index];
        match (self.on_pick)(row) {
            Ok(()) => self.window.close(),
            Err(why) => {
                eprintln!("doorman: {why}");
                self.show_failure(&row.id, &why.reason);
            }
        }
    }

    /// Say on the row of the choice with the id `row` why it could not be
    /// opened, and highlight it.
    pub fn show_failure(&self, row: &str, reason: &str) {
        self.rows.mark_failed(row, reason);
        self.show_matching_rows();
        let failed = self.choices.borrow().iter().position(|c| c.id == row);
        failed.inspect(|&index| self.rows.highlight_choice(index));
        // A click had moved the focus to a row that is now gone.
        self.search.grab_focus_without_selecting();
    }
}
