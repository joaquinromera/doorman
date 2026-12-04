//! The order the user dragged the rows into, saved with one row per line.

use crate::choice::Choice;
use std::{fs, io, path::Path};

/// Sort `choices` as `file` lists them. Rows it does not list, such as new
/// profiles, come last in the order found, so ⌘1 to ⌘9 stay put.
// shortcut: a renamed profile counts as new, and a row missing when the order
// is saved loses its place; give rows stable ids if that bites.
pub fn arrange(choices: &mut [Choice], file: &Path) {
    let Ok(text) = fs::read_to_string(file) else {
        return;
    };
    let lines: Vec<_> = text.lines().collect();
    let place = |c: &Choice| lines.iter().position(|&line| line == name(c));
    // A stable sort, so the unlisted keep the order found.
    choices.sort_by_key(|c| place(c).unwrap_or(usize::MAX));
}

/// Put the choice at `from` where the one at `to` is, shifting those between.
pub fn move_choice(choices: &mut [Choice], from: usize, to: usize) {
    if from < to {
        choices[from..=to].rotate_left(1);
    } else {
        choices[to..=from].rotate_right(1);
    }
}

/// Save the order of `choices` in `file`.
pub fn save(choices: &[Choice], file: &Path) -> io::Result<()> {
    let lines: String = choices.iter().map(|c| name(c) + "\n").collect();
    file.parent().map_or(Ok(()), fs::create_dir_all)?;
    fs::write(file, lines)
}

/// What tells a row apart from the others between links.
fn name(choice: &Choice) -> String {
    match &choice.profile {
        Some(profile) => format!("{} / {profile}", choice.browser),
        None => choice.browser.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::choice::Target;

    fn choices(titles: &[&str]) -> Vec<Choice> {
        let choice = |title: &&str| Choice {
            browser: "Chrome".into(),
            profile: Some((*title).into()),
            app: String::new(),
            picture: None,
            target: Target::Run {
                program: "browser".into(),
                args: vec![],
            },
        };
        titles.iter().map(choice).collect()
    }

    fn titles(choices: &[Choice]) -> String {
        choices.iter().map(Choice::title).collect()
    }

    #[test]
    fn moves_a_row_up_or_down() {
        let mut rows = choices(&["A", "B", "C", "D"]);
        move_choice(&mut rows, 0, 2);
        assert_eq!(titles(&rows), "BCAD");
        move_choice(&mut rows, 3, 0);
        assert_eq!(titles(&rows), "DBCA");
        move_choice(&mut rows, 1, 1);
        assert_eq!(titles(&rows), "DBCA");
    }

    #[test]
    fn keeps_the_saved_order_and_puts_new_rows_last() {
        let dir = std::env::temp_dir().join(format!("doorman-order-{}", std::process::id()));
        let file = dir.join("doorman/order.txt");
        let mut found = choices(&["A", "B"]);
        arrange(&mut found, &file);
        assert_eq!(titles(&found), "AB");
        assert!(!file.exists());
        save(&choices(&["C", "A"]), &file).unwrap();
        let mut found = choices(&["New", "A", "B", "C"]);
        arrange(&mut found, &file);
        assert_eq!(titles(&found), "CANewB");
        // A row without a profile goes by its browser.
        found[3].profile = None;
        save(&found, &file).unwrap();
        assert!(fs::read_to_string(&file).unwrap().ends_with("\nChrome\n"));
        fs::remove_dir_all(dir).unwrap();
    }
}
