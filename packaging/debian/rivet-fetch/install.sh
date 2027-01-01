#!/bin/sh
# Written by utilities/rivet-dev deb-source fetch from utilities/lib/debian.sh: change it there.
# install.sh DESTDIR TRIPLET: what the package installs, as the Fedora spec's %install does.
set -eu
D=$1 MA=$2
install -Dpm755 target/release/rivetfetch $D/usr/bin/rivetfetch
install -Dpm644 apps/rivet-fetch/data/rivet-fetch-modern.svg $D/usr/share/icons/hicolor/scalable/apps/rivet-fetch.svg
