#!/bin/sh
# Build target/Doorman.app, signed with the identity from
# create-signing-cert.sh if it exists, so macOS keeps its permissions across
# rebuilds, or ad hoc otherwise.
set -eu
cd "$(dirname "$0")/.."
cargo build --release
app=target/Doorman.app
mkdir -p "$app/Contents/MacOS"
cp macos/Info.plist "$app/Contents/Info.plist"
cp target/release/doorman "$app/Contents/MacOS/doorman"
identity="Doorman Local Signing"
security find-identity -v -p codesigning | grep -q "\"$identity\"" || identity=-
codesign --force --sign "$identity" "$app"
echo "$app"
