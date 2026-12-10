#!/usr/bin/env bash
# Integration fixture: real DEB/RPM archives, with no Rust compilation or signing key.
set -euo pipefail
bash "$(dirname "$0")/flatpak-update-test.sh"
script="$(realpath "$(dirname "$0")/package.sh")"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
cd "$work"
mkdir -p crates/desktop/genart target/x86_64-unknown-linux-gnu/release/bundle/{deb,rpm,appimage}
printf '{"version":"0.42.0"}\n' > crates/desktop/genart/tauri.conf.json
mkdir -p stage/{DEBIAN,usr/bin,usr/share/applications}
cp /bin/true stage/usr/bin/genart
printf '[Desktop Entry]\nType=Application\nName=GenArt\nExec=genart\n' > stage/usr/share/applications/GenArt.desktop
cat > stage/DEBIAN/control <<'CONTROL'
Package: genart
Version: 0.42.0
Architecture: amd64
Maintainer: Fixture <fixture@example.invalid>
Description: Packaging fixture
CONTROL
dpkg-deb --build stage target/x86_64-unknown-linux-gnu/release/bundle/deb/GenArt.deb
mkdir -p rpmbuild/{BUILD,RPMS,SOURCES,SPECS,SRPMS}
cat > rpmbuild/SPECS/genart.spec <<'SPEC'
Name: genart
Version: 0.42.0
Release: 1
Summary: Packaging fixture
License: MIT
%description
Packaging fixture
%install
mkdir -p %{buildroot}/usr/bin
cp /bin/true %{buildroot}/usr/bin/genart
%files
/usr/bin/genart
SPEC
rpmbuild --define "_topdir $work/rpmbuild" -bb rpmbuild/SPECS/genart.spec
find rpmbuild/RPMS -name '*.rpm' -exec cp {} target/x86_64-unknown-linux-gnu/release/bundle/rpm/ \;
printf 'appimage fixture\n' > target/x86_64-unknown-linux-gnu/release/bundle/appimage/GenArt.AppImage
"$script" x86_64 x86_64-unknown-linux-gnu
for format in deb rpm AppImage AppImage.zsync tar.gz; do [[ -s "dist/release/genart-0.42.0-linux-x86_64.$format" ]]; done
mkdir unpacked
tar -xzf dist/release/genart-0.42.0-linux-x86_64.tar.gz -C unpacked
[[ -x unpacked/genart-0.42.0-linux-x86_64/bin/genart ]]
[[ -f unpacked/genart-0.42.0-linux-x86_64/share/applications/ai.genart.app.desktop ]]
rm target/x86_64-unknown-linux-gnu/release/bundle/rpm/*.rpm
if "$script" x86_64 x86_64-unknown-linux-gnu; then
  echo 'Packaging accepted a missing RPM' >&2
  exit 1
fi
echo 'Package integration checks passed'
