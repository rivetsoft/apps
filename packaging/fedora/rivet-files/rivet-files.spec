# Written by utilities/rivet-dev fedora-spec files from utilities/lib/fedora.sh: change it there.
%global tag v0.17.0
%global top apps-0.17.0
# Built with the workspace's release profile, which has no debug info to split out.
%global debug_package %{nil}
# C code in crates is linked by rustc, which can't read GCC's LTO objects.
%global _lto_cflags %{nil}
%global _target_dir target

Name:           rivet-files
Version:        0.17.0
Release:        1%{?dist}
Summary:        The file manager your friends will want, from Rivetsoft
License:        MIT OR Apache-2.0
URL:            https://github.com/rivetsoft/apps
Source0:        https://github.com/rivetsoft/apps/archive/refs/tags/%{tag}.tar.gz#/%{name}-%{version}.tar.gz
# Every crate it builds with, from cargo vendor: fedora-srpm makes it (docs/fedora.md).
Source1:        %{name}-%{version}-vendor.tar.xz
ExclusiveArch:  x86_64 aarch64

BuildRequires:  cargo >= 1.95
BuildRequires:  rust >= 1.95
BuildRequires:  gcc
BuildRequires:  pkgconfig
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
Suggests:       ffmpeg-free
Suggests:       udisks2
Conflicts:      rivet-files-bin

%description
Find any folder in a few keystrokes, preview files without opening them, and undo almost
anything.

%prep
%autosetup -n %{top} -a 1
mkdir -p .cargo
cat vendor-config.toml >> .cargo/config.toml

%build
export CARGO_HOME=$PWD/.cargo-home
cargo build --frozen --offline --release -j %{_smp_build_ncpus} -p rivet-files

%install
install -Dpm755 %{_target_dir}/release/rivet-files %{buildroot}%{_bindir}/rivet-files
install -Dpm644 apps/rivet-files/data/rivet-files.desktop %{buildroot}%{_datadir}/applications/rivet-files.desktop
mkdir -p %{buildroot}%{_datadir}/icons
cp -a apps/rivet-files/data/icons/hicolor %{buildroot}%{_datadir}/icons/
install -Dpm644 apps/rivet-files/data/rivet.portal %{buildroot}%{_datadir}/xdg-desktop-portal/portals/rivet.portal
install -Dpm644 apps/rivet-files/data/org.freedesktop.impl.portal.desktop.rivet.service %{buildroot}%{_datadir}/dbus-1/services/org.freedesktop.impl.portal.desktop.rivet.service
%files
%license LICENSE-MIT LICENSE-APACHE
%doc apps/rivet-files/README.md apps/rivet-files/CHANGELOG.md
%{_bindir}/rivet-files
%{_datadir}/applications/rivet-files.desktop
%{_datadir}/icons/hicolor/128x128/apps/rivet-files.png
%{_datadir}/icons/hicolor/16x16/apps/rivet-files.png
%{_datadir}/icons/hicolor/24x24/apps/rivet-files.png
%{_datadir}/icons/hicolor/256x256/apps/rivet-files.png
%{_datadir}/icons/hicolor/32x32/apps/rivet-files.png
%{_datadir}/icons/hicolor/48x48/apps/rivet-files.png
%{_datadir}/icons/hicolor/512x512/apps/rivet-files.png
%{_datadir}/icons/hicolor/64x64/apps/rivet-files.png
%{_datadir}/icons/hicolor/scalable/apps/rivet-files.svg
%{_datadir}/xdg-desktop-portal/portals/rivet.portal
%{_datadir}/dbus-1/services/org.freedesktop.impl.portal.desktop.rivet.service


%changelog
* Thu Dec 31 2026 ulinaaron <2819298+ulinaaron@users.noreply.github.com> - 0.17.0-1
- v0.17.0 (apps/rivet-files/CHANGELOG.md)
