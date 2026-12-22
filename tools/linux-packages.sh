#!/bin/sh
# Mochi's Linux packages, from a built program:
#   mochi_VERSION_amd64.deb        Debian, Ubuntu, Mint (needs dpkg-deb)
#   mochi-VERSION-1.x86_64.rpm     Fedora (needs rpmbuild)
#   SHA256SUMS                     what the in-app updater checks them against
# Usage: tools/linux-packages.sh PROGRAM VERSION OUT
# DESTDIR=dir tools/linux-packages.sh PROGRAM VERSION   only lays the files out (the AUR package)
set -eu
BIN=$(readlink -f "$1"); V=$2
C=$(dirname "$(dirname "$(readlink -f "$0")")")
ID=io.github.bardiat94.Mochi
PORTAL=org.freedesktop.impl.portal

tree() {
  install -Dm755 "$BIN" "$1/usr/bin/mochi"
  install -Dm644 "$C/packaging/linux/$ID.desktop" "$1/usr/share/applications/$ID.desktop"
  install -Dm644 "$C/packaging/linux/$ID.metainfo.xml" "$1/usr/share/metainfo/$ID.metainfo.xml"
  install -Dm644 "$C/assets/mochi.svg" "$1/usr/share/icons/hicolor/scalable/apps/$ID.svg"
  install -Dm644 "$C/LICENSE" "$1/usr/share/licenses/mochi/LICENSE"
  install -Dm644 "$C/assets/THIRD-PARTY-NOTICES.txt" "$1/usr/share/licenses/mochi/THIRD-PARTY-NOTICES.txt"
  # The Open and Save dialog's backend; used only once Options (or --set-picker) names it.
  install -d "$1/usr/share/xdg-desktop-portal/portals" "$1/usr/share/dbus-1/services"
  printf '[portal]\nDBusName=%s.desktop.mochi\nInterfaces=%s.FileChooser;\n' $PORTAL $PORTAL > "$1/usr/share/xdg-desktop-portal/portals/mochi.portal"
  printf '[D-BUS Service]\nName=%s.desktop.mochi\nExec=/usr/bin/mochi --portal\n' $PORTAL > "$1/usr/share/dbus-1/services/$PORTAL.desktop.mochi.service"
  chmod 644 "$1/usr/share/xdg-desktop-portal/portals/mochi.portal" "$1/usr/share/dbus-1/services/$PORTAL.desktop.mochi.service"
}

if [ -n "${DESTDIR:-}" ]; then tree "$DESTDIR"; exit 0; fi
mkdir -p "$3"; OUT=$(readlink -f "$3")
W=$(mktemp -d); trap 'rm -rf "$W"' EXIT

R=$W/deb
tree "$R"
mkdir -p "$R/usr/share/doc/mochi" "$R/DEBIAN"
mv "$R/usr/share/licenses/mochi/LICENSE" "$R/usr/share/doc/mochi/copyright"
mv "$R/usr/share/licenses/mochi/THIRD-PARTY-NOTICES.txt" "$R/usr/share/doc/mochi/"
rm -r "$R/usr/share/licenses"
cat > "$R/DEBIAN/control" <<EOF
Package: mochi
Version: $V
Architecture: amd64
Maintainer: BardiaT94 <BardiaT94@users.noreply.github.com>
Installed-Size: $(du -sk "$R/usr" | cut -f1)
Depends: libc6 (>= 2.35), libegl1, libxkbcommon0
Recommends: libwayland-client0, libx11-6, xdg-utils, libarchive-tools, git, curl
Suggests: ffmpeg, poppler-utils, imagemagick, 7zip | p7zip-full, udisks2, gvfs, libreoffice-core
Section: utils
Priority: optional
Homepage: https://github.com/BardiaT94/Mochi
Description: Calm file manager with split panels and deep search
 Mochi shows two folders side by side, searches every subfolder and inside
 documents, previews files beside the list, and keeps a terminal under your
 files that follows the folder you are in.
EOF
dpkg-deb --root-owner-group -Zxz --build "$R" "$OUT/mochi_${V}_amd64.deb"

R=$W/rpm
mkdir -p "$R/SOURCES" "$R/SPECS"
tree "$R/SOURCES/root"
cat > "$R/SPECS/mochi.spec" <<EOF
%global debug_package %{nil}
%global __os_install_post %{nil}
%define _build_id_links none
Name: mochi
Version: $V
Release: 1
Summary: Calm file manager with split panels and deep search
License: GPL-3.0-or-later
URL: https://github.com/BardiaT94/Mochi
AutoReqProv: no
Requires: libc.so.6()(64bit), libEGL.so.1()(64bit), libxkbcommon.so.0()(64bit)
Recommends: /usr/bin/xdg-open, /usr/bin/bsdtar, /usr/bin/git, /usr/bin/curl
Suggests: /usr/bin/ffmpeg, /usr/bin/pdftoppm, /usr/bin/udisksctl

%description
Mochi shows two folders side by side, searches every subfolder and inside
documents, previews files beside the list, and keeps a terminal under your
files that follows the folder you are in.

%install
mkdir -p %{buildroot}
cp -a %{_sourcedir}/root/. %{buildroot}/

%files
/usr/bin/mochi
/usr/share/applications/$ID.desktop
/usr/share/icons/hicolor/scalable/apps/$ID.svg
/usr/share/metainfo/$ID.metainfo.xml
/usr/share/xdg-desktop-portal/portals/mochi.portal
/usr/share/dbus-1/services/$PORTAL.desktop.mochi.service
%license /usr/share/licenses/mochi/LICENSE
%license /usr/share/licenses/mochi/THIRD-PARTY-NOTICES.txt
EOF
rpmbuild --quiet -bb --define "_topdir $R" --target x86_64-linux "$R/SPECS/mochi.spec"
cp "$R"/RPMS/x86_64/mochi-*.rpm "$OUT/mochi-$V-1.x86_64.rpm"
(cd "$OUT" && sha256sum "mochi_${V}_amd64.deb" "mochi-$V-1.x86_64.rpm" > SHA256SUMS && cat SHA256SUMS)
