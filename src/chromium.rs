//! Chromium-family browsers and their profiles, read from each browser's
//! `Local State` file.

use crate::{
    choice::{Choice, Picture},
    chromium_profile::{Profile, last_used_dir, profiles},
};
use std::{
    fs,
    path::{Path, PathBuf},
};

#[cfg_attr(target_os = "linux", path = "chromium/linux.rs")]
#[cfg_attr(target_os = "macos", path = "chromium/macos.rs")]
#[cfg_attr(target_os = "windows", path = "chromium/windows.rs")]
mod platform;

struct Browser {
    name: &'static str,
    /// The .app bundle on macOS, the executable on Linux and Windows,
    /// relative to an applications folder.
    app: &'static str,
    /// Folder holding `Local State`, under the platform's folder for app data.
    data_dir: &'static str,
}

/// One choice per profile of every Chromium-family browser installed in one
/// of the `applications` folders, with profiles read from under `app_data`,
/// followed by its private window and its guest mode.
pub fn choices(applications: &[impl AsRef<Path>], app_data: &Path) -> Vec<Choice> {
    let installed = platform::BROWSERS
        .iter()
        .filter_map(|b| Some((b, installed_app(applications, b.app)?)));
    let choices =
        installed.flat_map(|(b, app)| browser_choices(b, &app.to_string_lossy(), app_data));
    choices.collect()
}

/// Where `app` is, in the first of the `applications` folders that has it.
fn installed_app(applications: &[impl AsRef<Path>], app: &str) -> Option<PathBuf> {
    let mut paths = applications.iter().map(|folder| folder.as_ref().join(app));
    paths.find(|path| path.exists())
}

fn browser_choices(browser: &Browser, app: &str, app_data: &Path) -> Vec<Choice> {
    let data_dir = app_data.join(browser.data_dir);
    let json = fs::read_to_string(data_dir.join("Local State")).unwrap_or_default();
    let profiles = profiles(&json);
    let windows = window_choices(browser.name, app, last_used_dir(&json, &profiles));
    let choice = |p: Profile| profile_choice(browser.name, app, p.picture(&data_dir), p);
    profiles.into_iter().map(choice).chain(windows).collect()
}

/// A private window, which keeps no history, and guest mode, which also
/// leaves out the profile's bookmarks, extensions and settings.
fn window_choices(browser: &str, app: &str, last_used: &str) -> [Choice; 2] {
    // Without a profile, a browser that was closed asks which one to use.
    let profile = profile_flag(last_used);
    let private = [profile.as_str(), private_flag(browser)];
    [
        window_choice(browser, app, "Private", &private),
        window_choice(browser, app, "Guest", &["--guest"]),
    ]
}

fn profile_flag(dir: &str) -> String {
    format!("--profile-directory={dir}")
}

fn profile_choice(browser: &str, app: &str, picture: Picture, profile: Profile) -> Choice {
    Choice {
        browser: browser.into(),
        profile: Some(profile.name),
        app: app.into(),
        picture: Some(picture),
        target: platform::target(app, &[&profile_flag(&profile.dir)]),
    }
}

fn private_flag(browser: &str) -> &'static str {
    match browser {
        "Edge" => "--inprivate",
        _ => "--incognito",
    }
}

/// A row for a kind of window that belongs to no profile in the list.
fn window_choice(browser: &str, app: &str, title: &str, flags: &[&str]) -> Choice {
    Choice {
        browser: browser.into(),
        profile: Some(title.into()),
        app: app.into(),
        picture: Some(Picture::Initial(None)),
        target: platform::target(app, flags),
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
