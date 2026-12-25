#!/bin/sh
# Open the disk image bundle-dmg.sh built and check what a user would drag
# out of it: an app whose signature holds, for Apple silicon and Intel.
set -eu
cd "$(dirname "$0")/.."
volume=$(mktemp -d)
hdiutil attach -quiet -nobrowse -readonly -mountpoint "$volume" target/Doorman.dmg
trap 'hdiutil detach -quiet "$volume"' EXIT
codesign --verify --strict "$volume/Doorman.app"
archs=$(lipo -archs "$volume/Doorman.app/Contents/MacOS/doorman")
for arch in arm64 x86_64; do
    case " $archs " in *" $arch "*) ;; *) echo "not built for $arch" >&2; exit 1 ;; esac
done
[ "$(readlink "$volume/Applications")" = /Applications ]
echo "The disk image holds a signed app for both kinds of Mac"
