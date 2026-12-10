# GenArt · Local Canvas (browser preview)

This build mounts the same Konva `PaintSurface` and Zustand `SceneState` as the desktop drawing page. Local file selection, PNG export and versioned editable project files replace the desktop media/backend integration for this slice. Brush, eraser, undo, redo, rectangle, ellipse and triangle reuse the existing canvas pipeline. Shapes can be selected in the layer list, nudged, reordered and deleted. A project stores an optional local PNG/JPEG/WebP background and ordered editable strokes and shapes; v1 stroke-only projects remain readable, while saves use v2. Saving a project does not overwrite the source image. Projects are not compatible with desktop or cloud formats. No sign-in, tracking, paid operations, remote media, service worker, automatic cloud sync or browser persistence. Save your project before closing the page.

This is not a browser port of every GenArt surface. The desktop entry `app/src/index.tsx` synchronizes API configuration, persists authentication, loads model configuration and mounts the full app. Its `pages/PageDraw/PageDraw.tsx` adapter uses native generation, inpainting and background removal commands with asynchronous Tauri completion events; `BaseImageSelector.tsx` uploads media. `crates/desktop/genart/src/core/commands` contains the Rust provider/queue, filesystem and media commands. Browser image import and download need none of those APIs. AI generation, other editing/generation pages (apart from the local frame extractor below), media libraries, 3D tools, task persistence and native filesystem operations remain out of scope. The native entry and adapter are unchanged; one-finger painting is explicitly opted in by the browser entry.

## Build and smoke test

From `apps/GenArt/frontend`, use Node 24 and the existing npm lockfile:

```sh
npm ci --legacy-peer-deps --ignore-scripts
./node_modules/.bin/vite build --config apps/genart/vite.browser.config.ts
./node_modules/.bin/playwright install chromium --only-shell
python3 -m http.server 8768 --bind 127.0.0.1
# In another shell from the same directory:
GENART_TEST_URL=http://127.0.0.1:8768/apps/genart/dist-browser/ \
  node apps/genart/browser/test/entry.smoke.mjs
```

Set `CHROME_BIN` to an installed compatible Chromium executable if needed. The smoke test uses generated pixels only, checks image import, desktop and touch strokes, undo, download, project reopening, shape movement and layer-order effects in exported pixels, and rejects remote project image URLs. Physical iOS Safari has not been tested.

The separate Vite entry has relative URLs, deliberately does not copy the desktop public directory, and preserves the imported app notices and source provenance. The only imported graphic reference is the existing common checkerboard, not among the assets changed by the third-party artwork remediation. This preview adds no dependencies or external media assets and does not change hosting or portal routing.

## Local video frames

Switch to **Кадры из видео** in the browser app. Open a file from the device,
choose a start time, number of frames (1–12), and spacing (50–60000 ms), then
preview and download each PNG. The adapter follows the desktop Frame Extractor
seek → canvas → PNG path but replaces gallery, Tauri downloads and AI-transfer
with local file selection and browser-managed downloads. There are no remote
inputs or cross-origin media fetches. Input is limited to 256 MiB, must have a
known duration, and is decoded by the host browser. Large frame exports preserve
aspect ratio and are capped at a 1920-pixel long edge and 1920×1080 pixels total.
Requested timestamps choose the decoded frame at that time, not necessarily
every distinct encoded frame. Sequence processing stops at the end of the video.

Tested: WebM/VP8 via Chromium's HTMLVideoElement, at desktop and 390px touch
viewports. MP4/H.264 generally requires the browser and OS decoder; H.265/HEVC,
AV1, QuickTime/MOV and other containers/codecs are not promised or transpiled by
GenArt. A file extension does not guarantee codec support. No physical iPhone
or Safari codec/download run is claimed. Native desktop was not changed or run.
The browser still does not expose remote galleries, generation/billing, full
video editing, or the AI conversion controls.

Run the additional smoke against the same served build:

```sh
GENART_TEST_URL=http://127.0.0.1:8768/apps/genart/dist-browser/ \
  node apps/genart/browser/test/video.smoke.mjs
```

The 64×48 red-then-blue WebM fixture uses independently generated color fields.
Reproduce `test/red-blue.webm.b64` from the browser directory with:

```sh
ffmpeg -v error -f lavfi -i color=red:s=64x48:r=10:d=1 \
  -f lavfi -i color=blue:s=64x48:r=10:d=1 \
  -filter_complex '[0:v][1:v]concat=n=2:v=1:a=0[v]' -map '[v]' \
  -c:v libvpx -threads 1 -an -y /tmp/genart-synthetic.webm
base64 -w76 /tmp/genart-synthetic.webm > test/red-blue.webm.b64
```
