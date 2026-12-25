//! The picker for one link: type to filter, arrows to move, Return or a
//! click to open, Escape to cancel. Losing focus does not cancel: window
//! managers where focus follows the mouse would drop the link. Only just
//! after a browser was given a link does the picker take the keyboard back.

mod events;
mod open;

use super::{
    height_limit::HeightLimit,
    input_method,
    keys::{self, Command},
    launches::Launches,
    rows::Rows,
    scrolled_rows, views,
};
use doorman::{choice::Choice, launch::NotOpened, order};
use gtk::{gdk, glib, prelude::*};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

pub struct Picker {
    choices: RefCell<Vec<Choice>>,
    window: gtk::ApplicationWindow,
    search: gtk::Entry,
    rows: Rows,
    height_limit: HeightLimit,
    launches: Rc<Launches>,
    on_pick: Box<OnPick>,
    on_finish: Box<dyn Fn()>,
    /// Where a new order of the rows goes; tests keep it off the disk.
    keep_order: Cell<fn(&[Choice])>,
}

/// Opens the link with the row picked, or says why its program cannot start.
type OnPick = dyn Fn(&Choice) -> Result<(), NotOpened>;

/// Show the picker for `url`; `on_pick` opens it with the row picked, and
/// `on_finish` runs once that is done or the picker is dismissed. The picker
/// takes the keyboard back when one of `launches`, the rows just given a
/// link, may be why it lost it.
pub fn show(
    app: &gtk::Application,
    url: &str,
    choices: Vec<Choice>,
    launches: Rc<Launches>,
    on_pick: impl Fn(&Choice) -> Result<(), NotOpened> + 'static,
    on_finish: impl Fn() + 'static,
) -> Rc<Picker> {
    // Before a row looks for its icon.
    input_method::start();
    let (on_pick, on_finish) = (Box::new(on_pick), Box::new(on_finish));
    let picker = Picker::new(app, url, choices, launches, on_pick, on_finish);
    let picker = Rc::new(picker);
    events::listen(&picker);
    picker.show_matching_rows();
    picker.window.present();
    picker.search.grab_focus();
    picker
}

impl Picker {
    fn new(
        app: &gtk::Application,
        url: &str,
        choices: Vec<Choice>,
        launches: Rc<Launches>,
        on_pick: Box<OnPick>,
        on_finish: Box<dyn Fn()>,
    ) -> Self {
        let (search, rows) = (views::search_entry(), Rows::new());
        let scrolled = scrolled_rows::scrolled(rows.widget());
        let content = views::content(&search, url, &scrolled);
        let height_limit = HeightLimit::within_screen(&content, &scrolled);
        let window = views::window(app, &content);
        let choices = RefCell::new(choices);
        Self {
            choices,
            window,
            search,
            rows,
            height_limit,
            launches,
            on_pick,
            on_finish,
            keep_order: Cell::new(doorman::save_order),
        }
    }

    /// Act on a key the picker knows, and let the search field have the rest.
    fn press(&self, key: gdk::Key, code: u32, modifiers: gdk::ModifierType) -> glib::Propagation {
        let Some(command) = keys::command(key, code, modifiers) else {
            return glib::Propagation::Proceed;
        };
        self.run(command);
        glib::Propagation::Stop
    }

    fn run(&self, command: Command) {
        match command {
            Command::Up => self.rows.move_highlight(false),
            Command::Down => self.rows.move_highlight(true),
            Command::Cancel => self.window.close(),
            Command::Open(position) => self.open(self.rows.choice_at(position)),
        }
    }

    /// Put `choice` where the row at position `onto` is, still highlighted;
    /// whether it moved.
    fn move_row(&self, choice: usize, onto: usize) -> bool {
        let Some(to) = self.rows.choice_at(onto).filter(|&to| to != choice) else {
            return false;
        };
        order::move_choice(&mut self.choices.borrow_mut(), choice, to);
        self.show_matching_rows();
        self.rows.highlight_choice(to);
        true
    }

    fn show_matching_rows(&self) {
        self.rows
            .show_matching(&self.choices.borrow(), &self.search.text());
        self.height_limit.fit(self.rows.widget());
    }
}

#[cfg(test)]
mod tests;
