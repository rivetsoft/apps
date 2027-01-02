#!/bin/sh
# Written by utilities/rivet-dev deb-source tui from utilities/lib/debian.sh: change it there.
# install.sh DESTDIR TRIPLET: what the package installs, as the Fedora spec's %install does.
set -eu
D=$1 MA=$2
install -Dpm755 target/release/rivet-tui $D/usr/bin/rivet-tui
install -Dpm644 apps/rivet-tui/data/rivet-tui-modern.svg $D/usr/share/icons/hicolor/scalable/apps/rivet-tui.svg
ln -s rivet-tui $D/usr/bin/rivetctl
