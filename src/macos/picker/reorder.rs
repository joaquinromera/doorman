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
        self.show_matching_rows();
        // The next step of the drag needs to know where the rows are now.
        self.ivars().views.rows.layoutSubtreeIfNeeded();
    }

    fn keep_order(&self) {
        doorman::save_order(&self.ivars().choices.borrow());
    }
}
