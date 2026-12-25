//! The row a rule names: a browser and maybe a profile, as the panel shows
//! them.

use crate::{any_case::folded, choice::Choice};
use std::fmt;

/// The names of a row, as a rule gives them or as a row has them.
#[derive(Debug, PartialEq)]
pub(super) struct RowName {
    pub(super) browser: String,
    pub(super) profile: Option<String>,
}

impl RowName {
    /// The one row in `choices` with these names, or why there is none: no
    /// row has them or several do. A rule cannot tell twins apart, so the
    /// panel has to ask.
    pub(super) fn only_in<'a>(&self, choices: &'a [Choice]) -> Result<&'a Choice, String> {
        let rows: Vec<_> = choices.iter().filter(|c| self.names(c)).collect();
        match rows[..] {
            [row] => Ok(row),
            _ => Err(self.no_single_row(rows.len(), choices)),
        }
    }

    /// In any case.
    fn names(&self, choice: &Choice) -> bool {
        folded(&choice.browser) == folded(&self.browser)
            && choice.profile.as_deref().map(folded) == self.profile.as_deref().map(folded)
    }

    /// Why the panel asks, and the rows there are to name instead.
    fn no_single_row(&self, found: usize, choices: &[Choice]) -> String {
        let rows: Vec<_> = choices.iter().map(Choice::name).collect();
        let rows = rows.join(", ");
        format!("a rule needs one row named {self}, there are {found}; the rows are {rows}")
    }
}

/// "Chrome Work", or "Safari" for a row without a profile.
impl fmt::Display for RowName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let profile = self.profile.iter().map(String::as_str);
        let names: Vec<_> = [self.browser.as_str()].into_iter().chain(profile).collect();
        f.write_str(&names.join(" "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_as_the_browser_then_the_profile_if_any() {
        let (browser, profile) = ("Chrome".to_string(), Some("Work".to_string()));
        let with_profile = RowName { browser, profile };
        assert_eq!(with_profile.to_string(), "Chrome Work");
        let (browser, profile) = ("Safari".to_string(), None);
        assert_eq!(RowName { browser, profile }.to_string(), "Safari");
    }
}
