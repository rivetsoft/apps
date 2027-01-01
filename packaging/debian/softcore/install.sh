#!/bin/sh
# Written by utilities/rivet-dev deb-source softcore from utilities/lib/debian.sh: change it there.
# install.sh DESTDIR TRIPLET: what the package installs, as the Fedora spec's %install does.
set -eu
D=$1 MA=$2
install -Dpm755 target/release/softcore $D/usr/bin/softcore
install -Dpm644 apps/softcore/data/softcore-modern.svg $D/usr/share/icons/hicolor/scalable/apps/softcore.svg
install -Dpm644 apps/softcore/data/softcore-session.target $D/usr/lib/systemd/user/softcore-session.target
install -Dpm644 apps/softcore/data/softcore.portal $D/usr/share/xdg-desktop-portal/portals/softcore.portal
install -Dpm644 apps/softcore/data/softcore-portals.conf $D/usr/share/xdg-desktop-portal/softcore-portals.conf
sed '/^# Written by /d' apps/softcore/data/softcore-session > softcore-session.sh
install -Dpm755 softcore-session.sh $D/usr/bin/softcore-session
sed -e 's#/usr/local/bin/softcore-session#/usr/bin/softcore-session#' -e '/^X-Rivet-Welcome=/d' apps/softcore/data/softcore-session.desktop > softcore.desktop
install -Dpm644 softcore.desktop $D/usr/share/wayland-sessions/softcore.desktop
install -Dpm755 target/release/rivet-cursors $D/usr/bin/rivet-cursors
target/release/rivet-cursors install --to $D/usr/share/icons
