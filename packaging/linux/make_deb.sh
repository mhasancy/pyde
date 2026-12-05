#!/bin/sh
# Run from the repository root after building the release on Debian or Ubuntu.
set -eu
version=${1:?Pass the package version}
arch=$(dpkg --print-architecture)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
root=$work/package
desktop=io.pyde.PyDE
desktop-file-validate packaging/linux/$desktop.desktop
install -Dm755 target/release/pyde-app "$root/usr/bin/pyde"
install -Dm644 packaging/linux/$desktop.desktop "$root/usr/share/applications/$desktop.desktop"
install -Dm644 crates/pyde-app/resources/pyde.png "$root/usr/share/icons/hicolor/256x256/apps/$desktop.png"
install -Dm644 LICENSE "$root/usr/share/doc/pyde/copyright"
install -Dm644 crates/pyde-app/assets/fonts/OFL.txt "$root/usr/share/doc/pyde/JetBrainsMono-LICENSE"
mkdir -p "$root/DEBIAN" "$work/debian" target/package
cat > "$work/debian/control" <<'CONTROL'
Source: pyde
Section: devel
Priority: optional
Maintainer: PyDE Rust contributors <mhasancy@users.noreply.github.com>

Package: pyde
Architecture: any
Description: Python editor for learners
CONTROL
deps=$(cd "$work" && dpkg-shlibdeps -O -e"$root/usr/bin/pyde")
cat > "$root/DEBIAN/control" <<CONTROL
Package: pyde
Version: $version
Architecture: $arch
Maintainer: PyDE Rust contributors <mhasancy@users.noreply.github.com>
Depends: python3 (>= 3.10), libvulkan1, ${deps#shlibs:Depends=}
Description: Python editor for learners
 Write Python programs, step through code and get plain-English explanations.
CONTROL
output=target/package/PyDE_${version}_${arch}.deb
dpkg-deb --root-owner-group --build "$root" "$output"
dpkg-deb --info "$output"
dpkg-deb --extract "$output" "$work/check"
test -x "$work/check/usr/bin/pyde"
desktop-file-validate "$work/check/usr/share/applications/$desktop.desktop"
