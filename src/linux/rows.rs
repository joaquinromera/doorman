//! The rows on screen: which choice each one opens, and which one is
//! highlighted for Return.

use super::{empty_list, row, scrolled_rows};
use doorman::{choice::Choice, row_digits};
use gtk::prelude::*;
use std::{cell::RefCell, collections::HashMap};

pub struct Rows {
    list: gtk::ListBox,
    /// The index of the choice each row opens, top to bottom.
    shown: RefCell<Vec<usize>>,
    /// Why the choices that could not be opened failed, by their id, which
    /// stays the same when the order changes.
    failures: RefCell<HashMap<String, String>>,
}

impl Rows {
    pub fn new() -> Self {
        let list = gtk::ListBox::new();
        list.set_selection_mode(gtk::SelectionMode::Browse);
        list.add_css_class("choices");
        let (shown, failures) = Default::default();
        Self {
            list,
            shown,
            failures,
        }
    }

    pub fn widget(&self) -> &gtk::ListBox {
        &self.list
    }

    /// Have the row of the choice with the id `row` say `reason` from the next
    /// time it is shown.
    pub fn mark_failed(&self, row: &str, reason: &str) {
        self.failures.borrow_mut().insert(row.into(), reason.into());
    }

    /// Show the choices matching `query`, the first one highlighted, or why
    /// there are none.
    pub fn show_matching(&self, choices: &[Choice], query: &str) {
        // The line of an empty list goes with the rows.
        self.list.remove_all();
        let failures = self.failures.borrow();
        let matching: Vec<_> = (0..choices.len())
            .filter(|&i| choices[i].matches(query))
            .collect();
        for (position, &i) in matching.iter().enumerate() {
            let failure = failures.get(&choices[i].id).map(String::as_str);
            let row = row::choice_row(&choices[i], row_digits::digit(position), failure);
            self.list.append(&row);
        }
        if matching.is_empty() {
            let line = empty_list::explanation(choices);
            self.list.set_placeholder(Some(&line));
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

    /// Highlight the row at `position`, or the last, and scroll to it.
    fn highlight(&self, position: usize) {
        let last = self.shown.borrow().len().saturating_sub(1);
        let row = self.list.row_at_index(position.min(last) as i32);
        self.list.select_row(row.as_ref());
        if let Some(row) = row {
            scrolled_rows::bring_into_view(&self.list, &row);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::linux::testing::{choice, texts};

    /// Rows showing `count` choices, P1 to P<count>.
    fn rows_of(count: usize) -> Rows {
        let choices: Vec<_> = (1..=count)
            .map(|n| choice(&format!("P{n}"), None))
            .collect();
        let rows = Rows::new();
        rows.show_matching(&choices, "");
        rows
    }

    #[gtk::test]
    fn shows_the_digits_of_the_first_ten_rows_and_no_more() {
        let rows = rows_of(11);
        let shortcut = |position| {
            let row = rows.widget().row_at_index(position).unwrap();
            let texts = texts(row.upcast_ref());
            texts.into_iter().find(|text| text.starts_with("Ctrl+"))
        };
        let shown: Vec<_> = (0..11).map(shortcut).collect();
        let digits = [1, 2, 3, 4, 5, 6, 7, 8, 9, 0];
        let hints = digits.map(|digit| Some(format!("Ctrl+{digit}")));
        let expected: Vec<_> = hints.into_iter().chain([None]).collect();
        assert_eq!(shown, expected);
    }

    #[gtk::test]
    fn highlights_the_row_of_a_choice_or_else_the_first() {
        let rows = rows_of(3);
        rows.highlight_choice(2);
        assert_eq!(rows.highlighted_choice(), Some(2));
        rows.highlight_choice(7);
        assert_eq!(rows.highlighted_choice(), Some(0));
    }
}
