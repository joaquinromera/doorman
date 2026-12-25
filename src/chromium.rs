//! Chromium-family browsers and their profiles, read from each browser's
//! `Local State` file.

use crate::choice::Choice;
use installed::{Installed, TargetOf};
use std::path::Path;

mod installed;

#[cfg(target_os = "linux")]
#[path = "chromium/linux.rs"]
mod platform;
#[cfg(target_os = "macos")]
#[path = "chromium/macos.rs"]
mod platform;
#[cfg(target_os = "windows")]
#[path = "chromium/windows.rs"]
mod platform;

pub use platform::BROWSERS;
#[cfg(target_os = "windows")]
pub use platform::choices_in_first_of;
#[cfg(target_os = "linux")]
pub use platform::{SNAPS, choices_installed_as, flatpak_choices};

/// A browser, and where one way of installing it puts things.
pub struct Browser {
    /// What people call it: "Chrome".
    pub name: &'static str,
    /// The .app bundle on macOS, the executable on Linux and Windows.
    app: &'static str,
    /// Folder holding `Local State`, under the folder for app data.
    data_dir: &'static str,
}

/// One choice per profile of each of `browsers` installed in `applications`,
/// with profiles read from under `app_data`, followed by its private window
/// and its guest mode.
pub fn choices(browsers: &[Browser], applications: &Path, app_data: &Path) -> Vec<Choice> {
    choices_started_by(platform::target, browsers, applications, app_data)
}

/// The same, for browsers that `target` says how to start.
fn choices_started_by(
    target: TargetOf,
    browsers: &[Browser],
    applications: &Path,
    app_data: &Path,
) -> Vec<Choice> {
    let installed = browsers.iter().map(|b| (b, applications.join(b.app)));
    let installed = installed.filter(|(_, app)| app.exists());
    let choices = installed.flat_map(|(b, app)| {
        let (name, app) = (b.name, &*app.to_string_lossy());
        Installed { name, app, target }.choices(&app_data.join(b.data_dir))
    });
    choices.collect()
}
