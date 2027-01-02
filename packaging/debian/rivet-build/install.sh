#!/bin/sh
# Written by utilities/rivet-dev deb-source build from utilities/lib/debian.sh: change it there.
# install.sh DESTDIR TRIPLET: what the package installs, as the Fedora spec's %install does.
set -eu
D=$1 MA=$2
install -Dpm755 target/release/rivet-build $D/usr/bin/rivet-build
install -Dpm644 apps/rivet-build/data/rivet-build-modern.svg $D/usr/share/icons/hicolor/scalable/apps/rivet-build.svg
ln -s rivet-build $D/usr/bin/rivet
