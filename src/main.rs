#[cfg(target_os = "macos")]
mod macos;

use doorman::all_choices;

#[cfg(target_os = "macos")]
fn main() {
    use doorman::timing;

    timing::mark("launched");
    // Search while AppKit starts up, which takes longer than the search.
    let early_choices = std::thread::spawn(all_choices);
    macos::run(early_choices);
}

// shortcut: no picker on Linux yet, so list what it would offer; the panel
// replaces this.
#[cfg(target_os = "linux")]
fn main() {
    for choice in all_choices() {
        println!("{} / {}", choice.browser, choice.title());
    }
}
