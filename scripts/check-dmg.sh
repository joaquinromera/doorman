#!/bin/sh
# Open the disk image bundle-dmg.sh built and check what a user would drag
# out of it: an app whose signature holds, for Apple silicon and Intel.
set -eu
cd "$(dirname "$0")/.."
fail() { echo "$1" >&2; exit 1; }
volume=target/dmg-volume
mkdir -p "$volume"
# A run that was killed leaves its image open there.
hdiutil detach -quiet "$volume" 2>/dev/null || true
hdiutil attach -quiet -nobrowse -readonly -mountpoint "$volume" target/Doorman.dmg ||
    fail "cannot open target/Doorman.dmg; if it is open already, eject it"
trap 'hdiutil detach -quiet "$volume"' EXIT
codesign --verify --strict "$volume/Doorman.app"
archs=$(lipo -archs "$volume/Doorman.app/Contents/MacOS/doorman")
for arch in arm64 x86_64; do
    case " $archs " in *" $arch "*) ;; *) fail "not built for $arch" ;; esac
done
[ "$(readlink "$volume/Applications")" = /Applications ] || fail "no link to Applications"
echo "The disk image holds a signed app for both kinds of Mac"
