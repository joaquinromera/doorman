# Changelog

## Unreleased

### Fixed

- Linux: no link opened after a graphics driver update, until a restart.

## 0.4.0 - 2026-12-26

### Added

- Windows: a first version, with an installer.
- Linux: a `.deb` package, for Ubuntu 24.04 or later and Debian 13.
- macOS: a `.dmg` to install from, for Apple silicon and Intel, in place
  of the zip.
- macOS: opened without a link, it offers to become the default browser.

### Changed

- At most ten rows show and the rest scroll; ⌘0 or Ctrl+0 opens the tenth.
- Linux: the rows scroll while one is dragged to their edge.

### Fixed

- macOS: no more square corner behind the panel's rounded corners.
- macOS: with Safari open, the panel waited some 30 ms for Safari's profiles.
- Linux: the picker could fail to appear, with IBus and without GVfs.
- Linux: a link was lost when the browser picked for it could not be started.
- Linux: a link was lost when its browser failed just after it was started.
- Linux: a picker with no browser or no match to show says so.
- Linux: with more rows than fit the screen, the search field was off it.
- Linux: a browser just opened took the keyboard from the next link's picker.
- Linux: a long profile name stretched the picker past its width.
- Linux: a Flatpak installed for everyone and for you was listed twice.
- Linux: nothing showed that more rows waited below those in view.
- Linux: a local file opened in a Flatpak browser showed an error page.
- Linux: Chromium from Fedora's package was not found.
- macOS: a link was lost when the browser of its rule failed to open it.
- macOS: with many rows, dragging one lagged behind the pointer.
- macOS: a row dragged fast past the last one landed short of it.
- macOS: a link was lost when the browser picked for it failed to open it.
- macOS: a link was lost when Safari opened no private window for it.
- macOS: a link could open twice in Safari when it was slow to load.
- macOS: a browser just opened closed the picker of the next link.
- macOS: a picker shown after another was left for another app got stuck.
- macOS: with many rows the panel ran off the bottom of the screen.
- macOS: ⌘ and a digit opened nothing with Caps Lock on or from the keypad.
- ⌘ or Ctrl and a digit opened nothing on keyboards whose digits need Shift.
- From the tenth on, a browser's profiles were out of order: 10 before 2.

## 0.3.0 - 2026-12-18

### Added

- Drag rows by their handle to reorder browsers and profiles.
- Rules skip the panel by link text, time or, on macOS, source app.
- Linux: Snap and Flatpak Chromium browsers are listed (untested, none was run).
- Linux: Doorman has its own icon.
- Releases include a prebuilt Linux x86_64 tarball.

### Changed

- A Safari profile link opens as a tab in that profile's open window.

### Fixed

- Rules and the search field match in any case beyond English: Straße, STRASSE.
- A profile's initial shows a flag, an accent or joined emoji whole.
- A Chromium browser that lists no profiles offers its default one.
- A failed Safari profile link opens in Safari anyway; a private one says so.
- Browsers opened behind a terminal using secure keyboard entry, or 2 s late.
- A Safari row could open a blank window beside the link's.
- Two links sent to Safari at once could share a window, losing one of them.
- A busy Safari could wipe the remembered Safari profiles.
- Safari profiles removed while it was closed drop out, with Full Disk Access.
- Linux: a browser whose icon the theme lacks shows a generic browser icon.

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
