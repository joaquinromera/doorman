//! Chrome-family discovery against real folders: a fake folder of installed
//! browsers and a fake app data folder, laid out the way each platform does.

use doorman::{
    choice::{Choice, Picture, Target},
    chromium,
};
use std::{fs, path::PathBuf};

#[cfg(target_os = "macos")]
const CHROME: [&str; 2] = [
    "Applications/Google Chrome.app",
    "Application Support/Google/Chrome",
];
#[cfg(target_os = "linux")]
const CHROME: [&str; 2] = ["bin/google-chrome-stable", "config/google-chrome"];

/// A scratch folder for one test, emptied when the test ends.
struct Scratch(PathBuf);

impl Scratch {
    fn new(test: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("doorman-{test}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }

    fn install_chrome(&self) -> PathBuf {
        let app = self.0.join(CHROME[0]);
        fs::create_dir_all(app.parent().unwrap()).unwrap();
        fs::write(&app, b"").unwrap();
        app
    }

    fn write_local_state(&self, json: &str) {
        let dir = self.data_dir();
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("Local State"), json).unwrap();
    }

    fn add_photo(&self, profile_dir: &str) -> PathBuf {
        let photo = self.data_dir().join(profile_dir);
        fs::create_dir_all(&photo).unwrap();
        let photo = photo.join("Google Profile Picture.png");
        fs::write(&photo, b"png").unwrap();
        photo
    }

    fn add_avatar(&self, file: &str) -> PathBuf {
        let avatars = self.data_dir().join("Avatars");
        fs::create_dir_all(&avatars).unwrap();
        fs::write(avatars.join(file), b"png").unwrap();
        avatars.join(file)
    }

    fn data_dir(&self) -> PathBuf {
        self.0.join(CHROME[1])
    }

    fn choices(&self) -> Vec<Choice> {
        let [app, data] = CHROME.map(|path| self.0.join(path.split('/').next().unwrap()));
        chromium::choices(chromium::BROWSERS, &app, &data)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn offers_each_profile_of_an_installed_browser_then_its_private_and_guest_windows() {
    let scratch = Scratch::new("profiles");
    let app = scratch.install_chrome();
    scratch.write_local_state(
        r#"{"profile":{"last_used":"Profile 3",
            "info_cache":{"Default":{"name":"Personal"},"Profile 3":{"name":"Work"}}}}"#,
    );
    let choices = scratch.choices();
    let titles: Vec<_> = choices
        .iter()
        .map(|c| (c.browser.as_str(), c.title()))
        .collect();
    let expected = ["Personal", "Work", "Private", "Guest"].map(|title| ("Chrome", title));
    assert_eq!(titles, expected);
    let app = app.to_string_lossy();
    let work = "--profile-directory=Profile 3";
    assert_eq!(choices[1].target, open_with(&app, &[work]));
    assert_eq!(choices[2].target, open_with(&app, &[work, "--incognito"]));
    assert_eq!(choices[3].target, open_with(&app, &["--guest"]));
}

#[cfg(target_os = "macos")]
fn open_with(app: &str, flags: &[&str]) -> Target {
    let args = [&["-na", app, "--args"], flags].concat();
    let args = args.into_iter().map(String::from).collect();
    let program = "/usr/bin/open".into();
    Target::Run { program, args }
}

#[cfg(target_os = "linux")]
fn open_with(app: &str, flags: &[&str]) -> Target {
    let args = flags.iter().map(|&f| f.into()).collect();
    let program = app.into();
    Target::Run { program, args }
}

#[test]
fn offers_the_default_profile_when_the_browser_never_ran() {
    let scratch = Scratch::new("never-ran");
    scratch.install_chrome();
    let choices = scratch.choices();
    let titles: Vec<_> = choices.iter().map(Choice::title).collect();
    assert_eq!(titles, ["Default", "Private", "Guest"]);
}

#[test]
fn skips_browsers_that_are_not_installed() {
    let scratch = Scratch::new("not-installed");
    scratch.write_local_state(r#"{"profile":{"info_cache":{"Default":{"name":"Personal"}}}}"#);
    assert!(scratch.choices().is_empty());
}

#[test]
fn shows_the_account_photo_when_its_file_is_there_and_the_initial_otherwise() {
    let scratch = Scratch::new("pictures");
    scratch.install_chrome();
    let photo_file =
        r#""gaia_picture_file_name":"Google Profile Picture.png","use_gaia_picture":true"#;
    scratch.write_local_state(&format!(
        r#"{{"profile":{{"info_cache":{{"Default":{{"name":"Me",{photo_file}}},
        "Profile 1":{{"name":"Work",{photo_file},"default_avatar_fill_color":-1}}}}}}}}"#
    ));
    let photo = scratch.add_photo("Default");
    let pictures: Vec<_> = scratch.choices().into_iter().map(|c| c.picture).collect();
    let photo = Picture::Photo(photo.to_string_lossy().into());
    assert_eq!(
        pictures,
        [
            Some(photo),
            Some(Picture::Initial(Some(0xFFFF_FFFF))),
            Some(Picture::Initial(None)),
            Some(Picture::Initial(None))
        ]
    );
}

#[test]
fn shows_a_built_in_avatar_once_chrome_has_downloaded_it() {
    let scratch = Scratch::new("avatars");
    scratch.install_chrome();
    let dragon = r#""avatar_icon":"chrome://theme/IDR_PROFILE_AVATAR_29""#;
    let fox = r#""avatar_icon":"chrome://theme/IDR_PROFILE_AVATAR_31""#;
    scratch.write_local_state(&format!(
        r#"{{"profile":{{"info_cache":{{"Default":{{"name":"Me",{dragon}}},"Profile 1":{{"name":"Work",{fox}}}}}}}}}"#
    ));
    let dragon = scratch.add_avatar("avatar_origami_dragon.png");
    let pictures: Vec<_> = scratch.choices().into_iter().map(|c| c.picture).collect();
    let dragon = Picture::Photo(dragon.to_string_lossy().into());
    let initial = || Some(Picture::Initial(None));
    assert_eq!(pictures, [Some(dragon), initial(), initial(), initial()]);
}

/// A fake browser at `app` whose one profile, in `data_dir`, is named "Work".
#[cfg(target_os = "linux")]
fn install_with_work_profile(scratch: &Scratch, app: &str, data_dir: &str) -> PathBuf {
    let app = scratch.0.join(app);
    fs::create_dir_all(app.parent().unwrap()).unwrap();
    fs::write(&app, b"").unwrap();
    let data_dir = scratch.0.join(data_dir);
    fs::create_dir_all(&data_dir).unwrap();
    let json = r#"{"profile":{"info_cache":{"Default":{"name":"Work"}}}}"#;
    fs::write(data_dir.join("Local State"), json).unwrap();
    app
}

#[cfg(target_os = "linux")]
#[test]
fn finds_a_flatpak_browser_and_its_profiles() {
    let scratch = Scratch::new("flatpak");
    let data_dir = ".var/app/com.google.Chrome/config/google-chrome";
    let app = install_with_work_profile(&scratch, "exports/bin/com.google.Chrome", data_dir);
    let [bin, data] = ["exports/bin", ".var/app"].map(|dir| scratch.0.join(dir));
    let choices = chromium::choices(chromium::FLATPAKS, &bin, &data);
    let first = (choices[0].browser.as_str(), choices[0].title());
    assert_eq!(first, ("Chrome", "Work"));
    let work = "--profile-directory=Default";
    assert_eq!(
        choices[0].target,
        open_with(&app.to_string_lossy(), &[work])
    );
}

#[cfg(target_os = "linux")]
#[test]
fn finds_snap_browsers_and_their_profiles() {
    let scratch = Scratch::new("snap");
    install_with_work_profile(&scratch, "bin/chromium", "snap/chromium/common/chromium");
    let brave_data = "snap/brave/current/.config/BraveSoftware/Brave-Browser";
    install_with_work_profile(&scratch, "bin/brave", brave_data);
    let choices = chromium::choices(chromium::SNAPS, &scratch.0.join("bin"), &scratch.0);
    let work = choices.iter().filter(|c| c.title() == "Work");
    let browsers: Vec<_> = work.map(|c| c.browser.as_str()).collect();
    assert_eq!(browsers, ["Chromium", "Brave"]);
}
