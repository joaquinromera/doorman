//! The browsers and profiles found while the app was still starting, for the
//! first link.

use doorman::choice::Choice;
use std::{cell::RefCell, thread::JoinHandle};

/// The search started at launch, until its rows are asked for.
#[derive(Default)]
pub struct EarlyChoices(RefCell<Option<JoinHandle<Vec<Choice>>>>);

impl EarlyChoices {
    pub fn from_search(search: JoinHandle<Vec<Choice>>) -> Self {
        Self(RefCell::new(Some(search)))
    }

    /// The rows found at launch the first time, and found again later, so
    /// they have the profiles added since.
    pub fn or_newer(&self) -> Vec<Choice> {
        let early = self.0.take().and_then(|search| search.join().ok());
        early.unwrap_or_else(doorman::all_choices)
    }
}
