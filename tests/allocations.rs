//! Allocation budgets: how often, and for how much, the steps on the
//! click-to-panel path ask for memory. The same code asks the same on every
//! run, however busy the machine, so a step that starts to do more work
//! fails here long before tests/latency.rs could tell it from noise.

mod chrome;
mod counting;
mod scratch;
mod steps;

use counting::{Asked, asked_by};
use scratch::Scratch;
use std::{fmt, hint::black_box, ops::RangeInclusive};

/// How often a step may ask for memory, and for how much. More is a step
/// that does too much; less is one that no longer does its work.
struct Budget {
    times: RangeInclusive<usize>,
    bytes: RangeInclusive<usize>,
}

// What the steps took on macOS on 2026-12-23: 1,513 times for 125,221 bytes,
// and 760 for 86,258. Linux and Windows take that for the rules, give or
// take a request, and up to an eighth less to find the profiles.
//
// The most is about a fifth over that: room for a longer path to the scratch
// folder or a new standard library, not for more work per item. The least is
// about a tenth under what the lowest of the three systems takes. A step
// that asks for less no longer does its work, as when the parser refuses the
// made-up rules and 709 requests are left, or it was made cheaper and its
// budget has to follow.
static RULES_BUDGET: Budget = Budget {
    times: 1_350..=1_800,
    bytes: 112_000..=150_000,
};
static PROFILES_BUDGET: Budget = Budget {
    times: 600..=920,
    bytes: 55_000..=104_000,
};

/// Every step is counted before any count is printed or judged, so the lines
/// scripts/count-allocations.sh reads come out whole or not at all: a step
/// that fails its own check leaves none, and a count past its budget is
/// still printed.
#[test]
fn each_step_stays_within_its_budget() {
    let counted = [
        (steps::RULES, asked_for_a_rule(), &RULES_BUDGET),
        (steps::PROFILES, asked_for_the_profiles(), &PROFILES_BUDGET),
    ];
    for (step, asked, _) in counted {
        println!("{step}: {asked}");
    }
    for (step, asked, budget) in counted {
        assert_within(budget, asked, step);
    }
}

fn asked_for_a_rule() -> Asked {
    let scratch = Scratch::new("allocations-rules");
    let file = steps::write_rules(&scratch);
    let row = steps::row_the_rules_name();
    asked_by(|| steps::look_for_a_rule(&file, &row))
}

fn asked_for_the_profiles() -> Asked {
    let scratch = Scratch::new("allocations-profiles");
    steps::install_profiles(&scratch);
    asked_by(|| steps::find_the_profiles(&scratch))
}

/// A counter that missed some would keep every budget.
#[test]
fn counts_each_time_memory_is_asked_for() {
    let resize = || {
        let mut bytes: Vec<u8> = black_box(Vec::with_capacity(100));
        bytes.reserve_exact(300);
        bytes.shrink_to(10);
        drop(black_box(bytes));
        drop(black_box(vec![0u8; 50]));
    };
    let expected = Asked {
        times: 4,
        bytes: 100 + 300 + 10 + 50,
    };
    assert_eq!(asked_by(resize), expected);
}

/// A request the system refuses is counted too, and three of the largest
/// there is add up to more than a count can hold. The sum wraps: a panic
/// inside the allocator is not allowed.
#[test]
fn keeps_counting_when_the_bytes_no_longer_add_up() {
    let ask_for_too_much = || {
        for _ in 0..3 {
            let refused = Vec::<u8>::new().try_reserve_exact(isize::MAX as usize);
            assert!(black_box(refused).is_err());
        }
    };
    assert_eq!(asked_by(ask_for_too_much).times, 3);
}

fn assert_within(budget: &Budget, asked: Asked, step: &str) {
    let Budget { times, bytes } = budget;
    assert!(
        asked.times <= *times.end() && asked.bytes <= *bytes.end(),
        "{step} took {asked}, over its budget of {budget}"
    );
    assert!(
        asked.times >= *times.start() && asked.bytes >= *bytes.start(),
        "{step} took {asked}, under its budget of {budget}: it no longer does \
         its work, or it got cheaper and the budget has to follow"
    );
}

impl fmt::Display for Budget {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let (times, bytes) = (&self.times, &self.bytes);
        write!(f, "{} to {} times, ", times.start(), times.end())?;
        write!(f, "{} to {} bytes", bytes.start(), bytes.end())
    }
}
