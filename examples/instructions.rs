//! One step before the panel, for scripts/count-instructions.sh to count
//! under Callgrind. Given a step's name it runs that step; without one it
//! prints the names.
//!
//! An example and not a benchmark, as cargo finds examples by itself: a
//! benchmark with a main of its own needs a line in Cargo.toml, which the
//! releases before this file lack.

#[path = "../tests/chrome/mod.rs"]
mod chrome;
#[path = "../tests/scratch/mod.rs"]
mod scratch;
#[path = "../tests/steps/mod.rs"]
mod steps;

use scratch::Scratch;
use std::env;

/// Callgrind counts from here until it returns, found by its plain name, so
/// what prepares the files is left out.
#[unsafe(no_mangle)]
#[inline(never)]
fn doorman_counted_step(step: &dyn Fn()) {
    step();
}

fn main() {
    let scratch = Scratch::new("instructions");
    match env::args().nth(1).as_deref() {
        None => println!("{}\n{}", steps::PROFILES, steps::RULES),
        Some(steps::PROFILES) => {
            steps::install_profiles(&scratch);
            doorman_counted_step(&|| steps::find_the_profiles(&scratch));
        }
        Some(steps::RULES) => {
            let file = steps::write_rules(&scratch);
            let row = steps::row_the_rules_name();
            doorman_counted_step(&|| steps::look_for_a_rule(&file, &row));
        }
        Some(other) => panic!("no step is called {other}"),
    }
}
