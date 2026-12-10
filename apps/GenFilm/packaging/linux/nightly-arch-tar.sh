#!/usr/bin/env bash
# Stage the GenFilm Nightly-only handoff for the Arch packager.
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
source_tree="$1"
work="$2"
destination="$3"
basename="$4"
stage="$work/$basename"

mkdir -p "$work"
cp -R "$source_tree" "$stage"
mkdir "$stage/bin/.genfilm-nightly"
mv "$stage/bin/genfilm" "$stage/bin/.genfilm-nightly/genfilm"
cp "$here/nightly-arch-launch.sh" "$stage/bin/genfilm"
chmod 755 "$stage/bin/genfilm"
tar -C "$work" -czf "$destination/$basename.tar.gz" "$basename"
echo "wrote $destination/$basename.tar.gz"
