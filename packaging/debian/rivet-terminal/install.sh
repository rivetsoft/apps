#!/bin/sh
# Written by utilities/rivet-dev deb-source terminal from utilities/lib/debian.sh: change it there.
# install.sh DESTDIR TRIPLET: what the package installs, as the Fedora spec's %install does.
set -eu
D=$1 MA=$2
install -Dpm755 target/release/rivet-terminal $D/usr/bin/rivet-terminal
install -Dpm644 apps/rivet-terminal/data/rivet-terminal.desktop $D/usr/share/applications/rivet-terminal.desktop
install -Dpm644 apps/rivet-terminal/data/rivet-terminal-modern.svg $D/usr/share/icons/hicolor/scalable/apps/rivet-terminal.svg
