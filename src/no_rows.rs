//! What the picker says where the rows would be when it has none to show.

use crate::{choice::Choice, chromium::BROWSERS};

/// Why no row is shown: there are no `choices`, or the search matches none of
/// them.
pub fn explanation(choices: &[Choice]) -> String {
    if !choices.is_empty() {
        return "Nothing matches your search.".into();
    }
    let names: Vec<_> = BROWSERS.iter().map(|browser| browser.name).collect();
    let names = names.join(", ");
    format!("Doorman found none of the browsers it opens links with: {names}.")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::choice::Target;

    #[test]
    fn tells_a_search_without_matches_from_a_computer_without_browsers() {
        let choice = Choice {
            browser: "Chrome".into(),
            profile: None,
            app: "chrome".into(),
            picture: None,
            target: Target::Run {
                program: "chrome".into(),
                args: vec![],
            },
            id: "Chrome".into(),
        };
        assert_eq!(explanation(&[choice]), "Nothing matches your search.");
        let none = "Doorman found none of the browsers it opens links with: \
                    Chrome, Brave, Edge, Vivaldi, Chromium.";
        assert_eq!(explanation(&[]), none);
    }
}
