//! Finds the browsers and profiles on this computer and opens links with
//! them. The picker window is in the binary, under src/macos.

pub mod choice;
pub mod chromium;
mod chromium_avatar;
pub mod chromium_profile;
pub mod initial;
pub mod launch;
pub mod order;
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
#[cfg(target_os = "macos")]
pub mod timing;

use choice::Choice;
use std::{
    env,
    path::{Path, PathBuf},
};

/// Every browser and profile the picker can offer, discovered afresh so
/// new profiles show up without a restart.
#[cfg(target_os = "macos")]
pub fn all_choices() -> Vec<Choice> {
    let home = env::var("HOME").unwrap_or_default();
    let app_support = Path::new(&home).join("Library/Application Support");
    let mut choices = chromium::choices(Path::new("/Applications"), &app_support);
    let profiles = safari_profiles::profiles(&Path::new(&home).join(safari_profiles::DATABASE));
    let memory = app_support.join("Doorman/safari-profiles.json");
    choices.extend(safari::choices(&profiles, &memory));
    order::arrange(&mut choices, &order_file());
    choices
}

/// Every browser and profile the picker can offer, discovered afresh so
/// new profiles show up without a restart.
#[cfg(target_os = "linux")]
pub fn all_choices() -> Vec<Choice> {
    let mut choices = chromium::choices(Path::new("/usr/bin"), &config_dir());
    order::arrange(&mut choices, &order_file());
    choices
}

/// Keep the order of `choices` for the links to come.
pub fn save_order(choices: &[Choice]) {
    if let Err(error) = order::save(choices, &order_file()) {
        eprintln!("doorman: could not save the order of the rows: {error}");
    }
}

#[cfg(target_os = "macos")]
fn order_file() -> PathBuf {
    let home = env::var("HOME").unwrap_or_default();
    Path::new(&home).join("Library/Application Support/Doorman/order.txt")
}

#[cfg(target_os = "linux")]
fn order_file() -> PathBuf {
    config_dir().join("doorman/order.txt")
}

/// Where Chrome looks for its data too.
#[cfg(target_os = "linux")]
fn config_dir() -> PathBuf {
    // Empty counts as unset, or paths would hang off the current folder.
    let config = env::var_os("XDG_CONFIG_HOME").filter(|dir| !dir.is_empty());
    let home = env::var("HOME").unwrap_or_default();
    config.map_or_else(|| Path::new(&home).join(".config"), PathBuf::from)
}
