#!/bin/sh
# Written by utilities/rivet-dev deb-source color from utilities/lib/debian.sh: change it there.
# install.sh DESTDIR TRIPLET: what the package installs, as the Fedora spec's %install does.
set -eu
D=$1 MA=$2
install -Dpm755 target/release/rivet-color $D/usr/bin/rivet-color
install -Dpm644 apps/rivet-color/data/rivet-color.desktop $D/usr/share/applications/rivet-color.desktop
install -Dpm644 apps/rivet-color/data/rivet-color-modern.svg $D/usr/share/icons/hicolor/scalable/apps/rivet-color.svg
