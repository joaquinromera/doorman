//! Finds the browsers and profiles on this Mac and opens links with them.
//! The picker window is in the binary, under src/macos.

pub mod choice;
pub mod chromium;
pub mod chromium_profile;
pub mod launch;
pub mod safari;
mod safari_menu;
pub mod safari_symbols;
pub mod timing;

use choice::Choice;
use std::{env, path::Path};

/// Every browser and profile the picker can offer, discovered afresh so
/// new profiles show up without a restart.
pub fn all_choices() -> Vec<Choice> {
    let home = env::var("HOME").unwrap_or_default();
    let app_support = Path::new(&home).join("Library/Application Support");
    let mut choices = chromium::choices(Path::new("/Applications"), &app_support);
    let symbols = safari_symbols::symbols(&Path::new(&home).join(safari_symbols::DATABASE));
    choices.extend(safari::choices(&symbols));
    choices
}
