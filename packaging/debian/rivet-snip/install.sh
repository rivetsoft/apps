#!/bin/sh
# Written by utilities/rivet-dev deb-source snip from utilities/lib/debian.sh: change it there.
# install.sh DESTDIR TRIPLET: what the package installs, as the Fedora spec's %install does.
set -eu
D=$1 MA=$2
install -Dpm755 target/release/rivet-snip $D/usr/bin/rivet-snip
install -Dpm644 apps/rivet-snip/data/rivet-snip.desktop $D/usr/share/applications/rivet-snip.desktop
install -Dpm644 apps/rivet-snip/data/rivet-snip-modern.svg $D/usr/share/icons/hicolor/scalable/apps/rivet-snip.svg
