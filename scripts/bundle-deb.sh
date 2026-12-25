#!/bin/sh
# Build target/doorman-linux-<machine>.deb, for Debian, Ubuntu and what
# derives from them. Runs on one of those, with dpkg-dev installed.
set -eu
# dpkg-deb refuses the folders a stricter umask makes.
umask 022
cd "$(dirname "$0")/.."
cargo build --release
id=io.github.joaquinromera.Doorman
root=target/deb/root
install -D -m 755 target/release/doorman "$root/usr/bin/doorman"
install -D -m 644 "linux/$id.svg" "$root/usr/share/icons/hicolor/scalable/apps/$id.svg"
install -D -m 644 LICENSE "$root/usr/share/doc/doorman/copyright"
mkdir -p "$root/usr/share/applications" "$root/DEBIAN"
sed "s|@BIN@|/usr/bin/doorman|" "linux/$id.desktop" >"$root/usr/share/applications/$id.desktop"
# dpkg-shlibdeps names the packages of the libraries the binary links to. It
# only runs next to a debian/control, whose contents it has no use for here.
mkdir -p target/deb/debian
printf 'Source: doorman\n\nPackage: doorman\nArchitecture: any\n' >target/deb/debian/control
depends=$(cd target/deb && dpkg-shlibdeps -O root/usr/bin/doorman | sed -n 's/^shlibs:Depends=//p')
if [ -z "$depends" ]; then echo "found no libraries to depend on" >&2; exit 1; fi
# With ~ dpkg sorts 0.4.0~rc.1 before 0.4.0; with - it would come after.
version=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | sed 's/-/~/')
# desktop-file-utils is what lists Doorman among the apps for links.
cat >"$root/DEBIAN/control" <<END
Package: doorman
Version: $version
Architecture: $(dpkg --print-architecture)
Maintainer: Joaquin Romera <joaquinromera@users.noreply.github.com>
Depends: $depends, desktop-file-utils
Section: web
Priority: optional
Homepage: https://github.com/joaquinromera/doorman
Description: Pick the browser and profile for every link you open
 Set as the default browser, it asks where to open each link: which browser,
 and which of its profiles.
END
deb="target/doorman-linux-$(uname -m).deb"
dpkg-deb --root-owner-group --build "$root" "$deb"
