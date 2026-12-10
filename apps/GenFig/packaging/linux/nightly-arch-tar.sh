#!/usr/bin/env bash
# Stage the GenFig Nightly-only handoff for the Arch packager.
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
source_tree="$1"
work="$2"
destination="$3"
basename="$4"
stage="$work/$basename"

mkdir -p "$work"
cp -R "$source_tree" "$stage"
# package.sh stages bin/genfig-nightly alongside bin/genfig for tar/AppImage; remove it from
# the Arch handoff so arch-package.sh can rename bin/genfig -> bin/genfig-nightly cleanly.
rm -f "$stage/bin/genfig-nightly"
mkdir "$stage/bin/.genfig-nightly"
mv "$stage/bin/genfig" "$stage/bin/.genfig-nightly/genfig"
awk -v real='"$(dirname "$0")/.genfig-nightly/genfig"' '{ gsub(/@REAL_BIN@/, real); print }' \
  "$here/nightly-package-launch.sh" >"$stage/bin/genfig"
chmod 755 "$stage/bin/genfig"
tar -C "$work" -czf "$destination/$basename.tar.gz" "$basename"
echo "wrote $destination/$basename.tar.gz"
