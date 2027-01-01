#!/bin/sh
# Written by utilities/rivet-dev deb-source ftp from utilities/lib/debian.sh: change it there.
# install.sh DESTDIR TRIPLET: what the package installs, as the Fedora spec's %install does.
set -eu
D=$1 MA=$2
install -Dpm755 target/release/rivet-ftp $D/usr/bin/rivet-ftp
install -Dpm644 apps/rivet-ftp/data/rivet-ftp.desktop $D/usr/share/applications/rivet-ftp.desktop
install -Dpm644 apps/rivet-ftp/data/rivet-ftp-modern.svg $D/usr/share/icons/hicolor/scalable/apps/rivet-ftp.svg
