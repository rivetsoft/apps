#!/bin/sh
# Written by utilities/rivet-dev deb-source rivetctl from utilities/lib/debian.sh: change it there.
# install.sh DESTDIR TRIPLET: what the package installs, as the Fedora spec's %install does.
set -eu
D=$1 MA=$2
install -Dpm755 target/release/rivetctl $D/usr/bin/rivetctl
install -Dpm644 apps/rivetctl/data/rivetctl-modern.svg $D/usr/share/icons/hicolor/scalable/apps/rivetctl.svg
