//! Discovery over whatever this machine has installed.

#[test]
fn names_every_choice_it_finds() {
    for choice in doorman::all_choices() {
        assert!(!choice.browser.is_empty() && !choice.title().is_empty());
    }
}
