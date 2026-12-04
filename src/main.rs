#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;

#[cfg(target_os = "macos")]
fn main() {
    use doorman::{all_choices, run_request, timing};

    // The Safari script's calls need neither discovery nor AppKit.
    let args: Vec<_> = std::env::args().skip(1).collect();
    if let Some(done) = run_request(&args) {
        std::process::exit(i32::from(!done));
    }
    timing::mark("launched");
    // Search while AppKit starts up, which takes longer than the search.
    let early_choices = std::thread::spawn(all_choices);
    macos::run(early_choices);
}

#[cfg(target_os = "linux")]
fn main() -> gtk::glib::ExitCode {
    linux::run()
}
