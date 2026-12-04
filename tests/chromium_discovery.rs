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
        chromium::choices(&app, &data)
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
    assert_opens(&choices[1].target, &app, &[work]);
    assert_opens(&choices[2].target, &app, &[work, "--incognito"]);
    assert_opens(&choices[3].target, &app, &["--guest"]);
}

/// macOS runs a script given the browser then the flags, Linux the browser.
// Linux has no other kind of target than Run.
#[allow(irrefutable_let_patterns)]
fn assert_opens(target: &Target, app: &str, flags: &[&str]) {
    let Target::Run { program, args } = target else {
        panic!("not a program: {target:?}");
    };
    let (run, before) = if cfg!(target_os = "macos") {
        assert_eq!(program, "/bin/sh");
        (&args[2], 3)
    } else {
        (program, 0)
    };
    assert_eq!(run, app);
    assert_eq!(args[before..], *flags);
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
