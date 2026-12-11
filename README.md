# debclick

Double-click a `.deb` file and install it with `sudo apt install`.

debclick opens a terminal window and runs `sudo apt install /path/to/file.deb`, so sudo asks for your password the normal way, apt resolves dependencies, and you can read the output. The window stays open until you press Enter.

It works with any desktop (Wayland or X11) that has a terminal emulator. It tries Ptyxis, GNOME Terminal, Console, `xdg-terminal-exec`, Konsole, Xfce Terminal, `x-terminal-emulator` and xterm, in that order.

![debclick running after double-clicking a .deb](docs/screenshot.png)

## Install

Needs a Rust toolchain ([rustup](https://rustup.rs)).

```bash
./install.sh
```

This builds the binary, copies it to `~/.local/bin/debclick`, installs a `.desktop` entry in `~/.local/share/applications`, and makes debclick the default app for `.deb` files.

## Usage

Double-click a `.deb` in your file manager, or run:

```bash
debclick package.deb [more.deb ...]
```

## Uninstall

```bash
rm ~/.local/bin/debclick ~/.local/share/applications/debclick.desktop
xdg-mime default gdebi.desktop application/vnd.debian.binary-package   # or your preferred app
```

## Notes

- Only existing `.deb` files are accepted.
- File paths are passed to the programs directly, never through a shell.
