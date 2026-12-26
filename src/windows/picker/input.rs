//! What typing, keys and the mouse do in a picker.

use super::Picker;
use crate::windows::{
    keys::{self, Command, Held},
    view::View,
};
use windows_sys::Win32::{Foundation::POINT, UI::Input::KeyboardAndMouse::VIRTUAL_KEY};

impl Picker<'_> {
    /// Act on a key the picker knows, and let the search field have the rest.
    pub(super) fn press(&self, key: VIRTUAL_KEY, held_on: bool) -> bool {
        let Some(command) = keys::command(key, Held::now()) else {
            return false;
        };
        let moves = matches!(command, Command::Up | Command::Down);
        // Still down from what opened the link, or closed a message.
        if moves || !held_on {
            self.run(command);
        }
        true
    }

    fn run(&self, command: Command) {
        let view = self.rows.borrow().view;
        match command {
            Command::Up => self.show(view.up()),
            Command::Down => self.show(view.down()),
            Command::Open => self.open_at(view.highlighted()),
            Command::OpenAt(position) => self.open_at(Some(position)),
            Command::Cancel => self.finish(None),
        }
    }

    pub(super) fn scroll(&self, rows: i32) {
        let view = self.rows.borrow().view;
        self.show(view.scrolled(rows));
    }

    pub(super) fn show(&self, view: View) {
        self.rows.borrow_mut().view = view;
        self.window.redraw();
    }

    pub(super) fn show_matching_rows(&self) {
        // The rows it was among may be gone.
        self.put_down();
        let query = self.window.search.text();
        self.rows.borrow_mut().show_matching(&query);
        let shown = self.rows.borrow().view.shown();
        self.layout.set(self.layout.get().with_rows(shown));
        self.window.fit(&self.layout.get());
        self.window.redraw();
        // Windows draws what is typed over the hint, and its own hint once
        // all is erased.
        self.window.search.redraw();
    }

    /// Take the row at `point` by its handle, or start a click on it.
    pub(super) fn press_button(&self, point: POINT) {
        let clicked = (!self.take_up(point)).then(|| self.choice_under(point));
        self.pointer.press(clicked.flatten());
    }

    /// Put down the row that is dragged, or open the one clicked: a click has
    /// to both start and end on it.
    pub(super) fn release_button(&self, point: POINT) {
        if !self.put_down() {
            self.pick(self.pointer.release(self.choice_under(point)));
        }
    }

    /// The choice of the row under the pointer, at `point`.
    fn choice_under(&self, point: POINT) -> Option<usize> {
        let place = self.layout.get().row_at(point)?;
        let rows = self.rows.borrow();
        rows.choice_at(rows.view.row_at(place)?)
    }

    /// Open the row at `position`, if the search left that many.
    fn open_at(&self, position: Option<usize>) {
        let choice = position.and_then(|position| self.rows.borrow().choice_at(position));
        self.pick(choice);
    }

    fn pick(&self, choice: Option<usize>) {
        if choice.is_some() {
            self.finish(choice);
        }
    }
}
