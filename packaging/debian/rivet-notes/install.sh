#!/bin/sh
# Written by utilities/rivet-dev deb-source notes from utilities/lib/debian.sh: change it there.
# install.sh DESTDIR TRIPLET: what the package installs, as the Fedora spec's %install does.
set -eu
D=$1 MA=$2
install -Dpm755 target/release/rivet-notes $D/usr/bin/rivet-notes
install -Dpm644 apps/rivet-notes/data/rivet-notes.desktop $D/usr/share/applications/rivet-notes.desktop
install -Dpm644 apps/rivet-notes/data/rivet-notes-modern.svg $D/usr/share/icons/hicolor/scalable/apps/rivet-notes.svg
mkdir -p $D/usr/share/rivet-shell/plugins
cp -a apps/rivet-notes/data/plugins/. $D/usr/share/rivet-shell/plugins/
