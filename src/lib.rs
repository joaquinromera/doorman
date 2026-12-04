//! Finds the browsers and profiles on this computer and opens links with
//! them. The picker window is in the binary, under src/macos.

pub mod choice;
pub mod chromium;
mod chromium_avatar;
pub mod chromium_profile;
pub mod initial;
pub mod launch;
mod order;
#[cfg(target_os = "macos")]
pub mod safari;
#[cfg(target_os = "macos")]
mod safari_memory;
#[cfg(target_os = "macos")]
mod safari_menu;
#[cfg(target_os = "macos")]
mod safari_open;
#[cfg(target_os = "macos")]
pub mod safari_symbols;
#[cfg(target_os = "macos")]
pub mod timing;

use choice::Choice;
#[cfg(target_os = "linux")]
use std::path::PathBuf;
use std::{env, path::Path};

/// Every browser and profile the picker can offer, discovered afresh so
/// new profiles show up without a restart.
#[cfg(target_os = "macos")]
pub fn all_choices() -> Vec<Choice> {
    let home = env::var("HOME").unwrap_or_default();
    let app_support = Path::new(&home).join("Library/Application Support");
    let mut choices = chromium::choices(Path::new("/Applications"), &app_support);
    let symbols = safari_symbols::symbols(&Path::new(&home).join(safari_symbols::DATABASE));
    let memory = app_support.join("Doorman/safari-profiles.json");
    choices.extend(safari::choices(&symbols, &memory));
    order::arrange(&mut choices, &app_support.join("Doorman/order.txt"));
    choices
}

/// Every browser and profile the picker can offer, discovered afresh so
/// new profiles show up without a restart.
#[cfg(target_os = "linux")]
pub fn all_choices() -> Vec<Choice> {
    // Chrome looks for its data in the same place.
    // Empty counts as unset, or paths would hang off the current folder.
    let config = env::var_os("XDG_CONFIG_HOME").filter(|dir| !dir.is_empty());
    let config = config.map(PathBuf::from);
    let home = env::var("HOME").unwrap_or_default();
    let config = config.unwrap_or_else(|| Path::new(&home).join(".config"));
    let mut choices = chromium::choices(Path::new("/usr/bin"), &config);
    order::arrange(&mut choices, &config.join("doorman/order.txt"));
    choices
}
