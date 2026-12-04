//! Chromium-family browsers and their profiles, read from each browser's
//! `Local State` file.

use crate::{
    choice::{Choice, Picture},
    chromium_profile::{Profile, profiles},
};
use std::{fs, path::Path};

#[cfg_attr(target_os = "linux", path = "chromium/linux.rs")]
#[cfg_attr(target_os = "macos", path = "chromium/macos.rs")]
mod platform;

struct Browser {
    name: &'static str,
    /// The .app bundle on macOS, the executable on Linux.
    app: &'static str,
    /// Folder holding `Local State`, under the platform's folder for app data.
    data_dir: &'static str,
}

/// One choice per profile of every Chromium-family browser installed in
/// `applications`, with profiles read from under `app_data`, followed by its
/// private window and its guest mode.
pub fn choices(applications: &Path, app_data: &Path) -> Vec<Choice> {
    let installed = platform::BROWSERS
        .iter()
        .map(|b| (b, applications.join(b.app)));
    let installed = installed.filter(|(_, app)| app.exists());
    let choices =
        installed.flat_map(|(b, app)| browser_choices(b, &app.to_string_lossy(), app_data));
    choices.collect()
}

fn browser_choices(browser: &Browser, app: &str, app_data: &Path) -> Vec<Choice> {
    let data_dir = app_data.join(browser.data_dir);
    let json = fs::read_to_string(data_dir.join("Local State")).unwrap_or_default();
    let profiles = profiles(&json).into_iter();
    let choice = |p: Profile| profile_choice(browser.name, app, p.picture(&data_dir), p);
    // A private window keeps no history, guest mode also leaves out the
    // profile's bookmarks, extensions and settings.
    let windows = [
        ("Private", private_flag(browser.name)),
        ("Guest", "--guest"),
    ];
    let windows = windows.map(|(title, flag)| window_choice(browser.name, app, title, flag));
    profiles.map(choice).chain(windows).collect()
}

fn profile_choice(browser: &str, app: &str, picture: Picture, profile: Profile) -> Choice {
    Choice {
        browser: browser.into(),
        profile: Some(profile.name),
        app: app.into(),
        picture: Some(picture),
        target: platform::target(app, &format!("--profile-directory={}", profile.dir)),
    }
}

fn private_flag(browser: &str) -> &'static str {
    match browser {
        "Edge" => "--inprivate",
        _ => "--incognito",
    }
}

/// A row for a kind of window that belongs to no profile in the list.
fn window_choice(browser: &str, app: &str, title: &str, flag: &str) -> Choice {
    Choice {
        browser: browser.into(),
        profile: Some(title.into()),
        app: app.into(),
        picture: Some(Picture::Initial(None)),
        target: platform::target(app, flag),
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
