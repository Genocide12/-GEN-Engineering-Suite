# GEN family source snapshot

These independent source snapshots use exactly the revisions in [suite.json](../suite.json).
Each application directory contains `GEN-IMPORT.json` with its exact upstream hash, original
license hashes, path-level exclusions, independently drawn brand substitutions, and title changes.
Each original MIT license, Apache license, NOTICE and applicable attribution stays beside the source.

## Reproduce / verify

Use Python 3.12 and Pillow 13.0.0. These scripts do not run upstream programs:

```sh
python scripts/fetch_gen_family.py /path/to/clean-upstreams
python scripts/import_gen_family.py /path/to/clean-upstreams
python scripts/rebrand_gen_family_display.py
# Stage the newly imported applications (not apps/GenCAD) before checking Git blobs.
git add -f -- $(python -c 'import json;print(" ".join("apps/"+a["name"] for a in json.load(open("suite.json")) if a["name"]!="GenCAD"))')
python scripts/verify_gen_family_imports.py --upstreams /path/to/clean-upstreams
```

The checking script compares the staged paths, Git modes, and blob IDs against the pinned tree
and rejects undeclared differences, unexpected omissions and changed license bytes. Without
`--upstreams`, it checks staged file counts, exclusions, revision declarations and legal hashes.
The importer refuses to overwrite a previously imported directory.

## Boundaries

- This verifies **source imports**, not native executables, installers, browser builds, updater
  isolation, editor function parity, or a full UI and localization rebrand. Compatibility
  identifiers, on-disk format strings and upstream source links are not blindly changed.
- **GenSolid:** keep the 60 interface SVGs explicitly marked MIT/Apache in the upstream
  attribution. Other interface artwork is withheld under the brand/third-party terms. Its build
  and visual tests need replacement icon masters for required aliases; no passing build is claimed.
- **GenArt:** original third-party sounds, memes, some skyboxes, one motion file and animation
  renders excluded by upstream NOTICE are omitted. GEN application marks replace upstream
  marks. Any features referring to omitted media require a new permitted implementation or asset.
- None of the included upstream release scripts or updater configurations is an authorized GEN
  release workflow. The portal should label only verified hosted editors or verified downloadable
  artifacts as runnable.
