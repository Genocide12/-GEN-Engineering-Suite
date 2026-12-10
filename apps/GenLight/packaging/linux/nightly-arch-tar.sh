#!/usr/bin/env bash
# Stage the GenLight Nightly-only handoff for the Arch packager.
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
source_tree="$1"
work="$2"
destination="$3"
basename="$4"
stage="$work/$basename"

mkdir -p "$work"
cp -R "$source_tree" "$stage"
mkdir "$stage/bin/.genlight-nightly"
mv "$stage/bin/genlight" "$stage/bin/.genlight-nightly/genlight"
mv "$stage/bin/genlight-cli" "$stage/bin/.genlight-nightly/genlight-cli"
cp "$here/nightly-arch-launch.sh" "$stage/bin/genlight"
cp "$here/nightly-arch-launch.sh" "$stage/bin/genlight-cli"
chmod 755 "$stage/bin/genlight" "$stage/bin/genlight-cli"

# Leave share/ at the canonical ai.storyteller.genlight IDs so arch-package.sh derives
# ai.storyteller.genlight.nightly and performs the nightly renames cleanly without double-suffixing.
# Swap the hicolor icon content to the Nightly badge under the canonical name so arch-package.sh
# renames it to ai.storyteller.genlight.nightly.png.
app_id=ai.storyteller.genlight
if [ -d "$stage/share/icons/hicolor" ]; then
  nightly_icon="$here/../../assets/app-icon/genlight-nightly.png"
  if [ -f "$nightly_icon" ]; then
    rm -rf "$stage/share/icons/hicolor"
    install -Dm644 "$nightly_icon" "$stage/share/icons/hicolor/256x256/apps/$app_id.png"
  fi
fi
tar -C "$work" -czf "$destination/$basename.tar.gz" "$basename"
echo "wrote $destination/$basename.tar.gz"
