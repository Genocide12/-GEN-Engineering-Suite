# App icons

The independent GEN monogram is original and replaces the upstream application marks. The stable icon is `gencad-1024.png` (the padded master). The independent packaging script `python3 packaging/gen-icons.py` derives the other
sizes from it:

| File | Where it goes |
|---|---|
| `gencad.ico` | `gencad.exe` resources and the MSI shortcuts (Windows) |
| `gencad.icns` | `GenCAD.app/Contents/Resources` (macOS) |
| `gencad-256.png` | the window and About icon on Linux, and the AppImage/menu entry |
| `hicolor/<size>/apps/ai.storyteller.gencad.png` | the freedesktop icon theme, so docks and menus find the app by its id |

## Nightly

The Nightly channel has its own icon, so a nightly window, taskbar button and bundle are not
mistaken for the stable app. It is the same mark — foreground unchanged, no badge — on a deeper
background, derived from the stable 1024 master (never an upscale):

| File | Where it goes |
|---|---|
| `gencad-nightly-1024.png` | the master the `.icns` is generated from |
| `gencad-nightly.png` | the Linux nightly tar (`gencad-nightly.png` beside the executable) |
| `gencad-nightly.ico` | `gencad.exe` of a nightly build (`build.rs`) |
| `gencad-nightly.icns` | `GenCAD Nightly.app/Contents/Resources`, `CFBundleIconFile gencad-nightly` |

`nightly-provenance.json` records the independent colourways. Regenerating
either set is a deliberate change: check the result at 16 px before replacing a file.
