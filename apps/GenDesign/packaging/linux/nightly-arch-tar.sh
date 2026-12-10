#!/usr/bin/env bash
# Stage the GenDesign Nightly-only handoff for the Arch packager.
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
source_tree="$1"
work="$2"
destination="$3"
basename="$4"
stage="$work/$basename"

mkdir -p "$work"
cp -R "$source_tree" "$stage"
mkdir "$stage/bin/.gendesign-nightly"
mv "$stage/bin/gendesign" "$stage/bin/.gendesign-nightly/gendesign"
cp "$here/nightly-arch-launch.sh" "$stage/bin/gendesign"
chmod 755 "$stage/bin/gendesign"
tar -C "$work" -czf "$destination/$basename.tar.gz" "$basename"
echo "wrote $destination/$basename.tar.gz"
