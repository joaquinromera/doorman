# Doorman

[![CI](https://github.com/joaquinromera/doorman/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/joaquinromera/doorman/actions/workflows/ci.yml?query=branch%3Amain)
[![Audit](https://github.com/joaquinromera/doorman/actions/workflows/audit.yml/badge.svg?branch=main)](https://github.com/joaquinromera/doorman/actions/workflows/audit.yml?query=branch%3Amain)
[![Release](https://img.shields.io/github/v/release/joaquinromera/doorman)](https://github.com/joaquinromera/doorman/releases/latest)
[![License](https://img.shields.io/github/license/joaquinromera/doorman)](LICENSE)

Set it as your default browser and every link you click asks where to open:
which browser, and which profile, Safari profiles included.

A Spotlight-like panel pops up. Type to filter, move with the arrow keys,
open with Return or a click. With ⌘ (Ctrl on Linux and Windows), 1 to 9 open
a row by its position and 0 opens the tenth. Escape opens nothing, and so
does a click elsewhere on macOS. Drag a row by its handle to reorder; the
order is remembered. At most ten rows show, and the rest scroll.

macOS 26 or later, Linux with GTK 4.12 or later, or Windows 11, where the
picker has no dark mode yet and screen readers cannot read it. What is left
to do is in [ROADMAP.md](ROADMAP.md).

## What it finds

- Chrome, Brave, Edge, Vivaldi and Chromium: a row per profile, with its
  picture, plus a Private and a Guest row.
- On macOS, Safari: a row per profile, or plain Safari without profiles,
  plus a Private row.

How each is found and opened, and Safari's limits, are in
[docs/browsers.md](docs/browsers.md).

## Rules

A rule opens matching links without showing the panel, by text in the link,
day and time or, on macOS, the app the link came from:

```json
[{ "url": "github.com", "browser": "Chrome", "profile": "Work" }]
```

Where to write them, and every key, are in [docs/rules.md](docs/rules.md).

## Install

- [macOS](docs/install-macos.md): a `.dmg` or from source, and the
  permissions each feature needs.
- [Linux](docs/install-linux.md): a `.deb`, a prebuilt x86_64 build, or from
  source.
- [Windows](docs/install-windows.md): an installer, or from source.

## Contributing

How to build, test and release Doorman is in
[CONTRIBUTING.md](CONTRIBUTING.md) and [TESTING.md](TESTING.md).

## Privacy

Links never leave your computer. What Doorman reads and keeps, and whether
the panel shows when you share your screen, is in
[docs/privacy.md](docs/privacy.md).

## License

0BSD: do what you want with it.
