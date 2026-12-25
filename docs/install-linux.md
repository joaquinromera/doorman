# Install on Linux

Tried on Ubuntu 26.04 with i3 on X11, with browsers installed as packages,
Snaps and Flatpaks. Other distributions, other desktops and Wayland should
work but are untested.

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
