//! The order of rows the user wants, from a text file edited by hand: one
//! "Browser / Profile" or just "Browser" per line.

use crate::choice::Choice;
use std::{
    fs,
    io::{self, Write},
    path::Path,
};

/// Sort `choices` as `file` lists them: browsers by the first line naming
/// them, rows within a browser by their own line. What is not listed comes
/// after what is, in the order found. A missing file is written with the
/// current order, to edit; one that cannot be read changes nothing.
pub fn arrange(choices: &mut [Choice], file: &Path) {
    match fs::read_to_string(file) {
        Ok(text) => sort(choices, &text),
        Err(e) if e.kind() == io::ErrorKind::NotFound && !choices.is_empty() => {
            write(choices, file)
        }
        Err(_) => {}
    }
}

fn sort(choices: &mut [Choice], text: &str) {
    let lines: Vec<_> = text.lines().map(parse).collect();
    // A stable sort, so rows ranked alike keep the order found.
    choices.sort_by_key(|choice| rank(choice, &lines));
}

/// The browser and profile a line names.
fn parse(line: &str) -> (&str, Option<&str>) {
    match line.split_once('/') {
        Some((browser, profile)) => (browser.trim(), Some(profile.trim())),
        None => (line.trim(), None),
    }
}

/// Where the choice's browser, then the choice itself, is first listed.
fn rank(choice: &Choice, lines: &[(&str, Option<&str>)]) -> (usize, usize) {
    let browser = choice.browser.trim();
    let row = (browser, choice.profile.as_deref().map(str::trim));
    let of_browser = lines.iter().position(|line| line.0 == browser);
    let of_row = lines.iter().position(|&line| line == row);
    let last = usize::MAX;
    (of_browser.unwrap_or(last), of_row.unwrap_or(last))
}

/// Save the order of `choices` in `file`, never over an existing one.
fn write(choices: &[Choice], file: &Path) {
    // Without the file, the rows just stay in the order found.
    let _ = file.parent().map(fs::create_dir_all);
    let created = fs::File::create_new(file);
    let _ = created.and_then(|mut f| f.write_all(listing(choices).as_bytes()));
}

/// One line per row, leaving out private and guest windows: unlisted, they
/// stay below profiles found later, such as once permissions are granted.
fn listing(choices: &[Choice]) -> String {
    // shortcut: told apart by name, so a profile named like one is left out
    // too; mark windows in Choice if that matters.
    let window = |c: &&Choice| matches!(c.profile.as_deref(), Some("Private" | "Guest"));
    let line = |c: &Choice| match &c.profile {
        Some(profile) => format!("{} / {profile}\n", c.browser),
        None => format!("{}\n", c.browser),
    };
    choices.iter().filter(|c| !window(c)).map(line).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::choice::Target;
    use std::path::PathBuf;

    /// A scratch folder for one test, not yet created.
    fn scratch(test: &str) -> PathBuf {
        std::env::temp_dir().join(format!("doorman-order-{test}-{}", std::process::id()))
    }

    fn choice(row: &str) -> Choice {
        let (browser, profile) = parse(row);
        let (program, args) = ("browser".into(), vec![]);
        Choice {
            browser: browser.into(),
            profile: profile.map(String::from),
            app: String::new(),
            picture: None,
            target: Target::Run { program, args },
        }
    }

    /// The rows after arranging `found` by `file`.
    fn arranged(found: &[&str], file: &Path) -> Vec<String> {
        let mut choices: Vec<_> = found.iter().map(|row| choice(row)).collect();
        arrange(&mut choices, file);
        let row = |c: &Choice| match &c.profile {
            Some(profile) => format!("{} / {profile}", c.browser),
            None => c.browser.clone(),
        };
        choices.iter().map(row).collect()
    }

    #[test]
    fn orders_rows_as_listed_and_puts_the_rest_after_them() {
        let dir = scratch("listed");
        fs::create_dir_all(&dir).unwrap();
        let file = dir.join("order.txt");
        let lines = [
            "Safari",
            "  Chrome/Work  ",
            "",
            "not a browser",
            "Safari / Me",
            "Chrome / Removed",
            "Chrome / Home / Old",
        ];
        fs::write(&file, lines.join("\r\n")).unwrap();
        let found = [
            "Brave / One",
            "Brave / Two",
            "Chrome / Home / Old",
            "Chrome / New",
            "Chrome / Work",
            "Edge",
            "Safari / Work",
            "Safari / Me",
        ];
        let expected = [
            "Safari / Me",
            "Safari / Work",
            "Chrome / Work",
            "Chrome / Home / Old",
            "Chrome / New",
            "Brave / One",
            "Brave / Two",
            "Edge",
        ];
        assert_eq!(arranged(&found, &file), expected);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn writes_a_missing_file_only_when_there_are_rows() {
        let dir = scratch("missing");
        let file = dir.join("doorman/order.txt");
        assert!(arranged(&[], &file).is_empty());
        assert!(!file.exists());
        let found = [
            "Chrome / Default",
            "Chrome / Private",
            "Chrome / Guest",
            "Safari",
        ];
        assert_eq!(arranged(&found, &file), found);
        let written = fs::read_to_string(&file).unwrap();
        assert_eq!(written, "Chrome / Default\nSafari\n");
        // Profiles found later still come before the windows.
        let later = [
            "Chrome / Me",
            "Chrome / Work",
            "Chrome / Private",
            "Chrome / Guest",
            "Safari",
        ];
        assert_eq!(arranged(&later, &file), later);
        assert_eq!(fs::read_to_string(&file).unwrap(), written);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn leaves_an_unreadable_file_and_the_order_alone() {
        let dir = scratch("unreadable");
        fs::create_dir_all(&dir).unwrap();
        let file = dir.join("order.txt");
        fs::write(&file, b"Safari\n\xff").unwrap();
        let found = ["Chrome / Work", "Safari"];
        assert_eq!(arranged(&found, &file), found);
        assert_eq!(fs::read(&file).unwrap(), b"Safari\n\xff");
        fs::remove_dir_all(dir).unwrap();
    }
}
