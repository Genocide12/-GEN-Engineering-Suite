#!/usr/bin/env bash
# Stage the GenPDF Nightly-only handoff for the Arch packager.
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
source_tree="$1"
work="$2"
destination="$3"
basename="$4"
stage="$work/$basename"

mkdir -p "$work"
cp -R "$source_tree" "$stage"
mkdir "$stage/bin/.genpdf-nightly"
mv "$stage/bin/genpdf" "$stage/bin/.genpdf-nightly/genpdf"
cp "$here/nightly-arch-launch.sh" "$stage/bin/genpdf"
chmod 755 "$stage/bin/genpdf"
# Keep OCR models under share/genpdf-nightly so the Arch nightly package can install
# side-by-side with stable ai.storyteller.genpdf without file conflicts on /usr/share/genpdf.
if [[ -d "$stage/share/genpdf" ]]; then
  mv "$stage/share/genpdf" "$stage/share/genpdf-nightly"
fi
tar -C "$work" -czf "$destination/$basename.tar.gz" "$basename"
echo "wrote $destination/$basename.tar.gz"
