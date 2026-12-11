# Additional notices for the GenWord browser bundle

The original application LICENSE-MIT, LICENSE-APACHE, NOTICE and ATTRIBUTION.md
are included separately and unchanged. The retained favicon is the
original dual-licensed app icon described in ATTRIBUTION.md, not the upstream
ArtCraft trademark resources under docs/brand/.

- `ui-fonts/` preserves the SIL OFL 1.1 texts directly from assets/fonts for
  the Inter, JetBrains Mono, Source Sans 3, and Source Serif 4 faces tied to
  the browser font database and UI. These notices do not add font binaries.
- `epaint-default-fonts/` copies original notices from the exact egui fork
  commit in Cargo.lock:
  https://github.com/storytold/egui/tree/c4550042e06a4bb43b2c453464b21e247e295dff/crates/epaint_default_fonts/fonts
- `icu-locale-core/LICENSE` is the Unicode-3.0 text from the official
  icu_locale_core 2.3.0 archive, verified against Cargo.lock SHA-256
  d56e28588da92eee5c3201a6eff33fabdd49b62269c8938d4ff050ce4d900deb.
- `jpeg-encoder/` ships the MIT, Apache-2.0 and IJG texts from the official
  jpeg-encoder 0.7.1 archive, verified against Cargo.lock SHA-256
  a0370574b86f7eca156b9f298392b5e69a23f8c86f3f865add60bbc2e79467a6.
  This software is based in part on the work of the Independent JPEG Group.
- `pdf-writer/LICENSE-ICC.txt` preserves the source notice for the bundled
  compact ICC profiles from the exact locked craft-libs PDF backend revision:
  https://github.com/storytold/craft-libs/tree/21804e1e7e523b7d17d6ad6b80d401eee3e14320/licenses/pdf-writer
