// Without this a console window would open along with the picker.
#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "windows")]
mod windows;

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
    // SAFETY: nothing has started a thread yet.
    unsafe { doorman::drawing::without_the_gpu() };
    linux::run()
}

#[cfg(target_os = "windows")]
fn main() -> std::process::ExitCode {
    doorman::timing::mark("launched");
    windows::run()
}
