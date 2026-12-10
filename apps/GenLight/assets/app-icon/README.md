# GenLight app icon

A **lynx**, frontal head-and-shoulders portrait with an alert gaze, in the style of an engraving: the
Crafting Apps "owl template" (full-bleed colour field, tight portrait, the figure in paper with ink line
work and a crisp ink contour, no roundel or border).

## Palette (exactly three colours)

| Colour | Hex | Used for |
|---|---|---|
| Ink | `#0b0b0c` | line work and the contour |
| Paper | `#efe9dc` | the figure (the lynx) |
| GenLight amber | `#f2a516` | the full-bleed field (the app colour) |

## Geometry

`viewBox="0 0 512 512"`, a rounded-square tile with `rx=112`, clipped; the colour fills the whole tile.
macOS files (`.icns`, `genlight-macos-512.png`) add Apple's transparent margin (an 824/1024 body);
Windows and Linux files use the full-bleed tile so the lynx reads at 16-48 px.

## Provenance

The owner's original drawing, made in GenArt (2880 px, keyed to the three colours) and
vectorised. `genlight.svg` here is the canonical artwork. Licence:
`LICENSE.txt` (MIT OR Apache-2.0, like the repo).

## Files

| File | What |
|---|---|
| `genlight.svg` | canonical vector, traced at 2048 px (about 770 KB) |
| `genlight-small.svg` | lighter vector, traced at 1024 px (about 360 KB) |
| `genlight-1024.png` | 1024 px render (store listings, docs) |
| `genlight-macos-512.png` | runtime window/Dock icon on macOS (embedded by `apps/genlight/src/main.rs`) |
| `genlight.icns` | macOS bundle icon (`CFBundleIconFile`) |
| `genlight.ico` | Windows icon, 16-256 px, embedded in `genlight.exe` by `apps/genlight/build.rs` |
| `hicolor/<n>x<n>/apps/ai.storyteller.genlight.png` | Linux icon theme, 16-512 px; the 256 px one is also the runtime window icon on Windows and Linux |
| `hicolor/scalable/apps/ai.storyteller.genlight.svg` | Linux scalable icon (the small SVG) |

The app id is `ai.storyteller.genlight`: the Wayland app id, the `.desktop` file
(`packaging/linux/ai.storyteller.genlight.desktop`, `Icon=ai.storyteller.genlight`) and the hicolor icon
name. To install on Linux, copy `hicolor/` into `/usr/share/icons/hicolor/` (or `~/.local/share/icons/hicolor/`)
and the `.desktop` file into `applications/`.

## Regenerate

Edit `genlight.svg` (or `genlight-small.svg`), then run `packaging/icons.sh` (needs `resvg`; `iconutil`
on macOS for the `.icns`; the `.ico` is packed by `cargo xtask ico`). Every output is committed.

## Nightly channel

The Nightly derivatives keep the foreground artwork, alpha and Mac padding unchanged: only the
amber field moves to the deeper Nightly amber. There is no letter, crescent or badge; the app, the
window title and the Launcher name the channel in text.

`genlight-nightly.png` and its nine-frame ICO use the existing full-bleed 256 px render. The
separate `genlight-nightly-1024.png` and eleven-slot ICNS use the actual padded Mac master, never
an upscale. The palette recipe, the input/output hashes and the container sizes are recorded in
[`nightly-provenance.json`](nightly-provenance.json); `packaging/nightly-icons.py` derives them
(no `resvg` or `iconutil` needed) and `packaging/nightly-icons-tests.py` re-derives the committed
bytes. Stable source files are not recoloured.
