#!/usr/bin/env bash
# Validate the staged Arch launcher without building or opening GenVector.
set -euo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
stage="$work/source"
dst="$work/dist"
base=genvector-0.0.1-nightly.1-linux-x86_64
mkdir -p "$stage/bin" "$dst" "$work/extract"

# A local argv/env recorder stands in for the compiled binaries. It never opens a UI. The shape is
# the one package.sh stages for the handoff: the GUI as `bin/genvector-bin` and the launcher as
# `bin/genvector`.
cat >"$stage/bin/genvector-bin" <<'RECORDER'
#!/bin/sh
printf 'CONFIG=<%s>\n' "${GENVECTOR_CONFIG_DIR:-}"
for arg in "$@"; do
  printf '<%s>\n' "$arg"
done
RECORDER
chmod 755 "$stage/bin/genvector-bin"
cp "$stage/bin/genvector-bin" "$stage/bin/genvector-cli"
cp "$HERE/nightly-launch.sh" "$stage/bin/genvector"
chmod 755 "$stage/bin/genvector"

bash "$HERE/nightly-arch-tar.sh" "$stage" "$work/stage" "$dst" "$base"
tar -xzf "$dst/$base.tar.gz" -C "$work/extract"
bin="$work/extract/$base/bin"
# The standard Nightly layout: `bin/genvector` is the launcher and `bin/.genvector-nightly/
# genvector-bin` the GUI it starts.
cmp "$HERE/nightly-launch.sh" "$bin/genvector"
cmp "$stage/bin/genvector-bin" "$bin/.genvector-nightly/genvector-bin"
[[ ! -e "$bin/genvector-bin" ]]
# Simulate the existing Arch bin-tree copy and public launcher rename.
mkdir -p "$work/installed"
cp -R "$bin" "$work/installed/bin"
bin="$work/installed/bin"
mv "$bin/genvector" "$bin/genvector-nightly"
mv "$bin/genvector-cli" "$bin/genvector-nightly-cli"

[[ ! -e "$stage/bin/.genvector-nightly" ]]
cmp "$HERE/nightly-launch.sh" "$bin/genvector-nightly"
cmp "$stage/bin/genvector-bin" "$bin/.genvector-nightly/genvector-bin"
cmp "$stage/bin/genvector-cli" "$bin/genvector-nightly-cli"
export HOME="$work/home with space"
unset XDG_DATA_HOME GENVECTOR_CONFIG_DIR
expect() {
  expected="$1"
  shift
  actual=$(PATH="$bin:$PATH" genvector-nightly "$@")
  if [[ "$actual" != "$expected" ]]; then
    printf 'expected:\n%s\nactual:\n%s\n' "$expected" "$actual" >&2
    exit 1
  fi
}
# The launcher hands the GUI its channel's profile (the Launcher's own protocol), and everything it
# was given becomes a file after `--`, even a name that looks like an option.
expect "$(printf 'CONFIG=<>\n<--launch-profile>\n<nightly-v1>\n<--profile-root>\n<%s>\n<-->\n' "$HOME/.local/share/genvector-nightly")"
export XDG_DATA_HOME="$work/xdg with space"
expect "$(printf 'CONFIG=<>\n<--launch-profile>\n<nightly-v1>\n<--profile-root>\n<%s>\n<-->\n<%s>\n<%s>\n' \
  "$XDG_DATA_HOME/genvector-nightly" 'drawing with spaces.svg' '--other-name.svg')" \
  'drawing with spaces.svg' '--other-name.svg'
# A version or help query reaches the GUI without a profile: it answers before any root exists.
expect "$(printf 'CONFIG=<>\n<--version>\n')" --version
expect "$(printf 'CONFIG=<>\n<-V>\n')" -V
expect "$(printf 'CONFIG=<>\n<--help>\n')" --help
# The Launcher's own invocation passes through untouched, and a caller-written delimiter is not doubled.
expect "$(printf 'CONFIG=<>\n<--launch-profile>\n<nightly-v1>\n<--profile-root>\n<%s>\n<--version>\n' "$work/launcher root")" \
  --launch-profile nightly-v1 --profile-root "$work/launcher root" --version
expect "$(printf 'CONFIG=<>\n<--launch-profile>\n<nightly-v1>\n<--profile-root>\n<%s>\n<-->\n<%s>\n' \
  "$XDG_DATA_HOME/genvector-nightly" 'sample.svg')" -- sample.svg
# A GENVECTOR_CONFIG_DIR in the caller's environment is not turned into the profile: the launcher
# passes it through untouched, and the nightly build then refuses that variable.
unset XDG_DATA_HOME
GENVECTOR_CONFIG_DIR="$work/explicit with space" \
  expect "$(printf 'CONFIG=<%s>\n<--launch-profile>\n<nightly-v1>\n<--profile-root>\n<%s>\n<-->\n<%s>\n' "$work/explicit with space" "$HOME/.local/share/genvector-nightly" 'sample.svg')" sample.svg

echo "PASS: Arch Nightly handoff passes the nightly profile and preserves launch arguments"
