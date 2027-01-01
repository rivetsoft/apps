#!/bin/sh
# Written by utilities/rivet-dev deb-source edit from utilities/lib/debian.sh: change it there.
# install.sh DESTDIR TRIPLET: what the package installs, as the Fedora spec's %install does.
set -eu
D=$1 MA=$2
install -Dpm755 target/release/rivet-edit $D/usr/bin/rivet-edit
install -Dpm644 apps/rivet-edit/data/rivet-edit.desktop $D/usr/share/applications/rivet-edit.desktop
install -Dpm644 apps/rivet-edit/data/rivet-edit-modern.svg $D/usr/share/icons/hicolor/scalable/apps/rivet-edit.svg
mkdir -p $D/usr/share/rivet-shell/plugins
cp -a apps/rivet-edit/data/plugins/. $D/usr/share/rivet-shell/plugins/
