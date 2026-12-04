//! Finds the browsers and profiles on this computer and opens links with
//! them. The picker window is in the binary, under src/macos.

pub mod choice;
pub mod chromium;
mod chromium_avatar;
pub mod chromium_profile;
pub mod initial;
pub mod launch;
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
use std::env;
#[cfg(not(target_os = "windows"))]
use std::path::Path;
#[cfg(not(target_os = "macos"))]
use std::path::PathBuf;

/// Every browser and profile the picker can offer, discovered afresh so
/// new profiles show up without a restart.
#[cfg(target_os = "macos")]
pub fn all_choices() -> Vec<Choice> {
    let home = env::var("HOME").unwrap_or_default();
    let app_support = Path::new(&home).join("Library/Application Support");
    let mut choices = chromium::choices(&["/Applications"], &app_support);
    let symbols = safari_symbols::symbols(&Path::new(&home).join(safari_symbols::DATABASE));
    let memory = app_support.join("Doorman/safari-profiles.json");
    choices.extend(safari::choices(&symbols, &memory));
    choices
}

/// Every browser and profile the picker can offer, discovered afresh so
/// new profiles show up without a restart.
#[cfg(target_os = "linux")]
pub fn all_choices() -> Vec<Choice> {
    // Chrome looks for its data in the same place.
    let config = env::var_os("XDG_CONFIG_HOME").map(PathBuf::from);
    let home = env::var("HOME").unwrap_or_default();
    let config = config.unwrap_or_else(|| Path::new(&home).join(".config"));
    chromium::choices(&["/usr/bin"], &config)
}

/// Every browser and profile the picker can offer, discovered afresh so
/// new profiles show up without a restart.
#[cfg(target_os = "windows")]
pub fn all_choices() -> Vec<Choice> {
    // Browsers install for everyone or for one user.
    let roots = ["ProgramFiles", "ProgramFiles(x86)", "LOCALAPPDATA"];
    let applications: Vec<_> = roots.into_iter().filter_map(env::var_os).collect();
    let app_data = PathBuf::from(env::var_os("LOCALAPPDATA").unwrap_or_default());
    chromium::choices(&applications, &app_data)
}
