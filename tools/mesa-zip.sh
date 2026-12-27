#!/bin/sh
# mesa-zip.sh MESA_7Z OUT.zip: Mesa's software OpenGL as Mochi downloads it on a PC that
# needs it (src/win/softgl.rs). Prints the zip's SHA-256, which the build takes in as
# MOCHI_MESA_SHA256.
set -e
C=$(dirname "$(dirname "$(readlink -f "$0")")")
in=$(readlink -f "$1"); out=$(readlink -f "$2")
T=$(mktemp -d)
trap 'rm -rf "$T"' EXIT
7z e -o"$T" "$in" x64/opengl32.dll x64/libgallium_wgl.dll > /dev/null
cp "$C/tools/MESA-LICENSE.txt" "$T/"
rm -f "$out"
(cd "$T" && 7z a -tzip -mx=9 -bd -bso0 "$out" opengl32.dll libgallium_wgl.dll MESA-LICENSE.txt)
sha256sum "$out" | cut -d' ' -f1
