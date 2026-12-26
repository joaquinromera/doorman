//! The browsers the macOS or Windows app just gave a link to. Each is about to come
//! forward, which takes the keyboard from a picker already up for the next
//! link.

use std::{
    path::Path,
    time::{Duration, Instant},
};

/// How long after it was given a link a browser may still come forward for the
/// first time: one that was closed has to start.
const TIME_TO_COME: Duration = Duration::from_secs(10);

/// How long it may go on doing so once it came and its launcher ended.
const TIME_TO_SETTLE: Duration = Duration::from_secs(1);

#[derive(Default)]
pub struct Launched(Vec<Launch>);

struct Launch {
    /// The place of the link in the order they arrived.
    link: usize,
    /// The browser's .app bundle, or on Windows its program.
    app: String,
    given: Instant,
    came: Option<Instant>,
    /// When the program that hands the link over ended.
    ended: Option<Instant>,
}

impl Launched {
    /// A program was started at `now` to give `link` to `app`.
    pub fn add(&mut self, link: usize, app: &str, now: Instant) {
        self.0.retain(|launch| launch.link != link);
        self.0.push(Launch {
            link,
            app: app.into(),
            given: now,
            came: None,
            ended: None,
        });
    }

    /// The program started for `link` ended at `now`.
    pub fn ended(&mut self, link: usize, now: Instant) {
        let of_link = self.0.iter_mut().find(|launch| launch.link == link);
        of_link.into_iter().for_each(|it| it.ended = Some(now));
    }

    /// Whether `app`, in front at `now`, came forward for a link. If not, the
    /// user went there.
    pub fn explains(&mut self, app: &str, now: Instant) -> bool {
        let of_app = self.0.iter_mut().filter(|it| is_same_app(&it.app, app));
        // All of them, not up to the first: each notes that the app came.
        let explaining = of_app.filter_map(|it| it.explains(now).then_some(()));
        explaining.count() > 0
    }
}

impl Launch {
    /// While the launcher runs the browser may come any number of times: the
    /// script for a Safari that was closed brings it forward twice, seconds
    /// apart.
    fn explains(&mut self, now: Instant) -> bool {
        let Some(ended) = self.ended else {
            self.came.get_or_insert(now);
            return true;
        };
        let in_time = now - self.given <= TIME_TO_COME;
        self.came = self.came.or(in_time.then_some(now));
        let settles = |came: Instant| now - came.max(ended) <= TIME_TO_SETTLE;
        self.came.is_some_and(settles)
    }
}

/// By file name: the system gives Safari another folder than /Applications.
fn is_same_app(one: &str, other: &str) -> bool {
    Path::new(one).file_name() == Path::new(other).file_name()
}

#[cfg(test)]
mod tests {
    use super::*;

    const CHROME: &str = "/Applications/Google Chrome.app";

    /// Whether Chrome, given a link at 0 by a program that ended at `ended`,
    /// explains being in front at each of `seen`, in milliseconds.
    fn explained<const N: usize>(ended: u64, seen: [u64; N]) -> [bool; N] {
        let (mut launched, zero) = (Launched::default(), Instant::now());
        let at = |ms| zero + Duration::from_millis(ms);
        launched.add(0, CHROME, zero);
        seen.map(|ms| {
            if ms >= ended {
                launched.ended(0, at(ended));
            }
            launched.explains(CHROME, at(ms))
        })
    }

    #[test]
    fn a_browser_may_first_come_up_to_ten_seconds_after_its_link() {
        assert_eq!(explained(50, [10_000]), [true]);
        assert_eq!(explained(50, [10_001]), [false]);
    }

    #[test]
    fn once_it_came_it_does_so_for_one_second_more() {
        // Counted from the first time: those between do not prolong it.
        let seen = [2000, 2500, 3000, 3001];
        assert_eq!(explained(50, seen), [true, true, true, false]);
    }

    #[test]
    fn it_may_come_again_until_a_second_after_its_launcher_ended() {
        let seen = [500, 12_000, 14_000, 14_001];
        assert_eq!(explained(13_000, seen), [true, true, true, false]);
    }

    #[test]
    fn each_link_lets_its_browser_come() {
        let (mut launched, zero) = (Launched::default(), Instant::now());
        let at = |seconds| zero + Duration::from_secs(seconds);
        launched.add(0, CHROME, zero);
        launched.add(1, CHROME, zero);
        launched.ended(0, zero);
        assert!(launched.explains(CHROME, at(5)), "the second one runs");
        launched.ended(1, at(5));
        assert!(!launched.explains(CHROME, at(7)), "both have settled");
        launched.add(0, CHROME, at(7));
        assert!(launched.explains(CHROME, at(8)), "the first, given again");
    }

    #[test]
    fn follows_the_last_browser_each_link_was_given_to() {
        const BRAVE: &str = "/Applications/Brave Browser.app";
        let (mut launched, now) = (Launched::default(), Instant::now());
        launched.add(0, CHROME, now);
        launched.add(1, BRAVE, now);
        assert!(
            [CHROME, BRAVE]
                .iter()
                .all(|app| launched.explains(app, now))
        );
        launched.add(0, BRAVE, now);
        assert!(!launched.explains(CHROME, now));
    }

    #[test]
    fn an_app_given_no_link_is_where_the_user_went() {
        let (mut launched, now) = (Launched::default(), Instant::now());
        launched.add(0, CHROME, now);
        assert!(!launched.explains("/Applications/Notes.app", now));
    }

    #[test]
    fn knows_an_app_by_its_name_wherever_it_is() {
        let (mut launched, now) = (Launched::default(), Instant::now());
        launched.add(0, "/Applications/Safari.app", now);
        let moved = "/System/Cryptexes/App/System/Applications/Safari.app";
        assert!(launched.explains(moved, now));
    }
}
