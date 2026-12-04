# Changelog

## Unreleased

### Added

- Drag rows by their handle to reorder browsers and profiles.

### Changed

- A Safari profile link opens as a tab in that profile's open window.

### Fixed

- A failed Safari profile link opens in Safari anyway; a private one says so.
- Browsers opened behind a terminal using secure keyboard entry, or 2 s late.
- A Safari row could open a blank window beside the link's.
- A busy Safari could wipe the remembered Safari profiles.
- Safari profiles removed while it was closed drop out, with Full Disk Access.

## 0.2.0 - 2026-12-03

### Added

- Linux support: a GTK picker and an install script, tried on i3 over X11.
- A Private and a Guest row for each Chromium-family browser.
- A Private row for Safari.
- Safari profiles stay listed while Safari is closed.

### Fixed

- A link sent to a Safari profile could open an empty window.

## 0.1.0 - 2026-12-03

### Added

- Pick the browser and profile for every link you click, on macOS.
