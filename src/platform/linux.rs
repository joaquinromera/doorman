//! Where Doorman keeps its files on Linux, and the browsers it finds there.

use crate::{choice::Choice, chromium, order};
use std::{
    env,
    path::{Path, PathBuf},
};

/// The rules the user writes to skip the panel; Doorman only reads them.
pub fn rules_file() -> PathBuf {
    config_dir().join("doorman/rules.json")
}

/// Every browser and profile the picker can offer, discovered afresh so
/// new profiles show up without a restart.
pub fn all_choices() -> Vec<Choice> {
    let home = PathBuf::from(env::var_os("HOME").unwrap_or_default());
    let packaged = chromium::choices(chromium::BROWSERS, Path::new("/usr/bin"), &config_dir());
    let snap_bin = Path::new("/snap/bin");
    let snaps = chromium::choices_installed_as("snap", chromium::SNAPS, snap_bin, &home);
    let found = [packaged, snaps, flatpak_choices(&home)];
    let mut choices: Vec<_> = found.into_iter().flatten().collect();
    order::arrange(&mut choices, &order_file());
    choices
}

/// The Flatpak browsers installed for everyone, then those for this user.
// shortcut: one installed both ways is listed twice.
fn flatpak_choices(home: &Path) -> Vec<Choice> {
    let user_data = dir_from_env("XDG_DATA_HOME", home.join(".local/share"));
    let user = user_data.join("flatpak/exports/bin");
    let system = PathBuf::from("/var/lib/flatpak/exports/bin");
    let exports = [("flatpak", system), ("user flatpak", user)];
    let apps = home.join(".var/app");
    let found = |(way, bin): &(&str, PathBuf)| chromium::flatpak_choices(way, bin, &apps);
    exports.iter().flat_map(found).collect()
}

/// The folder `variable` names, or `fallback` when it names none.
fn dir_from_env(variable: &str, fallback: PathBuf) -> PathBuf {
    // Empty counts as unset, or paths would hang off the current folder.
    let named = env::var_os(variable).filter(|dir| !dir.is_empty());
    named.map_or(fallback, PathBuf::from)
}

pub(crate) fn order_file() -> PathBuf {
    config_dir().join("doorman/order.txt")
}

/// Where Chrome looks for its data too.
fn config_dir() -> PathBuf {
    let home = env::var("HOME").unwrap_or_default();
    dir_from_env("XDG_CONFIG_HOME", Path::new(&home).join(".config"))
}
