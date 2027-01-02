# Written by utilities/rivet-dev fedora-spec shell from utilities/lib/fedora.sh: change it there.
%global tag rivet-shell-v0.16.0
%global top apps-rivet-shell-v0.16.0
# Built with the workspace's release profile, which has no debug info to split out.
%global debug_package %{nil}
# C code in crates is linked by rustc, which can't read GCC's LTO objects.
%global _lto_cflags %{nil}
%global _target_dir target

Name:           rivet-shell
Version:        0.16.0
Release:        1%{?dist}
Summary:        A panel, dock, launcher, widgets and wallpaper for Wayland desktops
License:        MIT OR Apache-2.0
URL:            https://github.com/rivetsoft/apps
Source0:        https://github.com/rivetsoft/apps/archive/refs/tags/%{tag}.tar.gz#/%{name}_%{version}.orig.tar.gz
# Every crate it builds with, from cargo vendor: fedora-srpm makes it (docs/fedora.md).
Source1:        %{name}_%{version}.orig-vendor.tar.xz
ExclusiveArch:  x86_64 aarch64

BuildRequires:  cargo >= 1.95
BuildRequires:  rust >= 1.95
BuildRequires:  gcc
BuildRequires:  pkgconfig
BuildRequires:  pkgconfig(xkbcommon)
BuildRequires:  pam-devel
%if 0%{?suse_version}
Requires:       fontconfig
Requires:       libwayland-client.so.0()(64bit)
Requires:       libwayland-cursor.so.0()(64bit)
Requires:       libwayland-egl.so.1()(64bit)
Requires:       libxkbcommon.so.0()(64bit)
Requires:       libxkbcommon-x11.so.0()(64bit)
Requires:       libxcb.so.1()(64bit)
Requires:       libX11.so.6()(64bit)
Requires:       libXcursor.so.1()(64bit)
Requires:       libXi.so.6()(64bit)
Requires:       libXrandr.so.2()(64bit)
Requires:       libEGL.so.1()(64bit)
Requires:       libGLX.so.0()(64bit)
Requires:       libEGL_mesa.so.0()(64bit)
%else
Requires:       hicolor-icon-theme
Requires:       fontconfig
Requires:       libwayland-client
Requires:       libwayland-cursor
Requires:       libwayland-egl
Requires:       libxkbcommon
Requires:       libxkbcommon-x11
Requires:       libxcb
Requires:       libX11
Requires:       libXcursor
Requires:       libXi
Requires:       libXrandr
Requires:       libglvnd-egl
Requires:       libglvnd-glx
Requires:       mesa-libEGL
%endif
Suggests:       matugen
Suggests:       wl-clipboard
Suggests:       playerctl
Suggests:       wireplumber
Suggests:       pulseaudio-utils
Suggests:       upower
Suggests:       NetworkManager
Suggests:       bluez
Suggests:       power-profiles-daemon
Suggests:       polkit
%if 0%{?suse_version}
BuildRequires:  hicolor-icon-theme
BuildRequires:  dbus-1-common
Requires:       hicolor-icon-theme
Requires:       dbus-1-common
%endif

%description
A panel, dock, launcher, quick settings, notifications, widgets and a lock screen, all in
colors made from your wallpaper. Runs on Softcore, niri, Hyprland or Sway.

%prep
%autosetup -n %{top} -a 1
mkdir -p .cargo
cat vendor/.vendor-config.toml >> .cargo/config.toml

%build
export CARGO_HOME=$PWD/.cargo-home
cargo build --frozen --offline --release -j %{_smp_build_ncpus} -p rivet-shell -p rivet-icons

%install
install -Dpm755 %{_target_dir}/release/rivet-shell %{buildroot}%{_bindir}/rivet-shell
install -Dpm644 apps/rivet-shell/data/rivet-shell-settings.desktop %{buildroot}%{_datadir}/applications/rivet-shell-settings.desktop
install -Dpm644 apps/rivet-shell/data/rivet-shell-modern.svg %{buildroot}%{_datadir}/icons/hicolor/scalable/apps/rivet-shell.svg
mkdir -p %{buildroot}%{_datadir}/rivet-shell/plugins
cp -a apps/rivet-shell/data/plugins/. %{buildroot}%{_datadir}/rivet-shell/plugins/
install -Dpm644 apps/rivet-shell/data/rivet-shell.portal %{buildroot}%{_datadir}/xdg-desktop-portal/portals/rivet-shell.portal
install -Dpm644 apps/rivet-shell/data/org.freedesktop.impl.portal.desktop.rivetshell.service %{buildroot}%{_datadir}/dbus-1/services/org.freedesktop.impl.portal.desktop.rivetshell.service
install -Dpm755 %{_target_dir}/release/rivet-icons %{buildroot}%{_bindir}/rivet-icons
%files
%license LICENSE-MIT LICENSE-APACHE
%doc apps/rivet-shell/README.md apps/rivet-shell/CHANGELOG.md
%{_bindir}/rivet-shell
%{_datadir}/applications/rivet-shell-settings.desktop
%{_datadir}/icons/hicolor/scalable/apps/rivet-shell.svg
%{_datadir}/rivet-shell
%{_datadir}/xdg-desktop-portal/portals/rivet-shell.portal
%{_datadir}/dbus-1/services/org.freedesktop.impl.portal.desktop.rivetshell.service
%if 0%{?suse_version}
%dir %{_datadir}/xdg-desktop-portal
%dir %{_datadir}/xdg-desktop-portal/portals
%endif

%package -n rivet-icons
Summary:        Rivetsoft's dynamic icons: your apps on matching tiles, in your desktop's colors, for any desktop
Version:        0.2.1

%description -n rivet-icons
Rivetsoft's dynamic icons: your apps on matching tiles, in your desktop's colors, for any
desktop. The theme is drawn on each computer from its apps and colors, so this package is
the program alone.

%files -n rivet-icons
%license LICENSE-MIT LICENSE-APACHE
%doc docs/dynamic-icons.md
%{_bindir}/rivet-icons

%changelog
* Sat Jan 02 2027 ulinaaron <2819298+ulinaaron@users.noreply.github.com> - 0.16.0-1
- rivet-shell-v0.16.0 (apps/rivet-shell/CHANGELOG.md)
