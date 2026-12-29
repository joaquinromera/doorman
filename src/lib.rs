//! Finds the browsers and profiles on this computer and opens links with
//! them. The picker window is in the binary, in a folder for each system.

mod any_case;
pub mod choice;
pub mod chromium;
mod chromium_avatar;
pub mod chromium_profile;
#[cfg(target_os = "linux")]
pub mod drawing;
pub mod initial;
pub mod launch;
pub mod launched;
#[cfg(any(target_os = "linux", target_os = "windows"))]
pub mod link;
pub mod link_queue;
pub mod local_time;
pub mod no_rows;
pub mod order;
#[cfg(target_os = "linux")]
#[path = "platform/linux.rs"]
mod platform;
#[cfg(target_os = "macos")]
#[path = "platform/macos.rs"]
mod platform;
#[cfg(target_os = "windows")]
#[path = "platform/windows.rs"]
mod platform;
pub mod row_digits;
pub mod rules;
#[cfg(target_os = "macos")]
pub mod safari;
#[cfg(target_os = "macos")]
mod safari_memory;
#[cfg(target_os = "macos")]
mod safari_menu;
#[cfg(target_os = "macos")]
mod safari_open;
#[cfg(target_os = "macos")]
pub mod safari_profiles;
#[cfg(any(target_os = "macos", target_os = "windows"))]
pub mod timing;

use choice::Choice;
pub use platform::{all_choices, rules_file};

/// Keep the order of `choices` for the links to come.
pub fn save_order(choices: &[Choice]) {
    if let Err(error) = order::save(choices, &platform::order_file()) {
        eprintln!("doorman: could not save the order of the rows: {error}");
    }
}

#[cfg(test)]
mod tests {
    #[cfg(target_os = "macos")]
    const BESIDE: &str = "Library/Application Support/Doorman/rules.json";
    #[cfg(target_os = "linux")]
    const BESIDE: &str = "doorman/rules.json";
    // APPDATA can be redirected anywhere; tests/windows_folders.rs checks
    // that the rules follow it.
    #[cfg(target_os = "windows")]
    const BESIDE: &str = r"Doorman\rules.json";

    #[test]
    fn keeps_the_rules_beside_the_other_app_data() {
        assert!(super::rules_file().ends_with(BESIDE));
    }
}
