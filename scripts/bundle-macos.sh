#!/bin/sh
# Build target/Doorman.app, signed with the identity from
# create-signing-cert.sh if it exists, so macOS keeps its permissions across
# rebuilds, or ad hoc otherwise. For this Mac, or for each Rust target given,
# such as aarch64-apple-darwin x86_64-apple-darwin, in one app.
set -eu
cd "$(dirname "$0")/.."
app=target/Doorman.app
mkdir -p "$app/Contents/MacOS"
cp macos/Info.plist "$app/Contents/Info.plist"
if [ $# = 0 ]; then
    cargo build --release
    cp target/release/doorman "$app/Contents/MacOS/doorman"
else
    # One build for all, so they compile side by side.
    cargo build --release $(printf -- '--target %s ' "$@")
    lipo -create $(printf 'target/%s/release/doorman ' "$@") -output "$app/Contents/MacOS/doorman"
fi
identity="Doorman Local Signing"
security find-identity -v -p codesigning | grep -q "\"$identity\"" || identity=-
codesign --force --sign "$identity" "$app"
echo "$app"
