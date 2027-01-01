#!/bin/sh
# Written by utilities/rivet-dev deb-source manager from utilities/lib/debian.sh: change it there.
# install.sh DESTDIR TRIPLET: what the package installs, as the Fedora spec's %install does.
set -eu
D=$1 MA=$2
install -Dpm755 target/release/rivet-manager $D/usr/bin/rivet-manager
install -Dpm644 apps/rivet-manager/data/rivet-manager.desktop $D/usr/share/applications/rivet-manager.desktop
install -Dpm644 apps/rivet-manager/data/rivet-manager-modern.svg $D/usr/share/icons/hicolor/scalable/apps/rivet-manager.svg
