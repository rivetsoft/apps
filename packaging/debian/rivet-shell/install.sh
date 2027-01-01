#!/bin/sh
# Written by utilities/rivet-dev deb-source shell from utilities/lib/debian.sh: change it there.
# install.sh DESTDIR TRIPLET: what the package installs, as the Fedora spec's %install does.
set -eu
D=$1 MA=$2
install -Dpm755 target/release/rivet-shell $D/usr/bin/rivet-shell
install -Dpm644 apps/rivet-shell/data/rivet-shell-settings.desktop $D/usr/share/applications/rivet-shell-settings.desktop
install -Dpm644 apps/rivet-shell/data/rivet-shell-modern.svg $D/usr/share/icons/hicolor/scalable/apps/rivet-shell.svg
mkdir -p $D/usr/share/rivet-shell/plugins
cp -a apps/rivet-shell/data/plugins/. $D/usr/share/rivet-shell/plugins/
install -Dpm644 apps/rivet-shell/data/rivet-shell.portal $D/usr/share/xdg-desktop-portal/portals/rivet-shell.portal
install -Dpm644 apps/rivet-shell/data/org.freedesktop.impl.portal.desktop.rivetshell.service $D/usr/share/dbus-1/services/org.freedesktop.impl.portal.desktop.rivetshell.service
install -Dpm755 target/release/rivet-icons $D/usr/bin/rivet-icons
