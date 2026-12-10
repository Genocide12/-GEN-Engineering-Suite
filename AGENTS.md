# GEN Engineering Suite — implementation brief

## Goal
Build an independent Windows-first engineering suite using verified open-source upstream projects. The owner currently has only a phone; use cloud development and GitHub Actions, never require local computer access for implementation.

## GenCAD priority
Import https://github.com/storytold/cadcraft at commit 451f8477974a2019cc66e16d7375fcc7abdd5007 (Rust/egui, version 0.21.0). Preserve MIT/Apache licenses, NOTICE, attribution, third-party notices and upstream provenance. Do not copy Autodesk proprietary assets. Rebrand first-party UI, executable names, installer, icons and package identity as GenCAD; avoid blind replacement of dependency names, API identifiers, licensing or attribution. Disable or redirect upstream update endpoints for the independent distribution. Audit all changes.

Implement a persistent, selectable Classic 2014 workspace inspired by AutoCAD 2014 Classic, default for new GenCAD profiles. Preserve modern workspace and all engine behavior. Use real registered command IDs and upstream icons or newly authored icons. Inspect crates/ui-egui/src/menus.rs, chrome.rs, docking.rs, palettes.rs, icons.rs, keys.rs, apps/cadcraft/src/workspace.rs, xtask/data/menu-catalog.txt and engine command registration. Extract actual command inventory from code, not marketing counts. Map every command to a menu/category; validate coverage, duplicate IDs and alias collisions. Commands without a classic counterpart belong in appropriate extended menus; no fake buttons.

Layout: top menu File/Edit/View/Insert/Format/Tools/Draw/Dimension/Modify/Parametric/Window/Help; top Standard, Layers, Properties, Styles and Draw Order toolbars; left Draw vertical toolbar; right Modify vertical toolbar; optional Dimension, Object Snap, Inquiry, Blocks, 3D, UCS and other toolbars. Black model canvas, model/layout tabs, bottom command line and status toggles. Support movable/dockable panels, saved state, reset, modern/classic switching. Retain all keyboard behavior; verify Windows F2/F3/F7–F12 and Ctrl+1/Ctrl+9/Ctrl+S, Esc. Provide Russian and English UI using existing localization architecture. Verify precise ordering against legitimate AutoCAD 2014 Classic reference documentation; document deviations.

## Additional apps
Investigate original suite repositories and licenses individually before importing. Proposed public names: GenBIM, GenModel, GenMarkup, GenTakeoff, GenCivil, GenDetail, GenPart. Do not claim availability or command counts until source/license verification. Preserve notices and shared dependency compatibility; if source is unavailable report the blocker instead of inventing an implementation. Use a monorepo or pinned upstream imports with reproducible builds, documenting rationale.

## Delivery and quality gates
1. Import actual sources with provenance; commit changes in reviewable stages.
2. Inventory commands and create machine-readable classic mapping with coverage tests.
3. Implement native UI and persistent workspace; test switching, menu/toolbar command dispatch, keyboard shortcuts, small screens and existing functionality.
4. Run formatting, compilation and relevant upstream tests using the pinned toolchain; record actual results. Fix regressions rather than skipping tests.
5. Set up GitHub Actions Windows build and artifact upload; produce GenCAD executable and installer if build succeeds. Publish tagged releases only when verified; no false claims. Do not expose secrets or use unreviewed external scripts. Use least privilege for CI.
6. Update README in Russian and English with screenshots from real builds, installation instructions, status, limitations and release links. Keep a progress checklist and report failures explicitly.

Acceptance: working Windows build, full actual-command inventory coverage, classic UI connected to real commands, preserved modern mode, retained licenses, reproducible CI artifacts. Do not stop at mockups or plans if implementation is possible. Prioritize GenCAD before expanding the suite.
