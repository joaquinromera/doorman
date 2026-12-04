#!/bin/sh
# Print CHANGELOG.md's section for a version, such as 0.2.0, and fail when
# there is none, so no release goes out without notes.
set -eu
cd "$(dirname "$0")/.."
notes=$(awk -v version="$1" '/^## /{on = ($2 == version); next} on' CHANGELOG.md)
if [ -z "$notes" ]; then
    echo "CHANGELOG.md has nothing for $1" >&2
    exit 1
fi
printf '%s\n' "$notes"
