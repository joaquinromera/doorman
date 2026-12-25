#!/usr/bin/env -S python3 -I
"""Compare counts with those of the last release, and fail when a step takes
too much more than it did: over 5% more requests for memory or bytes, or over
2% more instructions. Also when the release has no count for a step, unless
the step is new since then.

Usage: scripts/compare-counts.py KIND RELEASE BEFORE.csv NOW.csv
KIND is allocations or instructions, and both files are lines of
scripts/count-KIND.sh, counted with the same compiler. RELEASE, such as
v0.3.0, says which lines of tests/counts-accepted.csv apply. Prints a
Markdown table.

The release stays put while changes are merged, so small rises add up until
they show. Against the latest main each would pass on its own.
"""
import csv
import sys
from pathlib import Path

ACCEPTED = Path(__file__).parent.parent / "tests/counts-accepted.csv"
# What each kind counts, and how many percent more is let through.
KINDS = {"allocations": (["times", "bytes"], 5), "instructions": (["instructions"], 2)}


def main():
    kind, release, before_file, now_file = sys.argv[1:]
    units, margin = KINDS[kind]
    (before, built_before), (now, built_now) = counts(before_file), counts(now_file)
    if not now:
        sys.exit("nothing was counted")
    if not built_alike(built_before, built_now):
        sys.exit(f"{release} was counted with another compiler: count both again")
    accepted = accepted_since(release, units, ACCEPTED)
    new = new_since(release, ACCEPTED)
    print(f"| System | Step | {release} | Now | |\n|---|---|---|---|---|")
    verdicts = set()
    for key, count in now.items():
        step = key[1]
        verdict = judge(before.get(key), count, accepted.get(step), margin, step in new)
        print(row(key, before.get(key), count, units, verdict))
        verdicts.add(verdict)
    if failures := why_it_fails(verdicts, release, margin):
        sys.exit("\n".join([*failures, "See Counts in TESTING.md"]))


def why_it_fails(verdicts, release, margin):
    """A line for each kind of verdict that fails the comparison.

    >>> why_it_fails({OK, NEW}, "v0.3.0", 5)
    []
    >>> why_it_fails({OK, TOO_MUCH}, "v0.3.0", 5)
    ['Over 5% more than v0.3.0']
    >>> why_it_fails({NOT_COMPARED}, "v0.3.0", 5)
    ['No count from v0.3.0 to compare with: the count job says why']
    """
    reasons = {
        TOO_MUCH: f"Over {margin}% more than {release}",
        NOT_COMPARED: f"No count from {release} to compare with: the count job says why",
    }
    return [reason for verdict, reason in reasons.items() if verdict in verdicts]


def counts(file):
    """The numbers counted for each (system, step), and the compiler each
    system counted them with."""
    numbers, compilers = {}, {}
    with open(file, newline="") as lines:
        for system, step, *found, compiler in csv.reader(lines):
            numbers[system, step] = [int(n) for n in found]
            compilers[system] = compiler
    return numbers, compilers


def built_alike(before, now):
    """Whether each system counted the release with the compiler it counts
    with now. Another compiler arranges the same code differently, which
    would be read as a change in the code.

    >>> built_alike({"Linux": "1.99.1"}, {"Linux": "1.99.1", "macOS": "1.99.1"})
    True
    >>> built_alike({"Linux": "1.98.0"}, {"Linux": "1.99.1"})
    False
    >>> built_alike({}, {"Linux": "1.99.1"})
    True
    """
    return before.items() <= now.items()


def accepted_since(release, units, file):
    """How much more of each unit is let through on purpose, for each step."""
    total = {}
    with open(file, newline="") as lines:
        for line in csv.DictReader(lines):
            if line["since"] == release:
                so_far = total.get(line["step"], [0] * len(units))
                more = [int(line[unit] or 0) for unit in units]
                total[line["step"]] = [a + b for a, b in zip(so_far, more)]
    return total


def new_since(release, file):
    """The steps the release cannot do: those with a line for it that has no
    numbers at all. It may still have a count for one, of doing nothing."""
    units = [unit for kind, _ in KINDS.values() for unit in kind]
    with open(file, newline="") as lines:
        return {
            line["step"]
            for line in csv.DictReader(lines)
            if line["since"] == release and not any(line[unit] for unit in units)
        }


OK = "ok"
NEW = "new"
TOO_MUCH = "**too much**"
NOT_COMPARED = "**not compared**"


def judge(before, now, accepted, margin, is_new=False):
    """What to say of a step: whether any of its numbers rose over `margin`
    percent past `before` and what was accepted.

    >>> judge([100, 1000], [105, 1050], None, 5)
    'ok'
    >>> judge([100, 1000], [106, 1000], None, 5)
    '**too much**'
    >>> judge([100, 1000], [100, 1051], None, 5)
    '**too much**'
    >>> judge([100, 1000], [126, 1000], [20, 0], 5)
    'ok'
    >>> judge([100, 1000], [127, 1000], [20, 0], 5)
    '**too much**'
    >>> judge([1000], [1021], None, 2)
    '**too much**'
    >>> judge(None, [1000], None, 2)
    '**not compared**'
    >>> judge(None, [1000], None, 2, is_new=True)
    'new'
    >>> judge([3], [1000], None, 2, is_new=True)
    'new'
    """
    if is_new:
        return NEW
    if before is None:
        return NOT_COMPARED
    # In whole numbers, where 5% over 100 is 105 and not a hair more.
    expected = [b + a for b, a in zip(before, accepted or [0] * len(before))]
    rose = any(n * 100 > e * (100 + margin) for n, e in zip(now, expected))
    return TOO_MUCH if rose else OK


def row(key, before, now, units, verdict):
    cells = [*key, shown(before, units), shown(now, units), verdict]
    return f"| {' | '.join(cells)} |"


def shown(count, units):
    if count is None:
        return "–"
    return ", ".join(f"{number:,} {unit}" for number, unit in zip(count, units))


if __name__ == "__main__":
    main()
