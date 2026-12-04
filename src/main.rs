#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;

#[cfg(target_os = "macos")]
fn main() {
    use doorman::{all_choices, timing};

    timing::mark("launched");
    // Search while AppKit starts up, which takes longer than the search.
    let early_choices = std::thread::spawn(all_choices);
    macos::run(early_choices);
}

#[cfg(target_os = "linux")]
fn main() -> gtk::glib::ExitCode {
    linux::run()
}

// shortcut: discovery and launching only, replace once Windows has a picker.
#[cfg(target_os = "windows")]
fn main() -> std::process::ExitCode {
    eprintln!("Doorman has no picker on Windows yet");
    std::process::ExitCode::FAILURE
}
