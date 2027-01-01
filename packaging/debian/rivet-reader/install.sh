#!/bin/sh
# Written by utilities/rivet-dev deb-source reader from utilities/lib/debian.sh: change it there.
# install.sh DESTDIR TRIPLET: what the package installs, as the Fedora spec's %install does.
set -eu
D=$1 MA=$2
install -Dpm755 target/release/rivet-reader $D/usr/bin/rivet-reader
install -Dpm644 apps/rivet-reader/data/rivet-reader.desktop $D/usr/share/applications/rivet-reader.desktop
install -Dpm644 apps/rivet-reader/data/rivet-reader-modern.svg $D/usr/share/icons/hicolor/scalable/apps/rivet-reader.svg
install -Dpm755 pdfium/lib/libpdfium.so $D/usr/lib/rivet-reader/libpdfium.so
mkdir -p $D/usr/share/doc/rivet-reader/pdfium
install -pm644 pdfium/LICENSE $D/usr/share/doc/rivet-reader/pdfium/pdfium-binaries.txt
install -pm644 pdfium/licenses/* $D/usr/share/doc/rivet-reader/pdfium/
