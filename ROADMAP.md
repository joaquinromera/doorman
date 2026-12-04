# Roadmap

What Doorman could do next, and the open questions behind it. Nothing
here is promised or scheduled.

## Windows

Discovery of browsers and profiles is plain Rust; the panel, launching and
the default-browser setup are per platform, under `src/macos/` and
`src/linux/` so far. Windows needs its own.

## Linux

- Try GNOME, KDE, Sway and Hyprland: where the picker appears, whether it
  floats, and whether it gets the keyboard when another app opens a link.
- Browsers installed as Snap or Flatpak.
- An icon of its own, and release builds.

## Stale Safari profiles

Doorman remembers Safari's profile menu to list profiles while Safari is
closed, so a profile renamed or removed since it was last read stays
listed, and its row opens nothing. When Doorman opens, check in the
background that the remembered profiles are still current.

Open question: Safari's menu can only be read while Safari runs. With it
closed, the tabs database lists the profiles, but needs Full Disk Access.

## Order of browsers and profiles

Let people rearrange the rows: which browser comes first, and which
profile inside it. ⌘1 to ⌘9 open rows by position, so the order picked
there is also what the shortcuts open, and has to stay put between links.

## Rules that skip the panel

Pick the profile without asking when a rule matches, for example:

- **Time:** during work hours, open in the work profile.
- **Place:** at the office, open in the work profile. Needs Location
  Services, one more permission to ask for.
- **Source app:** a link from Slack opens in the Slack profile on Brave.
  macOS tells the app which process sent the link.

Open questions: what wins when two rules match, and how to get the panel
anyway when a rule picked wrong.

## Fewer permissions

Still a lot to ask of most people. What is left to try:

- **Automation of Safari**, which puts the link in the new window: maybe
  it can go by handing Safari the link once the new profile window is in
  front, if Safari then opens it in that profile. Needs a test.
- **Other apps' data**, for Chrome profile names and pictures: hard to
  drop, since macOS 27 guards Chrome's folder. Without it, a row in the
  panel should say so and open the right Settings page, as Safari's does
  for Accessibility.
- A **Developer ID signature and notarization**, which needs a paid Apple
  Developer account (99 USD a year). Then System Settings lists the app as
  a default browser, and permission prompts name a known developer.

## Speed

Click to panel takes about 290 ms on a quiet machine. About 180 ms of it
is macOS starting the process and AppKit, before any of Doorman's
code runs, so no cache helps there. Building and showing the panel takes
about 60 ms; the measured parts are window creation (~12 ms), building the
rows (~13 ms), fitting the panel's size (~13 ms) and putting it on screen
(~24 ms).

Staying resident, hidden between links, would drop it to roughly 20-40
ms, at the cost of a process always running. Measuring that is pending.
