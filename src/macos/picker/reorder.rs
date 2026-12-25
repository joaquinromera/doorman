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
        // Only the choices between the two have moved. With many rows, making
        // all of them again at each step of a drag is slow enough to feel.
        let (rows, choices) = (&self.ivars().rows, self.ivars().choices.borrow());
        for position in rows.positions_of(from.min(to), from.max(to)) {
            let choice = rows.choice_at(position).expect("a row there");
            rows.replace_at(position, self.clickable_row(&choices[choice], position));
        }
        // The next step of the drag needs to know where the rows are now.
        self.ivars().views.rows.layoutSubtreeIfNeeded();
    }

    fn keep_order(&self) {
        doorman::save_order(&self.ivars().choices.borrow());
    }
}
