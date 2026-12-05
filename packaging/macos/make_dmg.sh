#!/bin/sh
# Wraps the release build in PyDE.app and a disk image. Run on a Mac, after
# `cargo build --release`:
#
#   packaging/macos/make_dmg.sh 0.4.0 aarch64
#
# The app is signed ad hoc, not by an Apple developer account, so macOS asks
# the learner to allow it the first time.
set -eu

version=$1
arch=$2
cd "$(dirname "$0")/../.."
out=target/package
app="$out/dmg/PyDE.app"
rm -rf "$out/dmg" "$out/PyDE.iconset"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources" "$out/PyDE.iconset"

cp target/release/pyde-app "$app/Contents/MacOS/PyDE"
sed "s/@VERSION@/$version/g" packaging/macos/Info.plist > "$app/Contents/Info.plist"

python3 -c 'import sys; sys.path.insert(0, "tools"); import make_icon
open(sys.argv[1], "wb").write(make_icon.png(1024))' "$out/icon.png"
for size in 16 32 128 256 512; do
    sips -z $size $size "$out/icon.png" --out "$out/PyDE.iconset/icon_${size}x${size}.png" >/dev/null
    sips -z $((size * 2)) $((size * 2)) "$out/icon.png" --out "$out/PyDE.iconset/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "$out/PyDE.iconset" -o "$app/Contents/Resources/PyDE.icns"

codesign --force --sign - "$app"
ln -s /Applications "$out/dmg/Applications"
hdiutil create -volname PyDE -srcfolder "$out/dmg" -ov -format UDZO "$out/PyDE_${version}_${arch}.dmg"
