# aptivate

Global shortcuts that open macOS apps: a small replacement for Apptivate with a
config file instead of a UI. No Dock icon, no menu bar icon, and no
Accessibility permission.

Pressing a shortcut launches the app, brings it to the front if it is already
running, or hides it if it is already in front.

## Install

Quit Apptivate and remove it from your login items, then:

    ./install.sh

This installs the binary to `~/.cargo/bin`, creates the config if there is none,
and adds a LaunchAgent that starts aptivate at login.

## Configure

Edit `~/.config/aptivate/config.toml` (see `config.example.toml`), then check it
and restart:

    aptivate --check
    launchctl kickstart -k gui/$(id -u)/local.aptivate

- Keys: letters, digits, `f1`-`f12`, `space`, `tab`, `return`, `escape`. They are
  physical positions on a US keyboard, so on a QWERTZ layout `y` and `z` swap.
- Apps are looked up in `/Applications`, `~/Applications` and the system app
  folders. Use a full path for anything else.
- Errors go to `~/Library/Logs/aptivate.log`.

## Uninstall

    launchctl bootout gui/$(id -u)/local.aptivate
    rm ~/Library/LaunchAgents/local.aptivate.plist ~/.cargo/bin/aptivate
