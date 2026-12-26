#!/bin/sh
# Build target/doorman-windows-x86_64-setup.exe, the installer for Windows.
# Runs there, under Git Bash, with Inno Setup 6 installed.
set -eu
cd "$(dirname "$0")/.."
cargo build --release
version=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml)
for folder in "/c/Program Files (x86)" "$(cygpath "$LOCALAPPDATA")/Programs"; do
    iscc="$folder/Inno Setup 6/ISCC.exe"
    [ ! -x "$iscc" ] || break
done
[ -x "$iscc" ] || { echo "Inno Setup 6 is not installed" >&2; exit 1; }
# Git Bash would take what starts with a slash for a path.
MSYS2_ARG_CONV_EXCL='*' "$iscc" /Qp "/DVersion=$version" windows/doorman.iss
echo target/doorman-windows-x86_64-setup.exe
