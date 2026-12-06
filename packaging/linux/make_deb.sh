#!/bin/sh
# Run from the repository root after building the release on Debian or Ubuntu.
set -eu
version=${1:?Pass the package version}
arch=$(dpkg --print-architecture)
if [ "$arch" != amd64 ]; then
    echo "Only amd64 has a bundled Python pinned in tools/fetch_python.py" >&2
    exit 1
fi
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
# A full Python with Tk and pip, so turtle works without python3-tk. PyDE
# finds it at /usr/lib/pyde/python, next to /usr/bin/pyde. The learner's
# packages go to PyDE's data folder in their home, never here.
python3 tools/fetch_python.py x86_64-unknown-linux-gnu >/dev/null
mkdir -p "$root/usr/lib/pyde"
cp -a target/python/x86_64-unknown-linux-gnu/python "$root/usr/lib/pyde/python"
rm -f "$root/usr/lib/pyde/python/.pyde-archive"
install -Dm644 "$root/usr/lib/pyde/python/LICENSE.txt" "$root/usr/share/doc/pyde/Python-LICENSE"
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
# The bundled Python is built to need only the C library, so only PyDE's own
# program is read for dependencies.
deps=$(cd "$work" && dpkg-shlibdeps -O -e"$root/usr/bin/pyde")
cat > "$root/DEBIAN/control" <<CONTROL
Package: pyde
Version: $version
Architecture: $arch
Maintainer: PyDE Rust contributors <mhasancy@users.noreply.github.com>
Depends: libvulkan1, ${deps#shlibs:Depends=}
Description: Python editor for learners
 Write Python programs, step through code and get plain-English explanations.
CONTROL
output=target/package/PyDE_${version}_${arch}.deb
dpkg-deb --root-owner-group --build "$root" "$output"
dpkg-deb --info "$output"
dpkg-deb --extract "$output" "$work/check"
test -x "$work/check/usr/bin/pyde"
"$work/check/usr/lib/pyde/python/bin/python3" -I -c 'import tkinter, turtle, ssl, sqlite3'
desktop-file-validate "$work/check/usr/share/applications/$desktop.desktop"
