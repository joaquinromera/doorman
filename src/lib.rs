//! Finds the browsers and profiles on this computer and opens links with
//! them. The picker window is in the binary, under src/macos.

pub mod choice;
pub mod chromium;
mod chromium_avatar;
pub mod chromium_profile;
pub mod initial;
pub mod launch;
pub mod local_time;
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
pub mod safari_symbols;
#[cfg(target_os = "macos")]
pub mod timing;

use choice::Choice;
use std::{
    env,
    path::{Path, PathBuf},
};

/// Where macOS apps keep their data.
#[cfg(target_os = "macos")]
fn app_support() -> PathBuf {
    let home = env::var("HOME").unwrap_or_default();
    Path::new(&home).join("Library/Application Support")
}

/// The rules the user writes to skip the panel; Doorman only reads them.
#[cfg(target_os = "macos")]
pub fn rules_file() -> PathBuf {
    app_support().join("Doorman/rules.json")
}

/// Every browser and profile the picker can offer, discovered afresh so
/// new profiles show up without a restart.
#[cfg(target_os = "macos")]
pub fn all_choices() -> Vec<Choice> {
    let home = env::var("HOME").unwrap_or_default();
    let app_support = app_support();
    let mut choices = chromium::choices(Path::new("/Applications"), &app_support);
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
    chromium::choices(Path::new("/usr/bin"), &config)
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    #[test]
    fn keeps_the_rules_beside_the_other_app_data() {
        let beside = "Library/Application Support/Doorman/rules.json";
        assert!(super::rules_file().ends_with(beside));
    }
}
