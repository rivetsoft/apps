#!/bin/sh
# Written by utilities/rivet-dev deb-source vice from utilities/lib/debian.sh: change it there.
# install.sh DESTDIR TRIPLET: what the package installs, as the Fedora spec's %install does.
set -eu
D=$1 MA=$2
install -Dpm755 target/release/rivet-vice $D/usr/bin/rivet-vice
install -Dpm644 apps/rivet-vice/data/rivet-vice.desktop $D/usr/share/applications/rivet-vice.desktop
install -Dpm644 apps/rivet-vice/data/rivet-vice-modern.svg $D/usr/share/icons/hicolor/scalable/apps/rivet-vice.svg
