#!/bin/sh
# Written by utilities/rivet-dev deb-source longshot from utilities/lib/debian.sh: change it there.
# install.sh DESTDIR TRIPLET: what the package installs, as the Fedora spec's %install does.
set -eu
D=$1 MA=$2
install -Dpm755 target/release/rivet-longshot $D/usr/bin/rivet-longshot
install -Dpm644 apps/rivet-longshot/data/rivet-longshot.desktop $D/usr/share/applications/rivet-longshot.desktop
install -Dpm644 apps/rivet-longshot/data/rivet-longshot-modern.svg $D/usr/share/icons/hicolor/scalable/apps/rivet-longshot.svg
