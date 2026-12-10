# Releasing GenFig

Every push to the `release` branch runs `.github/workflows/release.yml`. The workflow builds
installers for macOS, Windows, Linux and the web, plus a FreeBSD tarball and the collaboration
server for Linux, then creates or updates a **draft** GitHub Release named `GenFig v<version>`.
Nobody sees a draft until a maintainer publishes it.

This is GenFig's copy of the shared [release playbook](release-playbook.md) (GenPhoto is the
reference implementation). User-facing names say **GenFig**. Files, binaries and ids stay
lowercase (`genfig-<version>-<platform>-<arch>.<ext>`, `ai.storyteller.genfig`).

## GenFig's names

| Thing | Value |
|---|---|
| Display name | GenFig |
| Packages / binaries | `genfig` (app), `genfig-cli` (headless CLI), `genfig-web` (browser) |
| Bundle / app id | `ai.storyteller.genfig` (CLI signing identifier `ai.storyteller.genfig-cli`) |
| Native document | `.genfig`, MIME `application/x-genfig`, UTI `ai.storyteller.genfig.document` |
| Also opens | `.svg`, `.png`, `.jpg`/`.jpeg`, `.sketch`, `.fig`, `.jam` ("Open with", never the default app; `.fig` and `.jam` are claimed by extension, as "Design File" / `application/x-fig-design` and `application/x-jam-board`) |
| WiX UpgradeCode | `7F8B9827-D065-41B7-A514-2A454B21F484` (fixed forever; never reuse it in another app) |
| Linux categories | `Graphics;2DGraphics;VectorGraphics;X-Design;` (`Design` isn't a registered freedesktop category, so `desktop-file-validate` rejects it) |

## Cutting a release

1. **Bump the version** on `main`. It lives only in `[workspace.package] version` in the root
   `Cargo.toml`:

   ```sh
   cargo run -p xtask -- version              # prints the current version, e.g. 0.1.0
   cargo run -p xtask -- version set 0.2.0    # or 0.2.0-rc.1; updates Cargo.toml and Cargo.lock
   ```

   (`cargo xtask …` is the same once `.cargo/config.toml` has the `xtask = "run -p xtask --"`
   alias.) Commit `Cargo.toml` + `Cargo.lock`.
2. **Fast-forward `release` to `main`** and push (release managers only; the ruleset enforces it).
   The workflow starts by itself.
3. **Wait for the draft** (`GenFig v0.2.0`, tagged `v0.2.0` on the pushed commit) with every
   artifact and `SHA256SUMS.txt`. Notes are generated from the merged PRs.
4. **Check it.** Any `::warning::` in the job summaries means a signing secret was missing and
   that artifact is unsigned: fix the secret and re-run, don't publish.
5. **Publish** the draft. Versions with a pre-release suffix (`-rc.1`) are marked pre-release.

Pushing to `release` again before publishing rebuilds the same draft and replaces its assets.
After the draft is published, the workflow refuses to touch that version again, so bump first.

**Dry runs:** `gh workflow run release.yml --ref <branch> -f version=0.2.0-rc.1` builds every
unsigned platform (Linux, Flatpak, FreeBSD, Web, the server) on any branch. Only the macOS,
Windows and draft-release jobs declare `environment: release`; off the `release` branch the
environment refuses them (0 steps) and no release is created. The `version` input is applied with
`xtask version set` before building, so the binaries report it too.

## The default server

Share ▸ Online uses the server in Preferences, which starts as the public one built into the app
(`genfig_engine::live::DEFAULT_SERVER`). Distributions that would rather not ship that default
set `GENFIG_DEFAULT_SERVER` when building: to their own server's address (`wss://host/`), or to
nothing for a build with no default, where online sharing stays off until the user enters a
server (sharing on the local network works either way):

```sh
GENFIG_DEFAULT_SERVER= cargo build --release -p genfig          # no default server
GENFIG_DEFAULT_SERVER=wss://design.example.org/ cargo build --release -p genfig
```

The release workflow leaves it unset. The public server's terms are in
[`online-sharing-terms.md`](online-sharing-terms.md).

## The default font

New text starts in Inter (`genfig_doc::DEFAULT_FONT`). A distribution whose users mostly write a
script Inter lacks (Thai, say) can name another family with `GENFIG_DEFAULT_FONT` when building;
unset or empty means Inter. Pick a family the build embeds from craft-fonts (the web build has no
other fonts) or one its users have installed:

```sh
GENFIG_DEFAULT_FONT="Noto Sans Thai" cargo build --release -p genfig
```

Files record each text's family, so the variable only changes what new text starts in: a file
saved by one build keeps its fonts in a build with another default. Like any other family, it
renders only where it is available (embedded or installed); elsewhere the text falls back to the
faces that are. The release workflow leaves it unset.

## What gets built

| Platform | Artifacts | Built on |
|---|---|---|
| macOS 11+ (universal) | `genfig-<v>-macos-universal.dmg`, `genfig-cli-<v>-macos-universal.zip` | `macos-15-xlarge` |
| Windows 10+ x64 / x86 / arm64 | `genfig-<v>-windows-<arch>.msi`, `genfig-<v>-windows-<arch>-portable.zip` | `windows-latest` (arm64 cross-compiled) |
| Linux x86_64 / aarch64 | `genfig-<v>-linux-<arch>.{AppImage,AppImage.zsync,deb,rpm,tar.gz,flatpak}` | `ubuntu-22.04` / `ubuntu-22.04-arm` (Flatpak: 24.04) |
| Linux riscv64 | `genfig-<v>-linux-riscv64.tar.gz` (CLI smoke-tested under QEMU; needs glibc ≥ 2.39) | cross-compiled on `ubuntu-24.04` against ports.ubuntu.com riscv64 libraries |
| FreeBSD 15.1+ x86_64 | `genfig-<v>-freebsd-x86_64.tar.gz` | FreeBSD 15.1 VM on `ubuntu-latest` |
| Web | `genfig-web-<v>.zip` (static site; [`packaging/web/README.md`](../packaging/web/README.md)) | `ubuntu-latest` |
| Server, Linux x86_64 / aarch64 | `genfig-server-<v>-linux-<arch>.tar.gz` (the collaboration server; [`server.md`](server.md)) | `ubuntu-22.04` / `ubuntu-22.04-arm` |

`genfig-cli` ships in every desktop package (and its own macOS zip) when `apps/genfig-cli`
is in the workspace: `packaging/env.sh` sets `BINS`/`HAS_CLI` from that, and `package.ps1`,
`genfig.wxs` (`HasCli`), `nfpm.yaml` (`#cli` lines) and the Flatpak bundle follow it.

`genfig --version` prints the version and, in CI builds, the commit (`GENFIG_BUILD_SHA`,
read by `apps/genfig/build.rs`).

**The collaboration server** (`apps/genfig-server`, binary `genfig-server`, see
[`server.md`](server.md)) is built by the `server` job with `packaging/server/package.sh`: a
headless binary, so not part of `BINS` (which every desktop package installs) and no installer,
desktop file or fonts. Its archive holds the binary, the licences, `server.md` and the deployment
examples from `packaging/server/` (systemd unit, Caddyfile, nginx; the Dockerfile builds from
the sources). Linux only for now; elsewhere operators build it with
`cargo build --release -p genfig-server`.

**Fonts.** Every build job, the web one included (`web-craft-fonts`), checks out
[craft-fonts](https://github.com/storytold/craft-fonts) at `craft-fonts-ref` (in `release.yml`) and
builds with `CRAFT_FONTS_DIR` and `CRAFT_FONTS_REQUIRED=1`, so releases embed its fonts and fail
rather than ship without them. The browser has no system fonts, so a web build without craft-fonts
can't draw text.
`crates/text/build.rs` reads both `fonts/manifest.txt` and `fonts/latin-manifest.txt`, so the pin
must combine the Latin presentation catalog and the current core UI faces. Required web builds
validate the emitted Figtree Regular/SemiBold, Inter Regular/SemiBold, Noto Sans Georgian Regular and
Noto Sans Arabic Regular faces after filtering;
a missing required face, style or asset fails the required web build. Excluded Adobe rows
are skipped before resolving their asset paths.
Native builds retain the permitted Latin presentation faces. Source Sans 3 and Source Serif 4
are filtered on every target under GenFig's asset policy. The web build keeps its smaller
allowlist: Figtree (the interface font), Inter, Noto Sans Georgian, Noto Sans Arabic and Archivo SemiBold when supplied. A distribution whose
users write another script adds the manifest families it needs, comma-separated, with
`GENFIG_WEB_FONTS` (`GENFIG_WEB_FONTS="Noto Sans Thai" trunk build --release`); a named family
the build doesn't embed gets a warning, and each one adds its size to the wasm, which must stay
under the size gate in `packaging/web/package.sh`. Packages carry each embedded font's licence as `OFL-<family>.txt`
(`copy_font_licences` in `packaging/env.sh`; `Contents/Resources/Licenses` in the macOS app).

### macOS

`packaging/macos/package.sh [--arch universal|aarch64|x86_64]` builds both Apple targets with
`MACOSX_DEPLOYMENT_TARGET=11.0`, joins them with `lipo` and assembles `GenFig.app`
(`Contents/MacOS/GenFig`, `Contents/Resources/GenFig.icns`, `Info.plist` from
`Info.plist.in`). The `.icns` is generated at packaging time with `iconutil` from the committed
`assets/app-icon/genfig-<size>.png` (made by `cargo xtask icon`); it is never committed.
Signing goes inside-out with the hardened runtime and a timestamp (empty entitlements), then the
app is notarized and stapled, put on a DMG with an `Applications` link (`hdiutil create -fs HFS+`,
with retries for transient device contention), and the DMG is signed, notarized and stapled.
The CLI is signed with the same identity and notarized as a zip. `packaging/macos/verify.sh` checks the artifacts as shipped
(signature integrity is always required; Developer ID and notarization checks require secrets).
Both scripts mount the finished DMG read-only, verify `GenFig.app` with `codesign --verify
--deep --strict`, copy it out with `ditto`, and repeat the check. Notarized builds also validate
the app's stapled ticket and Gatekeeper acceptance in both locations. The image is detached on
success or failure; neither check repairs metadata. `makehybrid -hfs` is avoided because it adds
FinderInfo to resources after signing (#387). `bash packaging/macos/dmg-test.sh` exercises this
round trip with an ad-hoc signed fixture, rejects FinderInfo in either the image or installation
copy, a missing app and a top-level app symlink, and checks mount cleanup. The release workflow runs it once
in a separate `macOS DMG integrity` job, without signing secrets, before the shared release job.
Local packaging runs only the real artifact checks, without repeating the fixture test.

Locally (no certificates: ad-hoc signature, no notarization):

```sh
packaging/macos/package.sh --arch aarch64     # quick, host-only; omit --arch for universal
packaging/macos/verify.sh --arch aarch64
hdiutil attach -nobrowse -readonly dist/release/genfig-*-macos-aarch64.dmg   # inspect, then detach
```

Homebrew users install with `brew install --cask genfig`. The cask lives in the official
[Homebrew/homebrew-cask](https://github.com/Homebrew/homebrew-cask/blob/HEAD/Casks/f/figcraft.rb)
repository, not here: it installs the universal DMG on macOS and the AppImage on Linux, and
Homebrew's autobump opens a `genfig <version>` pull request there when a stable release is
published, so a release needs no extra step. The cask builds its URLs from the asset names
(`genfig-<version>-macos-universal.dmg`, `genfig-<version>-linux-<arch>.AppImage`) and finds
new versions from the `v<version>` tags, so renaming those breaks it; fix the cask upstream in
the same release.

### Windows

`packaging/windows/package.ps1 -Arch x64|x86|arm64` builds with `+crt-static` (no VC++
redistributable), checks each exe's PE machine and subsystem (app GUI, CLI console), signs the
exes, builds the MSI with WiX v5 (`genfig.wxs`: per-machine, Start Menu shortcut, owner of
`.genfig`, "Open with" for SVG/PNG/JPEG, App Paths, setup wizard with art drawn from the app
icon), validates ICE50, signs the MSI and zips a portable build. `sign.ps1` uses a `.pfx`
(`WINDOWS_CERTIFICATE*`) or Azure Trusted Signing (`AZURE_*`), else warns and leaves files
unsigned. `apps/genfig/build.rs` embeds the icon and version info with `winresource`.
`.github/workflows/windows-arm64.yml` installs the arm64 MSI on real ARM64 hardware nightly.

Locally on Windows: `dotnet tool install -g wix --version 5.0.2`,
`wix extension add -g WixToolset.UI.wixext/5.0.2 WixToolset.Util.wixext/5.0.2`, then
`pwsh packaging/windows/package.ps1 -Arch x64`.

### Linux

`packaging/linux/package.sh [--formats "appimage deb rpm tar"]` stages one FHS tree (binaries,
`ai.storyteller.genfig.desktop`, hicolor icons 16–512 px, AppStream metainfo, a
shared-mime-info file for `.genfig`) and builds every format from it: `.tar.gz`; `.deb` and
`.rpm` with [nfpm](https://nfpm.goreleaser.com/) (`nfpm.yaml` lists the dlopen'd runtime
libraries as dependencies); and an `.AppImage` with update information and a `.zsync`, whose
`AppRun` registers the desktop entry and icons on launch so Wayland docks show the right icon
(`GENFIG_NO_DESKTOP_INTEGRATION=1` opts out; covered by `apprun-test.sh`) and runs the bundled
`genfig-cli` for `GenFig.AppImage cli <args>`.
`flatpak-bundle.sh` repackages the tarball into a `.flatpak` with
`flatpak/ai.storyteller.genfig.bundle.yml` (freedesktop 26.08). `flatpak/ai.storyteller.genfig.yml`
is the from-source manifest for a Flathub submission (not built in CI; vendor crates with
`flatpak-cargo-generator.py` first). Both manifests keep the same runtime and `finish-args`
(packaging-lint checks). Binaries are built on Ubuntu 22.04 and need glibc ≥ 2.35.
The `linux-riscv64` job cross-compiles with `CROSS_ARCH`/`CROSS_TARGET`/`CROSS_COMPILE` and
`EMULATOR=qemu-riscv64` and packages only the tarball (`--formats tar`).

### FreeBSD

The `freebsd` job runs `packaging/freebsd/package.sh` in a FreeBSD 15.1 VM
(`step-security/freebsd-vm`, pinned by commit) and writes a `/usr/local`-style tarball.
`packaging/freebsd/package.sh --dry-run` checks the layout on any OS with stub binaries
(packaging-lint runs it). `.github/workflows/freebsd.yml` builds, tests and packages nightly.

```sh
tar -xzf genfig-<v>-freebsd-x86_64.tar.gz --strip-components 1 -C /usr/local
```

### Web

`packaging/web/package.sh` runs `trunk build --release` in `apps/genfig-web` (`Trunk.toml`:
`public_url = "./"`, output `dist/web`) with `-Zlocation-detail=none` (no file:line in panic
messages; `RUSTC_BOOTSTRAP=1` for that build only), fails if a `.wasm` exceeds 25 MiB, and zips the site
with sample `_headers`/`.htaccess` and the hosting guide. The app uses WebGPU with a WebGL2
fallback; `?webgl` forces WebGL2. 0.1.0: wasm 17.7 MiB raw, 6.7 MiB gzip, 4.4 MiB Brotli.
`apps/genfig-web/.cargo/config.toml` builds it with wasm SIMD (`+simd128`), which keeps the
glyph rasterizer's scalar fallback out of the module. A plain `trunk build --release` lacks the
location flag and is over the gate: use it for local testing, and `package.sh` for any site you deploy.

The wasm is built with the size-optimised `web-release` Cargo profile (`opt-level = "s"`, fat
LTO, one codegen unit; `data-cargo-profile` in `apps/genfig-web/index.html`) and then
`wasm-opt -Oz`, which needs the wasm features rustc emits by default passed explicitly
(`data-wasm-opt-params`). Sizes: 0.2.0 21.1 MiB and 0.3.0 25.8 MiB (failed the gate; the plugin
interpreter and collaboration code landed) with the desktop `release` profile; 0.3.1 17.2 MiB
with `web-release`. The desktop builds keep `release`.

## Secrets

All signing secrets are **`release`-environment secrets** (deployment branches: `release` only),
never repo or org secrets. Names (identical in every app): `APPLE_CERTIFICATE`,
`APPLE_CERTIFICATE_PASSWORD`, `KEYCHAIN_PASSWORD`, `APPLE_ID`, `APPLE_PASSWORD`, `APPLE_TEAM_ID`,
`WINDOWS_CERTIFICATE`, `WINDOWS_CERTIFICATE_PASSWORD`, `AZURE_TENANT_ID`, `AZURE_CLIENT_ID`,
`AZURE_CLIENT_SECRET`, `AZURE_SIGNING_ENDPOINT`, `AZURE_SIGNING_ACCOUNT`, `AZURE_CERT_PROFILE`.
Each is optional: a missing one gives an unsigned artifact and a `::warning::`. An org admin
provisions the environment, ruleset and secrets, and
adds the repo to the org's Default runner group so `macos-15-xlarge` can pick up the job.

## Checks

- `.github/workflows/ci.yml` (PRs and `main`, Linux only): fmt, clippy `-D warnings`, tests,
  layering, asset attribution, wasm32 check. No macOS in CI (playbook).
- `.github/workflows/packaging-lint.yml` (changes to `packaging/` or workflows): actionlint,
  shellcheck, the AppRun test, a PowerShell parse, the MSI icon check, the FreeBSD dry run, a
  grep for other products' names, xmllint, `desktop-file-validate`, `appstreamcli validate` and
  the Flatpak manifest agreement check.
