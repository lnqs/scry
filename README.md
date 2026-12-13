# scry

Browse images right in your terminal -- zoom, pan, rename, delete, the usual gallery stuff, without leaving the shell.

Mouse works too: scroll through the gallery, Ctrl+scroll to zoom, drag to pan, click the buttons in dialogs.

Built for feeling snappy on large files. Decoding runs off the UI thread, neighbors are prefetched, and libvips shrinks on load when you're in fit mode so you aren't waiting on a full-res decode just to see the next shot.

![scry demo](docs/screenshots/demo.webp)

## Install

You need Rust (`1.100.1`+) and system [libvips](https://www.libvips.org/). Your terminal also needs an image protocol that [ratatui-image](https://github.com/benjajaja/ratatui-image) can talk to (Kitty graphics is a solid choice).

```bash
git clone https://github.com/lnqs/scry.git
cd scry
cargo install --path .
```

Or just build it:

```bash
cargo build --release
./target/release/scry
```

## Usage

```
scry [PATH]
```

Point it at a directory or a single image. No path means the current directory.

If you open a file, scry loads that folder as a gallery and lands on the file you picked. Formats are whatever your libvips build can load, typically JPEG, PNG, WebP, GIF, TIFF, and friends.

## Features

- Flip through a directory; the gallery updates live when files appear, change, or disappear
- Zoom and pan, with fit / original modes and optional keep-zoom while navigating
- Full mouse support alongside the keyboard
- Rename, delete, copy path or image data to the clipboard
- Help overlay (`?` / `F1`) with every binding

## Keybindings

| Keys | Action |
| --- | --- |
| `Esc` / `q` / `Ctrl+c` | Quit |
| `Left` / `Backspace` / `h` | Previous image |
| `Right` / `Space` / `l` | Next image |
| `m` | Change zoom mode (fit ↔ original) |
| `z` | Toggle preserve zoom on navigate |
| `+` / `=` | Zoom in |
| `-` | Zoom out |
| `Shift+H` / `Shift+Left` | Pan left |
| `Shift+L` / `Shift+Right` | Pan right |
| `Shift+K` / `Shift+Up` | Pan up |
| `Shift+J` / `Shift+Down` | Pan down |
| `?` / `F1` | Show help |
| `d` / `Delete` | Delete image |
| `r` / `F2` | Rename image |
| `y` / `c` | Copy image path |
| `Shift+Y` / `Shift+C` | Copy image data |
| `Ctrl+z` | Suspend |

In dialogs: `Esc` closes, `Enter` confirms. Scroll wheel moves between images; Ctrl+scroll zooms; drag pans.
