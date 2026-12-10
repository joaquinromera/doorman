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
    let sql = "SELECT title, extra_attributes FROM bookmarks WHERE type = 1 AND subtype = 2";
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

#[cfg(test)]
mod tests {
    use super::*;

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
            "CREATE TABLE bookmarks (title, extra_attributes, type, subtype);
             INSERT INTO bookmarks VALUES (NULL, X'{DEFAULT_PROFILE}', 1, 2);
             INSERT INTO bookmarks VALUES ('Work', NULL, 1, 2);"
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
}
