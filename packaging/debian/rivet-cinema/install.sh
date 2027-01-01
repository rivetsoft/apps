#!/bin/sh
# Written by utilities/rivet-dev deb-source cinema from utilities/lib/debian.sh: change it there.
# install.sh DESTDIR TRIPLET: what the package installs, as the Fedora spec's %install does.
set -eu
D=$1 MA=$2
install -Dpm755 target/release/rivet-cinema $D/usr/bin/rivet-cinema
install -Dpm644 apps/rivet-cinema/data/rivet-cinema.desktop $D/usr/share/applications/rivet-cinema.desktop
install -Dpm644 apps/rivet-cinema/data/rivet-cinema-modern.svg $D/usr/share/icons/hicolor/scalable/apps/rivet-cinema.svg
