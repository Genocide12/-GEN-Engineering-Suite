# GenSolid: instructions for agents

GenSolid: clean-room Rust parametric CAD. Hard rules and skill router. Humans: CONTRIBUTING.md.

## Start here
Work: ROADMAP.md, CONTRIBUTING.md ("Where help is wanted most"), `help wanted`, `good first issue`, `needs-triage`. Architecture: `docs/architecture.md`.

## Hard rules (what enforces each)
- Title-bar items, new modes, non-kit UI, gamed checks: never accepted; ask the owner first: `.agents/skills/gensolid-contributing/SKILL.md`.
- Platform integrations need maintainer approval: `.agents/skills/gensolid-packaging/SKILL.md`.
- Never copy other products' code, icons, text or templates; never drive or take data from commercial CAD. `.agents/skills/gensolid-ground-rules/SKILL.md`.
- No GPL/LGPL/AGPL code, not even reading it (OpenCASCADE, FreeCAD, SolveSpace, CadQuery, LibreCAD, QCAD): `cargo xtask licences --check`.
- Original/openly licensed assets only, with ATTRIBUTION.md rows; read `assets/AGENTS.md` before icon work: `cargo xtask assets`, `cargo xtask icons`.
- Never crash: no unwrap/expect/panic/unsafe outside tests; errors use `Result`; input is hostile: clippy `-D warnings`, `hostile_params_never_panic`.
- Model decisions (operations, bodies, face/edge picks and names, depths, nearness) use exact geometry; meshes only for display, export, previews, mesh bodies (`xtask/mesh-decisions/` only shrinks): `cargo xtask mesh-decisions`.
- Everything is a command; programmatic calls never open dialogs: `.agents/skills/gensolid-commands/SKILL.md`.
- All geometry maths goes in `solidcore/`, from every crate; feature crates keep only choices: `.agents/skills/gensolid-layers/SKILL.md`.
- Only `crates/kernel` uses truck; solidcore only via the adapter, except `cad-values`, `cad-mesh` and its open maths crates: `cargo xtask layers`/`app-geometry`, `solidcore/docs/layers.md`.
- One outer UI container, one camera path (`navigation::handle`), colours from theme tokens: `cargo xtask ui-containers`.
- Rust-only app code; builds for wasm: `cargo xtask wasm`, `cargo xtask web-offline-test`.
- Name: GenSolid; old name: `docs/compatibility.md`.
- Sort message catalogs, `mod` lines and languages: `cargo xtask lists`. No generated-file edits (`docs/features.md`, `THIRD-PARTY-LICENSES.txt`).
- One new file per design-format change in `crates/doc/src/format/pending/`: `scripts/test-format-pending.sh`.
- Commands need I/O schemas (soon required; `crates/engine/src/schema/unconverted.txt` only shrinks): `.agents/skills/gensolid-commands/SKILL.md`.
- New UI strings go in `assets/locales/pending/<slug>.json`, ATTRIBUTION rows in `attribution/pending/<slug>.md`: `cargo xtask lists`.
- UX defaults change only after a maintainer talk (legacy value, tool options, `Changes a default:`); "fixes" check settings: `.agents/skills/gensolid-repro-first/SKILL.md`.
- Regression tests in existing area files, never per-bug files (#3226).
- Check open PRs, claim by draft (lowest number wins), one topic, English, newcomer-readable title, own screenshots for visible UI/model changes: `.agents/skills/gensolid-contributing/SKILL.md`.
- Before pushing: `cargo xtask ci`, which runs what your change needs. `cargo xtask skills` checks router and both skill folders.

## Skills: read the one for your task
Dev: `.agents/skills/` (`.claude/skills` symlink; Windows: Developer Mode, `git config core.symlinks true`). MCP: `skills/`.

| Skill | When |
|---|---|
| `.agents/skills/gensolid-contributing/SKILL.md` | a feature, a fork, a claim, every PR's rules |
| `.agents/skills/gensolid-file-pr/SKILL.md` | opening a PR |
| `.agents/skills/gensolid-babysit-pr/SKILL.md` | after a push: CI, review |
| `.agents/skills/gensolid-full-stop/SKILL.md` | a change end to end |
| `.agents/skills/gensolid-takeover/SKILL.md` | finishing someone else's PR |
| `.agents/skills/gensolid-modernize/SKILL.md` | an old PR |
| `.agents/skills/gensolid-ground-rules/SKILL.md` | licences, assets, the name |
| `.agents/skills/gensolid-crash-safety/SKILL.md` | non-test Rust, crashes |
| `.agents/skills/gensolid-commands/SKILL.md` | a command, a crate boundary |
| `.agents/skills/gensolid-layers/SKILL.md` | GenSolid or solidcore |
| `.agents/skills/gensolid-kernel-rules/SKILL.md` | geometry, test expectations |
| `.agents/skills/gensolid-ui/SKILL.md` | a dialog, panel, camera, icon, colour |
| `.agents/skills/gensolid-shared-controls/SKILL.md` | selection, keys, tool options |
| `.agents/skills/gensolid-repro-first/SKILL.md` | behaviour, OS, graphics, updater |
| `skills/gensolid-sheetmetal/SKILL.md` | sheet metal |
| `.agents/skills/gensolid-ui-text/SKILL.md` | labels, messages, translations |
| `.agents/skills/gensolid-file-formats/SKILL.md` | design saving, import, export |
| `.agents/skills/gensolid-preferences/SKILL.md` | a changed default, a new option |
| `.agents/skills/gensolid-tests/SKILL.md` | writing or running tests |
| `.agents/skills/gensolid-performance/SKILL.md` | slow work, the window thread, wasm |
| `.agents/skills/gensolid-packaging/SKILL.md` | releases, installers, packages |
| `.agents/skills/gensolid-agent-tools/SKILL.md` | running the app, MCP |
| `skills/gensolid-modeling/SKILL.md` | building a part over MCP |
| `skills/gensolid-editing/SKILL.md` | changing an existing design |
| `skills/gensolid-plugins/SKILL.md` | plugins |
| `skills/gensolid-reporting/SKILL.md` | a bug report |
| `skills/gensolid-checking/SKILL.md` | checking, porting, designs in git |
| `skills/gensolid-mechanisms/SKILL.md` | assemblies, joints, motion |
