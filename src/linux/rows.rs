//! The rows on screen: which choice each one opens, and which one is
//! highlighted for Return.

use super::row;
use doorman::choice::Choice;
use gtk::prelude::*;
use std::cell::RefCell;

pub struct Rows {
    list: gtk::ListBox,
    /// The index of the choice each row opens, top to bottom.
    shown: RefCell<Vec<usize>>,
}

impl Rows {
    pub fn new() -> Self {
        let list = gtk::ListBox::new();
        list.set_selection_mode(gtk::SelectionMode::Browse);
        list.add_css_class("choices");
        let shown = RefCell::default();
        Self { list, shown }
    }

    pub fn widget(&self) -> &gtk::ListBox {
        &self.list
    }

    /// Show the choices matching `query`, the first one highlighted.
    pub fn show_matching(&self, choices: &[Choice], query: &str) {
        self.list.remove_all();
        let matching: Vec<_> = (0..choices.len())
            .filter(|&i| choices[i].matches(query))
            .collect();
        for (position, &i) in matching.iter().enumerate() {
            // The first nine answer to Ctrl and their number.
            let shortcut = (position < 9).then_some(position + 1);
            self.list.append(&row::choice_row(&choices[i], shortcut));
        }
        *self.shown.borrow_mut() = matching;
        self.highlight(0);
    }

    /// Move the highlight one row down or up, staying within the rows.
    pub fn move_highlight(&self, down: bool) {
        let current = self.highlighted();
        self.highlight(if down {
            current + 1
        } else {
            current.saturating_sub(1)
        });
    }

    pub fn highlighted_choice(&self) -> Option<usize> {
        self.choice_at(self.highlighted())
    }

    /// The choice the row at `position`, counting from 0, opens.
    pub fn choice_at(&self, position: usize) -> Option<usize> {
        self.shown.borrow().get(position).copied()
    }

    /// Highlight the row opening `choice`, or the first if it isn't shown.
    pub fn highlight_choice(&self, choice: usize) {
        let position = self.shown.borrow().iter().position(|&c| c == choice);
        self.highlight(position.unwrap_or(0));
    }

    fn highlighted(&self) -> usize {
        self.list
            .selected_row()
            .map_or(0, |row| row.index() as usize)
    }

    fn highlight(&self, position: usize) {
        let last = self.shown.borrow().len().saturating_sub(1);
        let row = self.list.row_at_index(position.min(last) as i32);
        self.list.select_row(row.as_ref());
    }
}
