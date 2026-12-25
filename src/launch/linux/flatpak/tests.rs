//! The command for each kind of link, against files that are really there.

use super::*;
use crate::{choice::Target, launch::command};
use std::{env, os::unix::fs::symlink, process};

/// A folder of the test's own with what an installed Flatpak browser and
/// a page leave there.
struct Home(PathBuf);

impl Home {
    fn new(test: &str) -> Self {
        let home = env::temp_dir().join(format!("doorman-{test}-{}", process::id()));
        fs::create_dir_all(&home).unwrap();
        fs::write(home.join("com.google.Chrome"), "").unwrap();
        fs::write(home.join("mi p\u{e1}gina.html"), "").unwrap();
        // Without symbolic links, which the temporary folder may be behind.
        Self(home.canonicalize().unwrap())
    }

    /// The link to `name` here, which is written as links write it.
    fn link(&self, name: &str) -> String {
        let home = glib::filename_to_uri(&self.0, None).unwrap();
        format!("{home}/{name}")
    }

    /// The command that opens `url` in Chrome's private window.
    fn command(&self, url: &str) -> Vec<String> {
        let exported = self.exported();
        let args = FLAGS.map(String::from).to_vec();
        let command = command(&Target::Flatpak { exported, args }, url);
        let words = [command.get_program()]
            .into_iter()
            .chain(command.get_args());
        words.map(|word| word.to_string_lossy().into()).collect()
    }

    fn exported(&self) -> String {
        self.0.join("com.google.Chrome").to_string_lossy().into()
    }
}

impl Drop for Home {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

const FLAGS: [&str; 2] = ["--profile-directory=Default", "--incognito"];
const PAGE: &str = "mi%20p%C3%A1gina.html";

/// The command that has Flatpak lend Chrome the file of `link`.
fn lending(link: &str) -> Vec<String> {
    let [profile, private] = FLAGS;
    let flatpak = ["flatpak", "run", "--file-forwarding", "com.google.Chrome"];
    let rest = [profile, private, "@@u", link, "@@"];
    flatpak.into_iter().chain(rest).map(String::from).collect()
}

#[test]
fn has_flatpak_lend_the_app_a_file_that_is_there() {
    let home = Home::new("lent");
    let link = home.link(PAGE);
    assert_eq!(home.command(&link), lending(&link));
    let shouted = link.replacen("file", "FILE", 1);
    assert_eq!(home.command(&shouted), lending(&link));
}

#[test]
fn keeps_what_a_link_says_after_the_path_of_its_file() {
    let home = Home::new("part");
    for after_path in ["#part", "?a=b", "?a=b#part"] {
        let link = home.link(PAGE) + after_path;
        assert_eq!(home.command(&link), lending(&link));
    }
}

#[test]
fn names_the_file_that_a_symbolic_link_by_another_name_leads_to() {
    let home = Home::new("symlink");
    symlink("mi p\u{e1}gina.html", home.0.join("latest.html")).unwrap();
    for after_path in ["", "#part", "?a=b#part"] {
        let [latest, page] = ["latest.html", PAGE].map(|name| home.link(name) + after_path);
        assert_eq!(home.command(&latest), lending(&page));
    }
}

#[test]
fn keeps_the_place_of_a_symbolic_link_by_the_name_of_its_file() {
    let home = Home::new("same-name");
    let folder = home.0.join("pages");
    fs::create_dir(&folder).unwrap();
    symlink("../mi p\u{e1}gina.html", folder.join("mi p\u{e1}gina.html")).unwrap();
    let link = home.link(&format!("pages/{PAGE}"));
    assert_eq!(home.command(&link), lending(&link));
}

#[test]
fn follows_a_symbolic_link_only_to_a_file_the_browser_takes_for_the_same_kind() {
    let home = Home::new("endings");
    fs::write(home.0.join("abc123"), "").unwrap();
    symlink("abc123", home.0.join("page.html")).unwrap();
    symlink("mi p\u{e1}gina.html", home.0.join("latest")).unwrap();
    let [page, latest, file] = ["page.html", "latest", PAGE].map(|name| home.link(name));
    assert_eq!(home.command(&page), lending(&page));
    assert_eq!(home.command(&latest), lending(&file));
}

#[test]
fn looks_for_a_file_past_two_dots_where_flatpak_does() {
    let home = Home::new("dots");
    fs::create_dir_all(home.0.join("deep/folder")).unwrap();
    fs::write(home.0.join("deep/below.html"), "").unwrap();
    symlink("deep/folder", home.0.join("folder")).unwrap();
    let page = home.link(&format!("folder/../{PAGE}"));
    assert_eq!(home.command(&page), lending(&page));
    // There through the symbolic link only, where Flatpak does not look.
    let below = home.link("folder/../below.html");
    assert_eq!(home.command(&below)[0], home.exported());
}

#[test]
fn runs_the_exported_command_for_what_flatpak_does_not_lend() {
    let home = Home::new("not-lent");
    let [gone, folder] = ["gone.html", ""].map(|name| home.link(name));
    for link in [&gone, &folder, "https://x.y/a?b=c"] {
        let [profile, private] = FLAGS;
        assert_eq!(
            home.command(link),
            [&home.exported(), profile, private, link]
        );
    }
}

#[test]
fn runs_the_exported_command_of_an_app_that_is_gone_so_that_it_fails() {
    let home = Home::new("app-gone");
    fs::remove_file(home.exported()).unwrap();
    assert_eq!(home.command(&home.link(PAGE))[0], home.exported());
}
