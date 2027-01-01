#!/bin/sh
# Written by utilities/rivet-dev deb-source greeter from utilities/lib/debian.sh: change it there.
# install.sh DESTDIR TRIPLET: what the package installs, as the Fedora spec's %install does.
set -eu
D=$1 MA=$2
install -Dpm755 target/release/rivet-greeter $D/usr/bin/rivet-greeter
install -Dpm644 apps/rivet-greeter/data/rivet-greeter-modern.svg $D/usr/share/icons/hicolor/scalable/apps/rivet-greeter.svg
install -dm755 $D/usr/lib/tmpfiles.d
echo 'd /var/lib/rivet-greeter 1777 root root -' > $D/usr/lib/tmpfiles.d/rivet-greeter.conf
echo 'd /var/lib/rivet-greeter/.chosen 0755 _greetd _greetd -' >> $D/usr/lib/tmpfiles.d/rivet-greeter.conf
