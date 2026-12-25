#!/bin/sh
# Print how many CPU instructions each step in examples/instructions.rs
# takes, one line per step, as Linux,step,instructions,compiler. Given a
# revision, such as v0.3.0, it counts that code instead. Needs valgrind, so
# Linux. The compiler's version is there because a new one moves the counts
# with no change in the code.
# callgrind_annotate shows where the instructions of a step go, from the
# files this leaves in target/callgrind/.
set -eu
cd "$(dirname "$0")/.."
if [ $# -gt 0 ]; then
    tree=$(scripts/tree-of.sh "$1")
    cd "$tree"
    # A target folder of its own: cargo mixes up two copies sharing one.
    export CARGO_TARGET_DIR="$tree/target"
fi
# Built as one piece. Split into several, as by default, the counts move a
# percent or two with where the compiler splits, for the same work.
export CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1
compiler=$(rustc --version | cut -d' ' -f2)
cargo build --locked --release --example instructions >&2
program="${CARGO_TARGET_DIR:-target}/release/examples/instructions"
mkdir -p target/callgrind
"$program" | while read -r step; do
    out="target/callgrind/$step"
    valgrind --quiet --tool=callgrind --toggle-collect=doorman_counted_step \
        --callgrind-out-file="$out" "$program" "$step" >&2
    count=$(sed -n 's/^totals: //p' "$out")
    # Nothing is counted when Callgrind does not find the function.
    [ "${count:-0}" -gt 0 ] || { echo "nothing was counted" >&2; exit 1; }
    echo "Linux,$step,$count,$compiler"
done
