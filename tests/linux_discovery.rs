//! Discovery of Chrome-family browsers installed as packages, Snaps or
//! Flatpaks, against fake folders laid out the way each of them does.
#![cfg(target_os = "linux")]

mod scratch;

use doorman::{
    choice::{Choice, Target},
    chromium,
};
use scratch::Scratch;
use std::{
    fs,
    path::{Path, PathBuf},
};

/// A fake browser at `app` whose one profile, in `data_dir`, is named "Work".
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

#[test]
fn finds_a_flatpak_browser_and_its_profiles() {
    let scratch = Scratch::new("flatpak");
    let data_dir = ".var/app/com.google.Chrome/config/google-chrome";
    let app = install_with_work_profile(&scratch, "exports/bin/com.google.Chrome", data_dir);
    let [bin, data] = ["exports/bin", ".var/app"].map(|dir| scratch.0.join(dir));
    let choices = chromium::flatpak_choices(&bin, Path::new("/nonexistent"), &data);
    let rows: Vec<_> = choices.iter().map(Choice::title).collect();
    assert_eq!(rows, ["Work", "Private", "Guest"]);
    assert!(choices.iter().all(|row| row.browser == "Chrome"));
    assert!(choices.iter().all(|row| Path::new(&row.app) == app));
    let work = "--profile-directory=Default";
    let runs = |args: &[&str]| Target::Flatpak {
        exported: app.to_string_lossy().into(),
        args: args.iter().map(|&arg| arg.into()).collect(),
    };
    assert_eq!(choices[0].target, runs(&[work]));
    assert_eq!(choices[1].target, runs(&[work, "--incognito"]));
    assert_eq!(choices[2].target, runs(&["--guest"]));
}

#[test]
fn lists_a_flatpak_installed_for_everyone_and_the_user_once() {
    let scratch = Scratch::new("flatpak-twice");
    let brave_data = ".var/app/com.brave.Browser/config/BraveSoftware/Brave-Browser";
    let chrome_data = ".var/app/com.google.Chrome/config/google-chrome";
    for bin in ["system", "user"] {
        install_with_work_profile(&scratch, &format!("{bin}/com.brave.Browser"), brave_data);
    }
    install_with_work_profile(&scratch, "system/com.google.Chrome", chrome_data);
    let [system, user, data] = ["system", "user", ".var/app"].map(|dir| scratch.0.join(dir));
    let choices = chromium::flatpak_choices(&system, &user, &data);
    let work = ids(&choices)
        .into_iter()
        .filter(|id| id.contains("profile"));
    let expected = ["flatpak Chrome", "user flatpak Brave"];
    assert!(work.eq(expected.map(|row| format!("{row} profile Default"))));
}

#[test]
fn lists_two_versions_of_a_flatpak_apart() {
    let scratch = Scratch::new("flatpak-beta");
    let data_dir = ".var/app/com.google.Chrome/config/google-chrome";
    for (bin, branch) in [("system", "stable"), ("user", "beta")] {
        let app =
            install_with_work_profile(&scratch, &format!("{bin}/com.google.Chrome"), data_dir);
        let script = format!("exec flatpak run --branch={branch} com.google.Chrome \"$@\"");
        fs::write(app, script).unwrap();
    }
    let [system, user, data] = ["system", "user", ".var/app"].map(|dir| scratch.0.join(dir));
    assert_eq!(chromium::flatpak_choices(&system, &user, &data).len(), 6);
}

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

#[test]
fn tells_apart_the_rows_of_a_browser_installed_two_ways() {
    let scratch = Scratch::new("two-ways");
    install_with_work_profile(&scratch, "bin/chromium", "config/chromium");
    let snap_data = "snap/chromium/common/chromium";
    install_with_work_profile(&scratch, "snap/bin/chromium", snap_data);
    let [bin, config, snap_bin] = ["bin", "config", "snap/bin"].map(|dir| scratch.0.join(dir));
    let packaged = chromium::packaged_choices(&bin, &config);
    let snap = chromium::choices_installed_as("snap", chromium::SNAPS, &snap_bin, &scratch.0);
    // Saved orders hold the ids of packaged browsers, so those stay.
    let rows = ["profile Default", "window Private", "window Guest"];
    assert_eq!(ids(&packaged), rows.map(|row| format!("Chromium {row}")));
    assert_eq!(ids(&snap), rows.map(|row| format!("snap Chromium {row}")));
}

#[test]
fn finds_a_packaged_chromium_under_either_name_and_lists_it_once() {
    let scratch = Scratch::new("chromium-names");
    let [bin, config] = ["bin", "config"].map(|dir| scratch.0.join(dir));
    let found = || {
        let choices = chromium::packaged_choices(&bin, &config);
        let rows = ["profile Default", "window Private", "window Guest"];
        assert_eq!(ids(&choices), rows.map(|row| format!("Chromium {row}")));
        PathBuf::from(&choices[0].app)
    };
    let fedoras = install_with_work_profile(&scratch, "bin/chromium-browser", "config/chromium");
    assert_eq!(found(), fedoras);
    let usual = install_with_work_profile(&scratch, "bin/chromium", "config/chromium");
    assert_eq!(found(), usual);
}

#[test]
fn leaves_out_a_packaged_command_that_only_starts_a_snap() {
    let scratch = Scratch::new("snap-starter");
    let app = install_with_work_profile(&scratch, "bin/chromium-browser", "config/chromium");
    // How the one in Ubuntu's chromium-browser package begins.
    fs::write(app, "#!/bin/sh\nif ! [ -x /snap/bin/chromium ]; then\n").unwrap();
    let [bin, config] = ["bin", "config"].map(|dir| scratch.0.join(dir));
    assert_eq!(ids(&chromium::packaged_choices(&bin, &config)), [""; 0]);
}

fn ids(choices: &[Choice]) -> Vec<&str> {
    choices.iter().map(|choice| choice.id.as_str()).collect()
}
