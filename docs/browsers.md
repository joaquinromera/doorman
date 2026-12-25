# Browsers and profiles

- Chrome, Brave, Edge, Vivaldi and Chromium, one row per profile, with the
  picture Chrome shows for it: the account photo, the built-in avatar
  picked, or the initial on the profile's color. Each also gets a Private
  row, for a window that keeps no history, and a Guest row, which also
  leaves out your bookmarks, extensions and settings.
- On macOS, Safari: one row per profile, or plain Safari without profiles,
  then a Private row. A profile link opens as a tab in that profile's window
  in front, if one is open and Safari is in English. Otherwise, since Safari
  has no way to launch a profile or a private window, Doorman clicks its File
  menu for you. Doorman lists the profiles that menu had when it last read
  it, and reads it again at each link while Safari is open. So a new profile
  shows from the second link on, and one just renamed may open its first link
  outside the profile, which a notification says. Before the first read there
  is only a plain Safari row. A
  private window is recognised by its English title, so with Safari in
  another language it opens without the link. With Full Disk Access each
  profile row shows the profile's symbol, and profiles removed while Safari
  was closed drop out of the list.

The browser's own icon sits smaller on the corner of a profile's picture.

On Linux, Doorman looks for those browsers as distro packages in `/usr/bin`
and as Flatpaks, installed system-wide or for your user, and for Chromium and
Brave as Snaps in `/snap/bin`. Both Snaps and all five Flatpaks from Flathub
were tried on Ubuntu 26.04 with i3 on X11, on 2026-12-24: each was found with
its profiles and their pictures, and every row opened a web link in the
right place, with the browser closed and with it open. Other distributions
are untried, and a Snap mounted elsewhere than `/snap/bin` is not found. A
Flatpak installed both system-wide and for your user is listed once, as yours:
Flatpak starts that one.

A Flatpak browser sees only the folders it was granted. Doorman has Flatpak
lend it a file you open from anywhere else, as Flatpak's own menu entry does.
The browser then shows an address in a folder of Flatpak's in place of the
file's own, and nothing beside the file comes with it, so a page that keeps
its images or styles in other files shows without them. The page opens at its
top: a `#part` or `?query` after the file's name is lost. A symbolic link
with an ending that is not exactly its file's, such as `report.html` for
`report.htm`, still gives an error page there; anything after a dot in its
name counts as an ending. A folder is not lent, and neither is anything on a
desktop without Flatpak's document portal: there the browser shows an error
page, unless it was granted the place.
