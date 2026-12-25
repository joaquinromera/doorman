//! The steps before the panel that are counted, each on made-up files of a
//! fixed size, so every machine does the same work. A file each, so a test
//! that needs one step does not have to build the other.

mod profiles;
mod rules;

pub use profiles::{PROFILES, find_the_profiles, install_profiles};
pub use rules::{RULES, look_for_a_rule, row_the_rules_name, write_rules};
