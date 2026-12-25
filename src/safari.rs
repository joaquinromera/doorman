//! The rows Safari gets: one per profile, and a private window. Safari's
//! menu says which profiles there are; safari_open clicks it.

use crate::{
    choice::{Choice, Picture, Target},
    safari_memory, safari_menu, safari_profiles,
};
use std::{collections::HashMap, path::Path, thread};

const SAFARI_APP: &str = "/Applications/Safari.app";

/// One choice per Safari profile, showing its symbol from `profiles` (by
/// title), or a plain Safari choice without profiles, then a private
/// window. The menu is the one last read, kept in `memory`, less the profiles
/// gone from `profiles`; it is read again on the side, for the next link.
pub fn choices(profiles: &HashMap<String, Option<String>>, memory: &Path) -> Vec<Choice> {
    let menu = offered_menu(memory, profiles, safari_menu::profile_items);
    choices_for(menu.as_deref(), profiles)
}

/// The menu remembered in `memory` less the profiles gone from `profiles`,
/// with what `read` finds remembered in its place soon after. Only without
/// one remembered is it worth waiting for `read`.
fn offered_menu(
    memory: &Path,
    profiles: &HashMap<String, Option<String>>,
    read: fn() -> Option<Vec<String>>,
) -> Option<Vec<String>> {
    let remembered = safari_memory::recall(memory);
    let file = memory.to_owned();
    let read_again = move || {
        let live = read();
        live.inspect(|items| safari_memory::remember(items, &file))
    };
    match remembered {
        Some(menu) => {
            thread::spawn(read_again);
            Some(safari_profiles::still_listed(menu, profiles))
        }
        None => read_again(),
    }
}

/// The choices for the profile menu's `items`. Without a menu ever read,
/// only plain Safari: a private window needs the same permission to click.
fn choices_for(
    items: Option<&[String]>,
    profiles: &HashMap<String, Option<String>>,
) -> Vec<Choice> {
    let Some(items) = items else {
        return vec![plain_choice()];
    };
    // A profile the remembered menu lacks can still name windows alike.
    let titles = profiles.keys().map(String::as_str);
    let names: Vec<_> = items
        .iter()
        .map(|i| profile_name(i))
        .chain(titles)
        .collect();
    let profile = |(i, item): (usize, &String)| {
        profile_choice(i + 1, item, window_prefix(item, &names), profiles)
    };
    let mut choices: Vec<_> = items.iter().enumerate().map(profile).collect();
    if choices.is_empty() {
        choices.push(plain_choice());
    }
    choices.push(private_choice());
    choices
}

fn private_choice() -> Choice {
    Choice {
        browser: "Safari".into(),
        profile: Some("Private".into()),
        app: SAFARI_APP.into(),
        picture: Some(Picture::Initial(None)),
        target: Target::SafariPrivate,
        id: "Safari window Private".into(),
    }
}

fn plain_choice() -> Choice {
    let args = ["-b", "com.apple.Safari"].map(String::from).to_vec();
    Choice {
        browser: "Safari".into(),
        profile: None,
        app: SAFARI_APP.into(),
        picture: None,
        target: Target::Run {
            program: "/usr/bin/open".into(),
            args,
        },
        id: "Safari".into(),
    }
}

fn profile_choice(
    index: usize,
    menu_item: &str,
    window_prefix: Option<String>,
    profiles: &HashMap<String, Option<String>>,
) -> Choice {
    let name = profile_name(menu_item);
    let symbol = symbol_of(index, name, profiles).cloned();
    Choice {
        browser: "Safari".into(),
        profile: Some(name.into()),
        app: SAFARI_APP.into(),
        picture: symbol.map(Picture::Symbol),
        target: Target::SafariProfile {
            item: menu_item.into(),
            window_prefix,
        },
        id: format!("Safari profile {name}"),
    }
}

/// The symbol of the profile at `index` in the menu. The default profile
/// comes first there and has no title in the database.
fn symbol_of<'a>(
    index: usize,
    name: &str,
    profiles: &'a HashMap<String, Option<String>>,
) -> Option<&'a String> {
    let default = || profiles.get("").filter(|_| index == 1);
    profiles.get(name).or_else(default)?.as_ref()
}

/// "New Work Window" becomes "Work"; other titles, such as other languages,
/// stay whole.
fn profile_name(menu_item: &str) -> &str {
    english_name(menu_item).unwrap_or(menu_item)
}

fn english_name(menu_item: &str) -> Option<&str> {
    let name = menu_item.strip_prefix("New ");
    name.and_then(|s| s.strip_suffix(" Window"))
}

/// How the names of the profile's windows start, "Work — ", as Safari titles
/// them. None when that can't single them out: a menu in another language,
/// or another profile among `names` whose windows' names could start the
/// same.
// shortcut: other languages never reuse a window; learn their menu wording
// if people ask.
fn window_prefix(menu_item: &str, names: &[&str]) -> Option<String> {
    let name = english_name(menu_item)?;
    let own = format!("{name} — ");
    let clashes = |other: &&str| {
        let theirs = format!("{other} — ");
        *other != name && (theirs.starts_with(&own) || own.starts_with(&theirs))
    };
    (!names.iter().any(clashes)).then_some(own)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        path::PathBuf,
        time::{Duration, Instant},
    };

    #[test]
    fn offers_each_profile_or_plain_safari_then_a_private_window() {
        let titles = |items: Option<&[&str]>| {
            let items = items.map(|i| i.iter().map(|&i| i.into()).collect::<Vec<_>>());
            let choices = choices_for(items.as_deref(), &HashMap::new());
            let titles = choices.iter().map(|c| c.title().to_owned());
            titles.collect::<Vec<_>>()
        };
        assert_eq!(titles(None), ["Safari"]);
        assert_eq!(titles(Some(&[])), ["Safari", "Private"]);
        let two = ["New Work Window", "New Me Window"];
        assert_eq!(titles(Some(&two)), ["Work", "Me", "Private"]);
    }

    #[test]
    fn names_the_profile_from_its_menu_item() {
        assert_eq!(profile_name("New Side Project Window"), "Side Project");
        assert_eq!(
            profile_name("Nueva ventana Trabajo"),
            "Nueva ventana Trabajo"
        );
    }

    #[test]
    fn remembers_the_menu_item_to_click_and_how_its_windows_are_named() {
        let menu = ["New Neo Window".to_string()];
        let choice = choices_for(Some(&menu), &HashMap::new()).remove(0);
        assert_eq!(choice.title(), "Neo");
        let target = Target::SafariProfile {
            item: "New Neo Window".into(),
            window_prefix: Some("Neo — ".into()),
        };
        assert_eq!(choice.target, target);
    }

    #[test]
    fn names_windows_only_of_profiles_it_can_tell_apart() {
        let names = ["Work", "Work — Old", "Workshop"];
        let prefix = |item| window_prefix(item, &names);
        assert_eq!(prefix("New Work Window"), None);
        assert_eq!(prefix("New Work — Old Window"), None);
        assert_eq!(prefix("New Workshop Window"), Some("Workshop — ".into()));
        assert_eq!(window_prefix("Nueva ventana Trabajo", &[]), None);
    }

    #[test]
    fn names_no_windows_alike_with_a_profile_only_the_database_lists() {
        let menu = ["New Personal Window", "New Work — Old Window"].map(String::from);
        let profiles = [
            ("Work — Old".into(), None),
            ("Work — Old — New".into(), None),
        ];
        let choices = choices_for(Some(&menu), &profiles.into());
        let target = Target::SafariProfile {
            item: "New Work — Old Window".into(),
            window_prefix: None,
        };
        assert_eq!(choices[1].target, target);
    }

    #[test]
    fn shows_each_profile_symbol_and_the_untitled_one_on_the_default_profile() {
        let profiles = [("", "person.fill"), ("Music", "guitars.fill")];
        let profiles = profiles.map(|(t, s)| (t.into(), Some(s.into()))).into();
        // The default profile is the first in the menu.
        let menu = ["New Personal Window", "New Music Window", "New Side Window"];
        let choices = choices_for(Some(&menu.map(String::from)), &profiles);
        let pictures: Vec<_> = choices.into_iter().map(|c| c.picture).collect();
        let symbol = |name: &str| Some(Picture::Symbol(name.into()));
        let private = Some(Picture::Initial(None));
        let expected = [symbol("person.fill"), symbol("guitars.fill"), None, private];
        assert_eq!(pictures, expected);
    }

    /// What the menu read holds in the tests below.
    fn live_menu() -> Option<Vec<String>> {
        let items = ["New Personal Window", "New Work Window", "New Music Window"];
        Some(items.map(String::from).to_vec())
    }

    /// A memory of its own for one test, in a folder to remove after it.
    fn memory(test: &str) -> (PathBuf, PathBuf) {
        let dir = std::env::temp_dir().join(format!("doorman-{test}-{}", std::process::id()));
        let memory = dir.join("safari-profiles.json");
        (dir, memory)
    }

    #[test]
    fn waits_for_the_menu_only_when_none_was_ever_read() {
        let (dir, memory) = memory("first-menu");
        let none = HashMap::new();
        assert_eq!(offered_menu(&memory, &none, || None), None);
        assert_eq!(offered_menu(&memory, &none, live_menu), live_menu());
        // Safari is open, and too busy to answer in time.
        let busy = || {
            thread::sleep(Duration::from_secs(10));
            None
        };
        assert_eq!(offered_menu(&memory, &none, busy), live_menu());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn has_the_menu_as_it_is_now_for_the_next_link() {
        let (dir, memory) = memory("next-menu");
        let (none, old) = (HashMap::new(), vec!["New Work Window".to_string()]);
        safari_memory::remember(&old, &memory);
        assert_eq!(offered_menu(&memory, &none, live_menu), Some(old));
        let deadline = Instant::now() + Duration::from_secs(5);
        while safari_memory::recall(&memory) != live_menu() {
            assert!(Instant::now() < deadline, "the menu read is remembered");
            thread::sleep(Duration::from_millis(1));
        }
        assert_eq!(offered_menu(&memory, &none, || None), live_menu());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn drops_remembered_profiles_that_are_no_longer_listed() {
        let (dir, memory) = memory("stale");
        safari_memory::remember(&live_menu().unwrap(), &memory);
        let profiles = [("".into(), None), ("Music".into(), None)].into();
        let offered = offered_menu(&memory, &profiles, || None).unwrap();
        assert_eq!(offered, ["New Personal Window", "New Music Window"]);
        // The memory itself is left whole.
        assert_eq!(safari_memory::recall(&memory), live_menu());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
