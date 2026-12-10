//! The rows Safari gets: one per profile, and a private window. Safari's
//! menu says which profiles there are; safari_open clicks it.

use crate::{
    choice::{Choice, Picture, Target},
    safari_memory, safari_menu, safari_profiles,
};
use std::{collections::HashMap, path::Path};

const SAFARI_APP: &str = "/Applications/Safari.app";

/// One choice per Safari profile, showing its symbol from `profiles` (by
/// title), or a plain Safari choice without profiles, then a private
/// window. The menu last read is kept in `memory` for when Safari is closed,
/// and then only the profiles still in `profiles` are offered.
pub fn choices(profiles: &HashMap<String, Option<String>>, memory: &Path) -> Vec<Choice> {
    let menu = offered_menu(safari_menu::profile_items(), memory, profiles);
    choices_for(menu.as_deref(), profiles)
}

/// The menu read `live`, or else the one remembered in `memory` less the
/// profiles gone from `profiles`: a live read is the truth.
fn offered_menu(
    live: Option<Vec<String>>,
    memory: &Path,
    profiles: &HashMap<String, Option<String>>,
) -> Option<Vec<String>> {
    let remembered = live.is_none();
    let menu = safari_memory::latest(live, memory)?;
    Some(if remembered {
        safari_profiles::still_listed(menu, profiles)
    } else {
        menu
    })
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
        let picture = |index, item| profile_choice(index, item, None, &profiles).picture;
        let symbol = |name: &str| Some(Picture::Symbol(name.into()));
        assert_eq!(picture(1, "New Personal Window"), symbol("person.fill"));
        assert_eq!(picture(2, "New Music Window"), symbol("guitars.fill"));
        assert_eq!(picture(3, "New Side Project Window"), None);
    }

    #[test]
    fn drops_remembered_profiles_no_longer_listed_only_when_safari_is_unread() {
        let dir = std::env::temp_dir().join(format!("doorman-stale-{}", std::process::id()));
        let memory = dir.join("safari-profiles.json");
        let items = ["New Personal Window", "New Work Window", "New Music Window"];
        let items = items.map(String::from).to_vec();
        let profiles = [("".into(), None), ("Music".into(), None)].into();
        let live = offered_menu(Some(items.clone()), &memory, &profiles);
        assert_eq!(live, Some(items.clone()));
        let closed = offered_menu(None, &memory, &profiles).unwrap();
        assert_eq!(closed, ["New Personal Window", "New Music Window"]);
        // The memory itself is left whole.
        assert_eq!(safari_memory::latest(None, &memory), Some(items));
        std::fs::remove_dir_all(dir).unwrap();
    }
}
