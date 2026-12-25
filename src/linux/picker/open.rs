//! Opening a picked row and reporting when its program cannot be started.

use super::Picker;
use doorman::launch;
use gtk::prelude::*;
use std::{io, time::Instant};

impl Picker {
    /// Open the choice at `index`, if there is one, and go away, or stay to
    /// pick another if its program cannot be started.
    pub(super) fn open(&self, index: Option<usize>) {
        let Some(index) = index else {
            return;
        };
        match self.launch(index) {
            Ok(()) => self.window.close(),
            Err(error) => self.show_failure(index, &error),
        }
    }

    /// Hand the link to the choice at `index`, and remember that its browser
    /// may take the keyboard.
    fn launch(&self, index: usize) -> io::Result<()> {
        let choice = &self.choices.borrow()[index];
        launch::open(&choice.target, &self.url)?;
        self.launches.add(&choice.id, Instant::now());
        Ok(())
    }

    /// Say on the row of the choice at `index`, and on stderr, why it could
    /// not be opened.
    pub(super) fn show_failure(&self, index: usize, error: &io::Error) {
        let choice = &self.choices.borrow()[index];
        eprintln!("doorman: could not open {}: {error}", choice.title());
        self.rows.mark_failed(choice, error.to_string());
        self.show_matching_rows();
        self.rows.highlight_choice(index);
        // A click had moved the focus to a row that is now gone.
        self.search.grab_focus_without_selecting();
    }
}
