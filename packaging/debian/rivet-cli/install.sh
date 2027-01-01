#!/bin/sh
# Written by utilities/rivet-dev deb-source cli from utilities/lib/debian.sh: change it there.
# install.sh DESTDIR TRIPLET: what the package installs, as the Fedora spec's %install does.
set -eu
D=$1 MA=$2
install -Dpm755 target/release/rivet $D/usr/bin/rivet
install -Dpm644 apps/rivet-cli/data/rivet-cli-modern.svg $D/usr/share/icons/hicolor/scalable/apps/rivet-cli.svg
