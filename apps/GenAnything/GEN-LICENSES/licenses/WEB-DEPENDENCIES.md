# Additional notices for the GenAnything browser bundle

The application's original LICENSE-MIT, LICENSE-APACHE, NOTICE and ATTRIBUTION.md
are included separately, unchanged.

## Epaint default fonts (egui)
These are unmodified licence and attribution files from the exact egui fork
commit recorded by this application's Cargo.lock:
https://github.com/storytold/egui/tree/399fc6e0ea65059e37de680f11ebbd177bf7d4ff/crates/epaint_default_fonts/fonts

The notices cover Hack (MIT and Bitstream Vera), Noto Emoji (SIL OFL 1.1),
Ubuntu Light (Ubuntu Font Licence 1.0), and John Slegers's emoji-icon-font
and egui-icons subset (MIT). The fixed copies and SHA-256 manifest are
included for redistribution; no font binary or artwork is added here.

## ICU4X locale data
The browser target compiles icu_locale_core 2.3.0 and includes unmodified ICU4X
components. This is the Unicode-3.0 text from the official crate archive
https://static.crates.io/crates/icu_locale_core/icu_locale_core-2.3.0.crate,
verified against Cargo.lock SHA-256
d56e28588da92eee5c3201a6eff33fabdd49b62269c8938d4ff050ce4d900deb.
The bundle already ships its separate DM Sans OFL at OFL-DMSans.txt.
