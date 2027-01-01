#!/bin/sh
# Written by utilities/rivet-dev deb-source calendar from utilities/lib/debian.sh: change it there.
# install.sh DESTDIR TRIPLET: what the package installs, as the Fedora spec's %install does.
set -eu
D=$1 MA=$2
install -Dpm755 target/release/rivet-calendar $D/usr/bin/rivet-calendar
install -Dpm644 apps/rivet-calendar/data/rivet-calendar.desktop $D/usr/share/applications/rivet-calendar.desktop
install -Dpm644 apps/rivet-calendar/data/rivet-calendar-modern.svg $D/usr/share/icons/hicolor/scalable/apps/rivet-calendar.svg
