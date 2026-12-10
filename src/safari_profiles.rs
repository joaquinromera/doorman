//! Safari's profiles and the SF Symbol each shows, read from Safari's own
//! database. macOS lets only apps with Full Disk Access read it; without that
//! nothing is found and Safari rows keep Safari's icon.

use objc2::rc::Retained;
use objc2_foundation::{
    NSData, NSDictionary, NSPropertyListReadOptions, NSPropertyListSerialization, NSString,
};
use rusqlite::{Connection, OpenFlags};
use std::{collections::HashMap, path::Path};

/// Safari's tabs database, where profiles are folder rows.
pub const DATABASE: &str = "Library/Containers/com.apple.Safari/Data/Library/Safari/SafariTabs.db";

/// Every profile's title with its symbol name, if it has one; the default
/// profile's title is empty.
pub fn profiles(database: &Path) -> HashMap<String, Option<String>> {
    let rows = profile_rows(database).unwrap_or_default();
    let profile = |(title, plist): (String, Vec<u8>)| (title, symbol_name(&plist));
    rows.into_iter().map(profile).collect()
}

fn profile_rows(database: &Path) -> rusqlite::Result<Vec<(String, Vec<u8>)>> {
    let db = Connection::open_with_flags(database, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    // A deleted profile can keep its row, marked deleted.
    let sql = "SELECT title, extra_attributes FROM bookmarks
               WHERE type = 1 AND subtype = 2 AND deleted = 0";
    let mut query = db.prepare(sql)?;
    let rows = query.query_map([], |row| {
        let title: Option<String> = row.get(0)?;
        Ok((
            title.unwrap_or_default(),
            row.get::<_, Option<Vec<u8>>>(1)?.unwrap_or_default(),
        ))
    })?;
    rows.collect()
}

/// The `SymbolImageName` of a profile row's property list.
pub fn symbol_name(plist: &[u8]) -> Option<String> {
    let data = NSData::with_bytes(plist);
    let options = NSPropertyListReadOptions::Immutable;
    let decoded = unsafe {
        NSPropertyListSerialization::propertyListWithData_options_format_error(
            &data,
            options,
            std::ptr::null_mut(),
        )
    };
    let attributes: Retained<NSDictionary> = decoded.ok()?.downcast().ok()?;
    let name = attributes.objectForKey(&NSString::from_str("SymbolImageName"))?;
    Some(name.downcast::<NSString>().ok()?.to_string())
}

/// The menu `items` whose profile is among `profiles`, by title, or all of
/// them when no profiles are known. The default profile, first in the menu,
/// has no title: it is kept while another profile exists, since Safari
/// drops the whole submenu with the last one.
// shortcut: a title found anywhere in an item keeps it, so a removed "Side
// Project" stays while "Side" exists; match whole names if menu wording is
// ever known in every language.
pub fn still_listed(items: Vec<String>, profiles: &HashMap<String, Option<String>>) -> Vec<String> {
    if profiles.is_empty() {
        return items;
    }
    let titles = || profiles.keys().filter(|title| !title.is_empty());
    let named = |item: &str| titles().any(|title| item.contains(title.as_str()));
    let default = titles().next().is_some();
    let listed = |(i, item): &(usize, String)| (*i == 0 && default) || named(item);
    let kept = items.into_iter().enumerate().filter(listed);
    kept.map(|(_, item)| item).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn titled(titles: &[&str]) -> HashMap<String, Option<String>> {
        titles.iter().map(|&t| (t.into(), None)).collect()
    }

    /// The default profile's attributes, as Safari 26 stores them.
    const DEFAULT_PROFILE: &str = "62706C6973743030D2010203045F101C4261636B67726F756E64496D6167654D6F64696669656453746174655F100F53796D626F6C496D6167654E616D6510015B706572736F6E2E66696C6C080D2C3E40000000000000010100000000000000050000000000000000000000000000004C";

    fn bytes(hex: &str) -> Vec<u8> {
        let byte = |i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap();
        (0..hex.len()).step_by(2).map(byte).collect()
    }

    #[test]
    fn reads_the_symbol_of_a_profile() {
        assert_eq!(
            symbol_name(&bytes(DEFAULT_PROFILE)).as_deref(),
            Some("person.fill")
        );
    }

    #[test]
    fn finds_nothing_in_what_is_not_a_property_list() {
        assert_eq!(symbol_name(b"not a plist"), None);
        assert_eq!(symbol_name(b""), None);
    }

    #[test]
    fn reads_the_profile_rows_of_a_tabs_database() {
        let path = std::env::temp_dir().join(format!("doorman-tabs-{}.db", std::process::id()));
        let db = Connection::open(&path).unwrap();
        let sql = format!(
            "CREATE TABLE bookmarks (title, extra_attributes, type, subtype, deleted);
             INSERT INTO bookmarks VALUES (NULL, X'{DEFAULT_PROFILE}', 1, 2, 0);
             INSERT INTO bookmarks VALUES ('Work', NULL, 1, 2, 0);
             INSERT INTO bookmarks VALUES ('Gone', NULL, 1, 2, 1);"
        );
        db.execute_batch(&sql).unwrap();
        let found = profiles(&path);
        std::fs::remove_file(&path).unwrap();
        let default = (String::new(), Some("person.fill".into()));
        assert_eq!(found, [default, ("Work".into(), None)].into());
    }

    #[test]
    fn finds_nothing_when_the_database_cannot_be_read() {
        assert!(profiles(Path::new("/nonexistent/SafariTabs.db")).is_empty());
    }

    #[test]
    fn finds_profile_titles_in_menu_items_of_any_language() {
        let items = ["Nueva ventana Personal", "Nueva ventana Trabajo"];
        let items = items.map(String::from).to_vec();
        let profiles = titled(&["", "Trabajo"]);
        assert_eq!(still_listed(items.clone(), &profiles), items);
    }

    #[test]
    fn drops_the_default_profile_with_the_last_other_one() {
        let items = ["New Personal Window", "New Work Window"];
        let items = items.map(String::from).to_vec();
        let renamed = still_listed(items.clone(), &titled(&["", "Music"]));
        assert_eq!(renamed, items[..1]);
        assert!(still_listed(items, &titled(&[""])).is_empty());
    }

    #[test]
    fn keeps_every_item_when_no_profiles_are_known() {
        let items = vec!["New Work Window".to_string()];
        assert_eq!(still_listed(items.clone(), &HashMap::new()), items);
    }
}
