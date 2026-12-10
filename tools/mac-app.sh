#!/bin/sh
# Mochi for macOS, built on a Mac: tools/mac-app.sh [out-dir]   (default dist-mac/)
#
#   dist-mac/Mochi.app                 the app, ad-hoc signed (no Apple developer account)
#   dist-mac/Mochi-macos.zip(.sha256)  the app zipped: what Mochi's updater downloads
#   dist-mac/Mochi.dmg(.sha256)        the app and a link to Applications, to install by hand
#
# Universal (Apple silicon and Intel) by default; MAC_ARCH=native builds this Mac's only,
# quicker while working on it. Needs Rust (rustup) with the targets
# aarch64-apple-darwin and x86_64-apple-darwin, and Xcode's command line tools
# (xcode-select --install) for lipo, codesign and hdiutil.
set -eu
cd "$(dirname "$0")/.."
OUT=${1:-dist-mac}
v=$(cat MOCHI_VERSION)
app=$OUT/Mochi.app
rm -rf "$OUT"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
if [ "${MAC_ARCH:-universal}" = native ]; then
  cargo build --locked --release
  cp target/release/maia "$app/Contents/MacOS/mochi"
else
  for t in aarch64-apple-darwin x86_64-apple-darwin; do
    rustup target add "$t" > /dev/null 2>&1 || true
    cargo build --locked --release --target "$t"
  done
  lipo -create -output "$app/Contents/MacOS/mochi" target/aarch64-apple-darwin/release/maia target/x86_64-apple-darwin/release/maia
fi
sed "s/@VERSION@/$v/g" packaging/macos/Info.plist > "$app/Contents/Info.plist"
printf 'APPL????' > "$app/Contents/PkgInfo"
cp assets/mochi.icns "$app/Contents/Resources/mochi.icns"
cp assets/fonts/OFL.txt "$app/Contents/Resources/FONTS-LICENSE.txt"
cp LICENSE "$app/Contents/Resources/LICENSE.txt"
# Ad-hoc: Apple silicon runs nothing unsigned. Gatekeeper still asks once ("Open Anyway").
codesign --force --deep --sign - "$app"
"$app/Contents/MacOS/mochi" --version
(cd "$OUT" && ditto -c -k --keepParent Mochi.app Mochi-macos.zip && shasum -a 256 Mochi-macos.zip > Mochi-macos.zip.sha256)
stage=$OUT/dmg
mkdir -p "$stage"
cp -R "$app" "$stage/"
ln -s /Applications "$stage/Applications"
hdiutil create -quiet -volname "Mochi $v" -srcfolder "$stage" -ov -format UDZO "$OUT/Mochi.dmg"
rm -rf "$stage"
(cd "$OUT" && shasum -a 256 Mochi.dmg > Mochi.dmg.sha256)
ls -l "$OUT"
