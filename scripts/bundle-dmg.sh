#!/bin/sh
# Build target/Doorman.dmg: Doorman for Apple silicon and Intel, next to a
# link to Applications to drag it to. Needs both Rust targets, which
# `rustup target add` installs.
set -eu
cd "$(dirname "$0")/.."
scripts/bundle-macos.sh aarch64-apple-darwin x86_64-apple-darwin
mkdir -p target/dmg
ditto target/Doorman.app target/dmg/Doorman.app
ln -sfn /Applications target/dmg/Applications
hdiutil create -quiet -ov -format UDZO -volname Doorman -srcfolder target/dmg target/Doorman.dmg
echo target/Doorman.dmg
