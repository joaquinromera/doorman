//! Chromium-family browsers and their profiles, read from each browser's
//! `Local State` file.

use crate::{
    choice::{Choice, Picture, Target},
    chromium_profile::{LocalState, Profile},
};
use std::{fs, path::Path};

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

/// How to start the browser at a path with flags saying which window.
type TargetOf = fn(&str, &[&str]) -> Target;

/// A browser that was found, with what its rows have in common.
struct Installed<'a> {
    name: &'a str,
    app: &'a str,
    target: TargetOf,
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
        let found = Installed { name, app, target };
        browser_choices(&found, &app_data.join(b.data_dir))
    });
    choices.collect()
}

fn browser_choices(browser: &Installed, data_dir: &Path) -> Vec<Choice> {
    let json = fs::read_to_string(data_dir.join("Local State")).unwrap_or_default();
    let local_state = LocalState::parse(&json);
    let profiles = local_state.profiles();
    let last_used = local_state.last_used_dir(&profiles);
    let windows = window_choices(browser, last_used);
    let choice = |p: Profile| profile_choice(browser, p.picture(data_dir), p);
    profiles.into_iter().map(choice).chain(windows).collect()
}

/// A private window, which keeps no history, and guest mode, which also
/// leaves out the profile's bookmarks, extensions and settings.
fn window_choices(browser: &Installed, last_used: &str) -> [Choice; 2] {
    // Without a profile, a browser that was closed asks which one to use.
    let profile = profile_flag(last_used);
    let private = [profile.as_str(), private_flag(browser.name)];
    [
        window_choice(browser, "Private", &private),
        window_choice(browser, "Guest", &["--guest"]),
    ]
}

fn profile_flag(dir: &str) -> String {
    format!("--profile-directory={dir}")
}

fn profile_choice(browser: &Installed, picture: Picture, profile: Profile) -> Choice {
    Choice {
        browser: browser.name.into(),
        profile: Some(profile.name),
        app: browser.app.into(),
        picture: Some(picture),
        target: (browser.target)(browser.app, &[&profile_flag(&profile.dir)]),
        // By folder: names can repeat, and change.
        id: format!("{} profile {}", browser.name, profile.dir),
    }
}

fn private_flag(browser: &str) -> &'static str {
    match browser {
        "Edge" => "--inprivate",
        _ => "--incognito",
    }
}

/// A row for a kind of window that belongs to no profile in the list.
fn window_choice(browser: &Installed, title: &str, flags: &[&str]) -> Choice {
    Choice {
        browser: browser.name.into(),
        profile: Some(title.into()),
        app: browser.app.into(),
        picture: Some(Picture::Initial(None)),
        target: (browser.target)(browser.app, flags),
        id: format!("{} window {title}", browser.name),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn asks_each_browser_for_a_private_window_in_its_own_words() {
        assert_eq!(private_flag("Edge"), "--inprivate");
        assert_eq!(private_flag("Chrome"), "--incognito");
    }
}
