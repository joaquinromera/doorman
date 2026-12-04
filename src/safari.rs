//! The rows Safari gets: one per profile, and a private window. Safari's
//! menu says which profiles there are; safari_open clicks it.

use crate::{
    choice::{Choice, Picture, Target},
    safari_memory, safari_menu,
};
use std::{collections::HashMap, path::Path};

const SAFARI_APP: &str = "/Applications/Safari.app";

/// One choice per Safari profile, showing its symbol from `profiles` (by
/// title), or a plain Safari choice without profiles, then a private
/// window. The menu last read is kept in `memory` for when Safari is closed,
/// and then only the profiles still in `profiles` are offered.
pub fn choices(profiles: &HashMap<String, Option<String>>, memory: &Path) -> Vec<Choice> {
    let menu = safari_memory::latest(safari_menu::profile_items(), memory, profiles);
    choices_for(menu.as_deref(), profiles)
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
    let profile = |(i, item): (usize, &String)| profile_choice(i + 1, item, profiles);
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
    }
}

fn profile_choice(
    index: usize,
    menu_item: &str,
    profiles: &HashMap<String, Option<String>>,
) -> Choice {
    let name = profile_name(menu_item);
    let symbol = symbol_of(index, name, profiles).cloned();
    Choice {
        browser: "Safari".into(),
        profile: Some(name.into()),
        app: SAFARI_APP.into(),
        picture: symbol.map(Picture::Symbol),
        target: Target::SafariProfile(menu_item.into()),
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
    let name = menu_item
        .strip_prefix("New ")
        .and_then(|s| s.strip_suffix(" Window"));
    name.unwrap_or(menu_item)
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
    fn remembers_the_menu_item_to_click() {
        let choice = profile_choice(2, "New Neo Window", &HashMap::new());
        assert_eq!(choice.title(), "Neo");
        let item = Target::SafariProfile("New Neo Window".into());
        assert_eq!(choice.target, item);
    }

    #[test]
    fn shows_each_profile_symbol_and_the_untitled_one_on_the_default_profile() {
        let profiles = [("", "person.fill"), ("Music", "guitars.fill")];
        let profiles = profiles.map(|(t, s)| (t.into(), Some(s.into()))).into();
        let picture = |index, item| profile_choice(index, item, &profiles).picture;
        let symbol = |name: &str| Some(Picture::Symbol(name.into()));
        assert_eq!(picture(1, "New Personal Window"), symbol("person.fill"));
        assert_eq!(picture(2, "New Music Window"), symbol("guitars.fill"));
        assert_eq!(picture(3, "New Side Project Window"), None);
    }
}
