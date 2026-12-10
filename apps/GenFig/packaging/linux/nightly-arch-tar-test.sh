#!/usr/bin/env bash
# Validate the staged Arch launcher without building or opening GenFig.
set -euo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
stage="$work/source"
dst="$work/dist"
base=genfig-0.0.1-nightly.1-linux-x86_64
mkdir -p "$stage/bin" "$dst" "$work/extract"

# A local argv + XDG recorder stands in for the compiled binaries. It never opens a UI.
cat >"$stage/bin/genfig" <<'RECORDER'
#!/bin/sh
printf 'CONFIG=%s\nDATA=%s\n' "${XDG_CONFIG_HOME:-}" "${XDG_DATA_HOME:-}"
printf '<%s>\n' "$@"
RECORDER
chmod 755 "$stage/bin/genfig"
cp "$stage/bin/genfig" "$stage/bin/genfig-cli"
# package.sh stages bin/genfig-nightly alongside bin/genfig; verify the handoff strips it.
printf '#!/bin/sh\necho stale-launcher\n' >"$stage/bin/genfig-nightly"
chmod 755 "$stage/bin/genfig-nightly"

bash "$HERE/nightly-arch-tar.sh" "$stage" "$work/stage" "$dst" "$base"
tar -xzf "$dst/$base.tar.gz" -C "$work/extract"
bin="$work/extract/$base/bin"
[[ ! -e "$bin/genfig-nightly" ]] || { echo "FAIL: Arch handoff must not contain bin/genfig-nightly" >&2; exit 1; }
# Simulate the existing Arch bin-tree copy and public launcher rename.
mkdir -p "$work/installed"
cp -R "$bin" "$work/installed/bin"
bin="$work/installed/bin"
mv "$bin/genfig" "$bin/genfig-nightly"
mv "$bin/genfig-cli" "$bin/genfig-nightly-cli"

[[ ! -e "$stage/bin/.genfig-nightly" ]]
cmp "$stage/bin/genfig" "$bin/.genfig-nightly/genfig"
cmp "$stage/bin/genfig-cli" "$bin/genfig-nightly-cli"
export HOME="$work/home with space"
unset XDG_CONFIG_HOME XDG_DATA_HOME
# The launcher starts the GUI on the Launcher's nightly-v1 profile under the per-channel data dir,
# so the profile it passes must be the one the flavor's fence accepts.
# Every argument the launcher adds, printed the way the recorder shows them.
profile_at() {
  printf -- '<--launch-profile>\n<nightly-v1>\n<--profile-root>\n<%s/profile>\n<-->' "$1"
}
expect() {
  expected="$1"
  shift
  actual=$(PATH="$bin:$PATH" genfig-nightly "$@")
  if [[ "$actual" != "$expected" ]]; then
    printf 'expected:\n%s\nactual:\n%s\n' "$expected" "$actual" >&2
    exit 1
  fi
}
expect "$(printf 'CONFIG=%s\nDATA=%s\n%s' "$HOME/.config/genfig-nightly" "$HOME/.local/share/genfig-nightly" "$(profile_at "$HOME/.local/share/genfig-nightly")")"
export XDG_CONFIG_HOME="$work/xdg config with space"
export XDG_DATA_HOME="$work/xdg data with space"
expect "$(printf 'CONFIG=%s\nDATA=%s\n%s\n<%s>\n<%s>\n' "$XDG_CONFIG_HOME/genfig-nightly" "$XDG_DATA_HOME/genfig-nightly" \
  "$(profile_at "$XDG_DATA_HOME/genfig-nightly")" 'design with spaces.genfig' '--other-name.genfig')" \
  'design with spaces.genfig' '--other-name.genfig'
# A version query is answered by the GUI itself: no profile directory is created for it.
expect "$(printf 'CONFIG=%s\nDATA=%s\n<--version>\n' "$XDG_CONFIG_HOME" "$XDG_DATA_HOME")" --version
expect "$(printf 'CONFIG=%s\nDATA=%s\n<-V>\n' "$XDG_CONFIG_HOME" "$XDG_DATA_HOME")" -V
# The Launcher's own protocol passes through untouched: never a second pair, and the caller's
# folders are left as they were.
expect "$(printf 'CONFIG=%s\nDATA=%s\n<--launch-profile>\n<nightly-v1>\n<--profile-root>\n<%s>\n<-->\n<%s>\n' \
  "$XDG_CONFIG_HOME" "$XDG_DATA_HOME" "$work/launcher profile" 'a.genfig')" \
  --launch-profile nightly-v1 --profile-root "$work/launcher profile" -- 'a.genfig'
[[ ! -e "$XDG_DATA_HOME/genfig-nightly" ]] || { echo "FAIL: a version query created the profile" >&2; exit 1; }

echo "PASS: Arch Nightly handoff starts the nightly-v1 profile and preserves launch arguments"
