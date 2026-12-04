//! Discovery over whatever this machine has installed.

#[test]
fn names_every_choice_it_finds() {
    for choice in doorman::all_choices() {
        assert!(!choice.browser.is_empty() && !choice.title().is_empty());
    }
}

/// Edge ships with Windows, so this checks the real install paths.
#[cfg(target_os = "windows")]
#[test]
fn finds_edge_where_windows_installs_it() {
    let choices = doorman::all_choices();
    assert!(choices.iter().any(|choice| choice.browser == "Edge"));
}
