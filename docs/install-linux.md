# Install on Linux

Tried on Ubuntu 26.04 with i3 on X11, with browsers installed as packages,
Snaps and Flatpaks. Other distributions, other desktops and Wayland should
work but are untested.

On Ubuntu 24.04 or later, or Debian 13, on x86_64, download
`doorman-linux-x86_64.deb` from the latest release that has it, then:

```sh
sudo apt install ./doorman-linux-x86_64.deb
```

That brings the libraries Doorman needs; go on with step 3 below.
`sudo apt remove doorman` takes it away again. If you installed Doorman with
the script below before, [remove that one](#remove-it) first, or it goes on
being used instead of the package.

Anywhere else:

1. **Get it**, one of two ways:

   - Prebuilt, for x86_64 with GTK 4.12+ and glibc 2.39+ (Ubuntu 24.04 or
     later): download `doorman-linux-x86_64.tar.gz` from the latest release
     that has it, then `tar -xzf doorman-linux-x86_64.tar.gz` and
     `cd doorman-linux-x86_64`.
   - From source: clone the repository, with Rust 1.92 or later and GTK's
     headers. On Ubuntu or Debian, `sudo apt install cargo libgtk-4-dev`.

2. **Install** into `~/.local/bin`, registered as a browser; from source,
   this builds first:

   ```sh
   scripts/install-linux.sh
   ```

3. **A browser for Doorman to open links with:** Chrome, Brave, Edge,
   Vivaldi or Chromium. Firefox, which Ubuntu comes with, is not one it
   lists. With none of them installed, Doorman can open no link once it is
   the default browser.

4. **Default browser.**

   ```sh
   xdg-settings set default-web-browser io.github.joaquinromera.Doorman.desktop
   ```

   To go back, run the same with your browser's entry, such as
   `google-chrome.desktop`.

## How it is drawn

Doorman has GTK draw the picker without the GPU, so that links still open
when a driver update has left the GPU unusable until a restart. To choose
another renderer, set `GSK_RENDERER`, for example to `gl`.

## Remove it

Make another browser the default first, as above. The package goes with
`sudo apt remove doorman`. What the script installed is three files:

- `~/.local/bin/doorman`
- `~/.local/share/applications/io.github.joaquinromera.Doorman.desktop`
- `~/.local/share/icons/hicolor/scalable/apps/io.github.joaquinromera.Doorman.svg`
