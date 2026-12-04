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
#[cfg(target_os = "linux")]
use std::path::PathBuf;
use std::{env, path::Path};

/// Every browser and profile the picker can offer, discovered afresh so
/// new profiles show up without a restart.
#[cfg(target_os = "macos")]
pub fn all_choices() -> Vec<Choice> {
    let home = env::var("HOME").unwrap_or_default();
    let app_support = Path::new(&home).join("Library/Application Support");
    let applications = Path::new("/Applications");
    let mut choices = chromium::choices(chromium::BROWSERS, applications, &app_support);
    let symbols = safari_symbols::symbols(&Path::new(&home).join(safari_symbols::DATABASE));
    let memory = app_support.join("Doorman/safari-profiles.json");
    choices.extend(safari::choices(&symbols, &memory));
    choices
}

/// Every browser and profile the picker can offer, discovered afresh so
/// new profiles show up without a restart.
#[cfg(target_os = "linux")]
pub fn all_choices() -> Vec<Choice> {
    let home = PathBuf::from(env::var_os("HOME").unwrap_or_default());
    // Chrome looks for its data in the same place.
    let config = dir_from_env("XDG_CONFIG_HOME", home.join(".config"));
    let packaged = chromium::choices(chromium::BROWSERS, Path::new("/usr/bin"), &config);
    let snaps = chromium::choices(chromium::SNAPS, Path::new("/snap/bin"), &home);
    [packaged, snaps, flatpak_choices(&home)]
        .into_iter()
        .flatten()
        .collect()
}

/// The Flatpak browsers installed for everyone, then those for this user.
// shortcut: one installed both ways is listed twice.
#[cfg(target_os = "linux")]
fn flatpak_choices(home: &Path) -> Vec<Choice> {
    let user_data = dir_from_env("XDG_DATA_HOME", home.join(".local/share"));
    let system = PathBuf::from("/var/lib/flatpak/exports/bin");
    let exports = [system, user_data.join("flatpak/exports/bin")];
    let apps = home.join(".var/app");
    let found = |bin: &PathBuf| chromium::choices(chromium::FLATPAKS, bin, &apps);
    exports.iter().flat_map(found).collect()
}

#[cfg(target_os = "linux")]
fn dir_from_env(variable: &str, fallback: PathBuf) -> PathBuf {
    env::var_os(variable).map_or(fallback, PathBuf::from)
}
