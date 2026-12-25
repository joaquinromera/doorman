//! Reordering the picker's rows as one of them is dragged.

use super::{
    super::{drag::Reorder, row},
    Picker,
};
use doorman::order;
use objc2::{DefinedClass, MainThreadOnly, rc::Retained};
use objc2_app_kit::NSBox;

impl Reorder for Picker {
    fn copy_row(&self, choice: usize) -> Retained<NSBox> {
        row::choice_row(&self.ivars().choices.borrow()[choice], None, self.mtm())
    }

    fn move_row(&self, from: usize, to: usize) {
        order::move_choice(&mut self.ivars().choices.borrow_mut(), from, to);
        self.show_moved_rows(from.min(to), from.max(to));
        // The next step of the drag needs to know where the rows are now.
        self.ivars().views.rows.layoutSubtreeIfNeeded();
    }

    fn keep_order(&self) {
        doorman::save_order(&self.ivars().choices.borrow());
    }
}

impl Picker {
    /// Make the rows of the choices from `first` to `last` again, those that
    /// match the search, after they changed places among themselves. With many
    /// rows, making all of them at each step of a drag is slow enough to feel.
    fn show_moved_rows(&self, first: usize, last: usize) {
        let state = self.ivars();
        let query = state.views.search.stringValue().to_string();
        let choices = state.choices.borrow();
        let matching = (first..=last).filter(|&i| choices[i].matches(&query));
        // As many match as before, so they take up the same positions.
        for (position, i) in state.rows.positions_of(first, last).zip(matching) {
            let row = self.clickable_row(&choices[i], position);
            state.rows.replace_at(position, row, i);
        }
    }
}
