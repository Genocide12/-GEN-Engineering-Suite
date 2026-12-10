# GenArt · Local Canvas (browser preview)

This build mounts the same Konva `PaintSurface` and Zustand `SceneState` as the desktop drawing page. Local file selection, PNG export and versioned editable project files replace the desktop media/backend integration for this slice. Brush, eraser, undo, redo, rectangle, ellipse and triangle reuse the existing canvas pipeline. Shapes can be selected in the layer list, nudged, reordered and deleted. A project stores an optional local PNG/JPEG/WebP background and ordered editable strokes and shapes; v1 stroke-only projects remain readable, while saves use v2. Saving a project does not overwrite the source image. Projects are not compatible with desktop or cloud formats. No sign-in, tracking, paid operations, remote media, service worker, automatic cloud sync or browser persistence. Save your project before closing the page.

This is not a browser port of every GenArt surface. The desktop entry `app/src/index.tsx` synchronizes API configuration, persists authentication, loads model configuration and mounts the full app. Its `pages/PageDraw/PageDraw.tsx` adapter uses native generation, inpainting and background removal commands with asynchronous Tauri completion events; `BaseImageSelector.tsx` uploads media. `crates/desktop/genart/src/core/commands` contains the Rust provider/queue, filesystem and media commands. Browser image import and download need none of those APIs. AI generation, other editing/generation pages, media libraries, 3D tools, task persistence and native filesystem operations remain out of scope. The native entry and adapter are unchanged; one-finger painting is explicitly opted in by the browser entry.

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
