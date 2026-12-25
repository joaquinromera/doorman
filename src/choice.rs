//! What the picker offers: a browser, maybe in a profile, and how to open a
//! link with it.

use crate::any_case::folded;

/// One row in the picker, such as Chrome in the "Work" profile.
pub struct Choice {
    pub browser: String,
    pub profile: Option<String>,
    /// The browser's .app bundle on macOS, where its icon comes from; its
    /// executable on Linux and Windows.
    pub app: String,
    /// Shown in front of the browser icon when the profile has one.
    pub picture: Option<Picture>,
    pub target: Target,
    /// What tells the row apart from all others from one link to the next,
    /// even when two share a title.
    pub id: String,
}

/// What stands for a profile in its row.
#[derive(Debug, PartialEq)]
pub enum Picture {
    /// An image file, such as the profile's Google account photo.
    Photo(String),
    /// The profile's initial on a circle of this 0xAARRGGBB color, or of a
    /// neutral one.
    Initial(Option<u32>),
    /// An SF Symbol on a circle, as Safari shows its profiles.
    Symbol(String),
}

/// How a choice opens a link.
#[derive(Debug, PartialEq)]
pub enum Target {
    /// Run `program` with `args` followed by the URL.
    Run { program: String, args: Vec<String> },
    /// Run `exported`, the command Flatpak exports for an app, the same way,
    /// or have Flatpak lend the app the file that the URL names.
    #[cfg(target_os = "linux")]
    Flatpak { exported: String, args: Vec<String> },
    /// A new tab in Safari's front window whose name starts with
    /// `window_prefix`, or else a click on the entry `item` of its File > New
    /// Window submenu.
    #[cfg(target_os = "macos")]
    SafariProfile {
        item: String,
        window_prefix: Option<String>,
    },
    /// A new private Safari window.
    #[cfg(target_os = "macos")]
    SafariPrivate,
}

impl Choice {
    /// The big line of the row: the profile, or the browser without one.
    pub fn title(&self) -> &str {
        self.profile.as_deref().unwrap_or(&self.browser)
    }

    /// The small line under the title: the browser, when a profile is shown.
    pub fn subtitle(&self) -> &str {
        self.profile.as_ref().map_or("", |_| &self.browser)
    }

    /// All of its names: "Chrome Work", or "Safari" without a profile.
    pub fn name(&self) -> String {
        let subtitle = self.subtitle();
        let name = [subtitle, self.title()].join(" ");
        name.trim_start().into()
    }

    /// Whether every word typed appears in the browser or profile name, in
    /// any case.
    pub fn matches(&self, query: &str) -> bool {
        let haystack = folded(&format!("{} {}", self.browser, self.title()));
        let query = folded(query);
        query.split_whitespace().all(|word| haystack.contains(word))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chrome(profile: Option<&str>) -> Choice {
        let (browser, app) = ("Chrome".into(), "/Applications/Google Chrome.app".into());
        let profile = profile.map(String::from);
        Choice {
            browser,
            profile,
            app,
            picture: None,
            target: Target::Run {
                program: "browser".into(),
                args: vec![],
            },
            id: "Chrome".into(),
        }
    }

    #[test]
    fn titles_by_profile_and_falls_back_to_the_browser() {
        let (work, plain) = (chrome(Some("Work")), chrome(None));
        assert_eq!((work.title(), work.subtitle()), ("Work", "Chrome"));
        assert_eq!((plain.title(), plain.subtitle()), ("Chrome", ""));
        assert_eq!([work.name(), plain.name()], ["Chrome Work", "Chrome"]);
    }

    #[test]
    fn matches_every_typed_word_in_any_order_and_case() {
        let work = chrome(Some("Acme Work"));
        assert!(work.matches(""));
        assert!(work.matches("work CHR"));
        assert!(!work.matches("safari"));
    }

    /// What holds for any row and anything typed in the search field.
    mod properties {
        use super::*;
        use crate::any_case::tests::names;
        use proptest::prelude::*;

        proptest! {
            #[test]
            fn finds_a_row_by_its_title_typed_in_any_case(title in names()) {
                let row = chrome(Some(&title));
                prop_assert!(row.matches(&title.to_uppercase()), "in capitals");
                prop_assert!(row.matches(&title.to_lowercase()), "in small letters");
            }

            /// Three letters, so that titles and words often share some.
            #[test]
            fn typing_more_never_shows_more_rows(
                title in "[a-c ]{0,8}",
                typed in "[a-c ]{0,4}",
                gap in prop::sample::select(vec!["", " "]),
                more in "[a-c]{1,2}",
            ) {
                let row = chrome(Some(&title));
                let longer = format!("{typed}{gap}{more}");
                prop_assert!(!row.matches(&longer) || row.matches(&typed), "{longer:?}");
            }
        }
    }
}
