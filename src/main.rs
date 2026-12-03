mod macos;

use doorman::{all_choices, timing};

fn main() {
    timing::mark("launched");
    // Search while AppKit starts up, which takes longer than the search.
    let early_choices = std::thread::spawn(all_choices);
    macos::run(early_choices);
}
