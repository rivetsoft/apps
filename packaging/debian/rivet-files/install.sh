#!/bin/sh
# Written by utilities/rivet-dev deb-source files from utilities/lib/debian.sh: change it there.
# install.sh DESTDIR TRIPLET: what the package installs, as the Fedora spec's %install does.
set -eu
D=$1 MA=$2
install -Dpm755 target/release/rivet-files $D/usr/bin/rivet-files
install -Dpm644 apps/rivet-files/data/rivet-files.desktop $D/usr/share/applications/rivet-files.desktop
mkdir -p $D/usr/share/icons
cp -a apps/rivet-files/data/icons/hicolor $D/usr/share/icons/
mkdir -p $D/usr/share/rivet-shell/plugins
cp -a apps/rivet-files/data/plugins/. $D/usr/share/rivet-shell/plugins/
install -Dpm644 apps/rivet-files/data/rivet.portal $D/usr/share/xdg-desktop-portal/portals/rivet.portal
install -Dpm644 apps/rivet-files/data/org.freedesktop.impl.portal.desktop.rivet.service $D/usr/share/dbus-1/services/org.freedesktop.impl.portal.desktop.rivet.service
