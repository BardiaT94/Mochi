#!/bin/sh
# Windows release build, cross-compiled from Linux (needs mingw-w64-gcc, 7z and the
# x86_64-pc-windows-gnu Rust target). Leaves dist-win/:
#   mochi.exe                 the app
# and mochi-software-gl.zip, Mesa's software OpenGL (llvmpipe) from MESA_7Z, which the app
# downloads from its release on a PC with no usable OpenGL (src/win/softgl.rs).
# MESA_7Z: mesa3d-<ver>-release-mingw.7z from github.com/pal1000/mesa-dist-win/releases
# (the MSVC package has no OpenGL driver). Without it the app never offers the download.
# Then MochiSetup.exe (packaging/windows/mochi.nsi) with makensis: the system's, else
# NSIS_DIR's makensis.exe (the NSIS zip from nsis.sourceforge.io) under Wine. Without
# either the installer is left out.
set -e
C=$(dirname "$(dirname "$(readlink -f "$0")")")
cd "$C"
rm -f mochi-software-gl.zip
if [ -n "$MESA_7Z" ]; then
  MOCHI_MESA_SHA256=$(sh tools/mesa-zip.sh "$MESA_7Z" mochi-software-gl.zip)
  export MOCHI_MESA_SHA256
fi
cargo build --release --target x86_64-pc-windows-gnu
rm -rf dist-win
mkdir -p dist-win
cp target/x86_64-pc-windows-gnu/release/maia.exe dist-win/mochi.exe
cp assets/fonts/OFL.txt dist-win/FONTS-LICENSE.txt
du -sh dist-win
VERSION=$(cat MOCHI_VERSION)
rm -f MochiSetup.exe
if command -v makensis > /dev/null; then
  makensis -V2 -DVERSION="$VERSION" packaging/windows/mochi.nsi
elif [ -n "$NSIS_DIR" ]; then
  WINEDEBUG=-all wine "$NSIS_DIR/makensis.exe" /V2 /DVERSION="$VERSION" "$(winepath -w packaging/windows/mochi.nsi)"
else
  echo "no makensis and no NSIS_DIR: MochiSetup.exe left out"
fi
if [ -f MochiSetup.exe ]; then du -sh MochiSetup.exe; fi
