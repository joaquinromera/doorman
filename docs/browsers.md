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
  menu for you. Doorman reads that menu while Safari is open and remembers it
  for when Safari is closed; until then there is only a plain Safari row. A
  private window is recognised by its English title, so with Safari in
  another language it opens without the link. With Full Disk Access each
  profile row shows the profile's symbol, and profiles removed while Safari
  was closed drop out of the list.

The browser's own icon sits smaller on the corner of a profile's picture.

On Linux, Doorman looks for those browsers as distro packages in `/usr/bin`
and as Flatpaks, installed system-wide or for your user, and for Chromium and
Brave as Snaps in `/snap/bin`. The Snap and Flatpak support is untested: it
follows documented and reported paths, and none has been run. A Flatpak
installed both system-wide and for your user is listed twice.

A Flatpak browser sees only the folders it was granted. Doorman has Flatpak
lend it any other local file you open, as Flatpak's own menu entry does. The
browser then shows an address in a folder of Flatpak's in place of the
file's own, and nothing beside the file comes with it, so a page that keeps
its images or styles in other files shows without them.
