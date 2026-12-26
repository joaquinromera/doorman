//! Latency budgets: a link has to show the picker at once, so steps on that
//! path fail the build when they get slow. Discovery runs on this machine's
//! real browsers; the whole click-to-panel time is scripts/bench-launch.py's
//! job.

#[path = "steps/rules.rs"]
mod rules;
mod scratch;

use doorman::all_choices;
use scratch::Scratch;
use std::{
    env,
    process::Command,
    time::{Duration, Instant},
};

/// Discovery runs while AppKit starts up, about 60 ms; staying well under
/// that keeps it off the critical path.
const DISCOVERY_BUDGET: Duration = Duration::from_millis(30);
/// A rule is looked for when each link arrives, before its browser or the
/// panel, so it has to cost next to nothing.
const RULES_BUDGET: Duration = Duration::from_millis(5);

/// How many new processes time their first search. Now and then a machine on
/// CI holds one up for longer than the budget; it would have to hold up most.
const FIRST_SEARCHES: usize = 9;
/// What the time of a first search follows in the output of its process.
const FIRST_SEARCH_TOOK: &str = "first search took, in ns: ";

#[test]
fn discovery_finishes_within_its_budget() {
    // A link mostly finds Doorman closed, so the first search has to be quick
    // too, and it is the one that first asks other programs anything.
    let first: Vec<_> = (0..FIRST_SEARCHES)
        .map(|_| first_search_of_a_new_process())
        .collect();
    println!("discovery at first: {first:?}");
    let at_first = median(first);
    assert!(
        at_first < DISCOVERY_BUDGET,
        "discovery took {at_first:?} at first, budget {DISCOVERY_BUDGET:?}"
    );
    let median = median_of(15, || drop(all_choices()));
    println!("discovery median: {median:?}");
    assert!(
        median < DISCOVERY_BUDGET,
        "discovery took {median:?}, budget {DISCOVERY_BUDGET:?}"
    );
}

/// Only the first search of a process is a first search, so this program is
/// started again for each, to run `time_the_first_search` alone.
fn first_search_of_a_new_process() -> Duration {
    let output = Command::new(env::current_exe().unwrap())
        .args([
            "--exact",
            "time_the_first_search",
            "--ignored",
            "--nocapture",
        ])
        .output()
        .unwrap();
    let printed = String::from_utf8_lossy(&output.stdout);
    let took = printed
        .split_once(FIRST_SEARCH_TOOK)
        .and_then(|(_, rest)| rest.lines().next()?.parse().ok());
    Duration::from_nanos(took.unwrap_or_else(|| panic!("no search was timed: {output:?}")))
}

#[test]
#[ignore = "discovery_finishes_within_its_budget runs it, in new processes"]
fn time_the_first_search() {
    let took = time(&mut || drop(all_choices()));
    println!("{FIRST_SEARCH_TOOK}{}", took.as_nanos());
}

/// The step tests/allocations.rs counts, on the same made-up rules, more
/// than anyone writes. A file the parser refused would be looked through in
/// no time and pass here; there it fails, for asking for too little.
#[test]
fn looking_for_a_rule_finishes_within_its_budget() {
    let scratch = Scratch::new("latency-rules");
    let file = rules::write_rules(&scratch);
    let row = rules::row_the_rules_name();
    let median = median_of(15, || rules::look_for_a_rule(&file, &row));
    println!("rule lookup median: {median:?}");
    assert!(
        median < RULES_BUDGET,
        "{} took {median:?}, budget {RULES_BUDGET:?}",
        rules::RULES
    );
}

fn median_of(runs: usize, mut step: impl FnMut()) -> Duration {
    median((0..runs).map(|_| time(&mut step)).collect())
}

fn median(mut times: Vec<Duration>) -> Duration {
    times.sort();
    times[times.len() / 2]
}

fn time(step: &mut impl FnMut()) -> Duration {
    let started = Instant::now();
    step();
    started.elapsed()
}
