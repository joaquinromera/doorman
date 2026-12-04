//! The command line the Safari script calls Doorman back with: a flag and
//! the menu item it is about, empty when the flag needs none.

use crate::safari_click;

pub const CLICK_PROFILE: &str = "--click-safari-profile";
pub const CLICK_PRIVATE: &str = "--click-safari-private";
pub const IS_FRONT_PRIVATE: &str = "--is-safari-front-private";

type Action = fn(&str) -> bool;

/// Does what `args` ask of Safari and says whether it worked; None when they
/// are not such a request.
pub fn run_request(args: &[String]) -> Option<bool> {
    let [flag, item] = args else {
        return None;
    };
    action(flag).map(|act| act(item))
}

fn action(flag: &str) -> Option<Action> {
    match flag {
        CLICK_PROFILE => Some(safari_click::click_profile),
        CLICK_PRIVATE => Some(safari_click::click_private),
        IS_FRONT_PRIVATE => Some(safari_click::print_whether_front_is_private),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // No request is run here: that would click in the real Safari.
    #[test]
    fn knows_each_flag_the_script_sends() {
        for flag in [CLICK_PROFILE, CLICK_PRIVATE, IS_FRONT_PRIVATE] {
            assert!(action(flag).is_some(), "{flag}");
        }
    }

    #[test]
    fn leaves_links_and_other_arguments_alone() {
        let run = |args: &[&str]| run_request(&args.iter().map(|&a| a.into()).collect::<Vec<_>>());
        assert_eq!(run(&[]), None);
        assert_eq!(run(&["https://x.y"]), None);
        assert_eq!(run(&["https://x.y", "https://x.z"]), None);
        assert_eq!(run(&[CLICK_PROFILE]), None);
    }
}
