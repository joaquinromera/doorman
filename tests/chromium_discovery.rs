//! Chrome-family discovery against real folders: a fake folder of installed
//! browsers and a fake app data folder, laid out the way each platform does.

mod chrome;
mod scratch;

use doorman::choice::{Choice, Picture, Target};
use scratch::Scratch;
use std::{fs, path::PathBuf};

impl Scratch {
    fn add_avatar(&self, file: &str) -> PathBuf {
        let avatars = self.data_dir().join("Avatars");
        fs::create_dir_all(&avatars).unwrap();
        fs::write(avatars.join(file), b"png").unwrap();
        avatars.join(file)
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
// Windows has no other kind of target than Run.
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

#[cfg(target_os = "windows")]
#[test]
fn takes_each_browser_from_the_first_folder_that_has_it() {
    use doorman::chromium;
    use std::path::Path;
    let scratch = Scratch::new("first-folder");
    let app = scratch.install_chrome();
    let [programs, data] = scratch.roots();
    let programs_32 = scratch.0.join("Program Files (x86)");
    scratch.install(r"Program Files (x86)\Google\Chrome\Application\chrome.exe");
    let folders = [scratch.0.join("Elsewhere"), programs, programs_32];
    let choices = chromium::choices_in_first_of(chromium::BROWSERS, &folders, &data);
    let apps: Vec<_> = choices
        .iter()
        .map(|choice| Path::new(&choice.app))
        .collect();
    // The default profile, a private window and guest mode, once.
    assert_eq!(apps, [app.as_path(); 3]);
}
