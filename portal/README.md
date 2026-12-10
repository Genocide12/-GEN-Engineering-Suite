# GEN Suite portal

Build and preview from the repository root:

```sh
node --test portal/build.test.mjs
node portal/build.mjs dist/portal
python -m http.server 8000 --directory dist/portal
```

Open <http://localhost:8000/>. The service worker requires HTTPS or localhost. The portal also works at a GitHub Pages project subpath. Production catalog: <https://gen-engineering-suite.vercel.app/>. `pages.yml` tests the shell without changing hosting. To opt in to Pages as a backup, set the source to **GitHub Actions** and the repository variable `GEN_PAGES_ENABLED` to `true`; only `main` can deploy.

The catalog comes from `suite.json` plus labels and verified desktop release URLs in `portal/app-meta.json`. A detected source folder does not mean there is a runnable build. Before exposing a web app, run and smoke-test its real browser bundle, then stage it under `web-dist/<AppName>/` (including `index.html`) and build with `--web=<AppName>`. Repeat the flag for more apps. Keep app assets and WASM fetches compatible with relative/project URLs. Do not stage unreleased builds, development servers, private files, or logs.

The portal can be added to the Home Screen, but only its catalog, styles and licensing page are cached for offline use. Browser editors manage their own offline state; desktop releases require installation on a supported OS.
