//! The rows the search leaves, and which of them show.

use super::view::View;
use doorman::{choice::Choice, order};

pub struct Rows<'a> {
    choices: &'a mut [Choice],
    query: String,
    /// How many the screen has room for.
    fitting: usize,
    /// The index of the choice each row opens, top to bottom.
    matching: Vec<usize>,
    pub view: View,
}

impl<'a> Rows<'a> {
    /// One for each of `choices`.
    pub fn new(choices: &'a mut [Choice], fitting: usize) -> Self {
        let mut rows = Self {
            choices,
            query: String::new(),
            fitting,
            matching: vec![],
            view: View::new(0, fitting),
        };
        rows.show_matching("");
        rows
    }

    /// Leave those that match `query`, from the first one on.
    pub fn show_matching(&mut self, query: &str) {
        self.query = query.into();
        self.match_again();
        self.view = View::new(self.matching.len(), self.fitting);
    }

    /// Put the row at position `from` where the one at `onto` is, highlighted
    /// and in view, and its choice where that one's is. Whether it moved.
    pub fn move_row(&mut self, from: usize, onto: usize) -> bool {
        let ends = self.choice_at(from).zip(self.choice_at(onto));
        let Some((from, to)) = ends.filter(|(from, to)| from != to) else {
            return false;
        };
        order::move_choice(self.choices, from, to);
        self.match_again();
        self.view = self.view.highlight(onto);
        true
    }

    fn match_again(&mut self) {
        let matches = |&index: &usize| self.choices[index].matches(&self.query);
        self.matching = (0..self.choices.len()).filter(matches).collect();
    }

    /// All there are to search, in the order the rows were put.
    pub fn choices(&self) -> &[Choice] {
        self.choices
    }

    /// The index of the choice that the row at `position` opens.
    pub fn choice_at(&self, position: usize) -> Option<usize> {
        self.matching.get(position).copied()
    }

    /// The rows in view, each with its position among those that match.
    pub fn in_view(&self) -> impl Iterator<Item = (usize, &Choice)> {
        let row = |position| Some((position, &self.choices[self.choice_at(position)?]));
        self.view.in_view().filter_map(row)
    }
}

#[cfg(test)]
mod tests {
    use super::{super::testing::choice, *};

    fn titles(rows: &Rows) -> Vec<(usize, String)> {
        let row = |(position, choice): (usize, &Choice)| (position, choice.title().into());
        rows.in_view().map(row).collect()
    }

    #[test]
    fn leaves_the_rows_that_match_and_knows_their_choices() {
        let mut choices = ["Work", "Home", "Homework"].map(|title| choice(title, "x"));
        let mut rows = Rows::new(&mut choices, 10);
        assert_eq!(rows.view.shown(), 3);
        rows.view = rows.view.down();
        rows.show_matching("wORK");
        assert_eq!(titles(&rows), [(0, "Work".into()), (1, "Homework".into())]);
        assert_eq!(rows.view.highlighted(), Some(0), "the first again");
        assert_eq!(
            [0, 1, 2].map(|at| rows.choice_at(at)),
            [Some(0), Some(2), None]
        );
        rows.show_matching("nothing");
        assert_eq!(rows.view.highlighted(), None);
        assert!(titles(&rows).is_empty());
        assert_eq!(rows.choices().len(), 3, "there to search again");
        rows.show_matching("");
        assert_eq!(rows.view.shown(), 3);
    }

    #[test]
    fn gives_only_the_rows_in_view() {
        let mut choices = ["A", "B", "C"].map(|title| choice(title, "x"));
        let mut rows = Rows::new(&mut choices, 2);
        rows.view = rows.view.scrolled(1);
        assert_eq!(titles(&rows), [(1, "B".into()), (2, "C".into())]);
    }

    #[test]
    fn moves_a_row_among_those_that_match_and_its_choice_among_all() {
        let mut choices = ["Home", "Work", "Wonder", "Window"].map(|title| choice(title, "x"));
        let mut rows = Rows::new(&mut choices, 2);
        // Wonder onto Work, with the others out of sight.
        rows.show_matching("wo");
        assert!(rows.move_row(1, 0));
        let order: Vec<_> = rows.choices().iter().map(Choice::title).collect();
        assert_eq!(order, ["Home", "Wonder", "Work", "Window"]);
        assert_eq!(rows.view.highlighted(), Some(0));
        assert!(!rows.move_row(0, 0) && !rows.move_row(0, 2) && !rows.move_row(2, 0));
        rows.show_matching("");
        assert!(rows.move_row(0, 3));
        assert_eq!(rows.view.in_view(), 2..4, "it is out of view");
    }
}
