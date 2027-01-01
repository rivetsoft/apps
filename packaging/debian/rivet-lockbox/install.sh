#!/bin/sh
# Written by utilities/rivet-dev deb-source lockbox from utilities/lib/debian.sh: change it there.
# install.sh DESTDIR TRIPLET: what the package installs, as the Fedora spec's %install does.
set -eu
D=$1 MA=$2
install -Dpm755 target/release/rivet-lockbox $D/usr/bin/rivet-lockbox
install -Dpm644 apps/rivet-lockbox/data/rivet-lockbox-modern.svg $D/usr/share/icons/hicolor/scalable/apps/rivet-lockbox.svg
install -Dpm755 target/release/libpam_rivet_lockbox.so $D/usr/lib/$MA/security/pam_rivet_lockbox.so
install -Dpm644 apps/rivet-lockbox/data/rivet-lockbox.service $D/usr/lib/systemd/user/rivet-lockbox.service
install -dm755 $D/usr/lib/systemd/user/softcore-session.target.wants
ln -s ../rivet-lockbox.service $D/usr/lib/systemd/user/softcore-session.target.wants/rivet-lockbox.service
install -Dpm644 apps/rivet-lockbox/data/org.rivetsoft.Lockbox1.service $D/usr/share/dbus-1/services/org.rivetsoft.Lockbox1.service
install -Dpm644 apps/rivet-lockbox/data/rivet-lockbox.portal $D/usr/share/xdg-desktop-portal/portals/rivet-lockbox.portal
# pam-auth-update's profile for the PAM lines (debian/rivet-lockbox.postinst).
install -Dpm644 debian/pam-configs/rivet-lockbox $D/usr/share/pam-configs/rivet-lockbox
