//! The rows the search leaves, and which of them show.

use super::view::View;
use doorman::choice::Choice;

pub struct Rows<'a> {
    choices: &'a [Choice],
    /// How many the screen has room for.
    fitting: usize,
    /// The index of the choice each row opens, top to bottom.
    matching: Vec<usize>,
    pub view: View,
}

impl<'a> Rows<'a> {
    /// One for each of `choices`.
    pub fn new(choices: &'a [Choice], fitting: usize) -> Self {
        let mut rows = Self {
            choices,
            fitting,
            matching: vec![],
            view: View::new(0, fitting),
        };
        rows.show_matching("");
        rows
    }

    /// Leave those that match `query`, from the first one on.
    pub fn show_matching(&mut self, query: &str) {
        let matches = |&index: &usize| self.choices[index].matches(query);
        self.matching = (0..self.choices.len()).filter(matches).collect();
        self.view = View::new(self.matching.len(), self.fitting);
    }

    /// All there are to search.
    pub fn choices(&self) -> &'a [Choice] {
        self.choices
    }

    /// The index of the choice that the row at `position` opens.
    pub fn choice_at(&self, position: usize) -> Option<usize> {
        self.matching.get(position).copied()
    }

    /// The rows in view, each with its position among those that match.
    pub fn in_view(&self) -> impl Iterator<Item = (usize, &'a Choice)> {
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
        let choices = ["Work", "Home", "Homework"].map(|title| choice(title, "x"));
        let mut rows = Rows::new(&choices, 10);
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
        let choices = ["A", "B", "C"].map(|title| choice(title, "x"));
        let mut rows = Rows::new(&choices, 2);
        rows.view = rows.view.scrolled(1);
        assert_eq!(titles(&rows), [(1, "B".into()), (2, "C".into())]);
    }
}
