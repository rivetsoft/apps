# Written by utilities/rivet-dev fedora-spec softcore from utilities/lib/fedora.sh: change it there.
%global tag softcore-v0.11.0
%global top apps-softcore-v0.11.0
# Built with the workspace's release profile, which has no debug info to split out.
%global debug_package %{nil}
# C code in crates is linked by rustc, which can't read GCC's LTO objects.
%global _lto_cflags %{nil}
%global _target_dir target

Name:           softcore
Version:        0.11.0
Release:        1%{?dist}
Summary:        A scrolling compositor: windows in columns on a strip you scroll through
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
BuildRequires:  pkgconfig(libseat)
BuildRequires:  pkgconfig(libinput)
BuildRequires:  pkgconfig(libudev)
BuildRequires:  pkgconfig(gbm)
BuildRequires:  pkgconfig(libdrm)
BuildRequires:  pkgconfig(xkbcommon)
BuildRequires:  pkgconfig(egl)
BuildRequires:  pkgconfig(wayland-server)
BuildRequires:  pkgconfig(libpipewire-0.3)
BuildRequires:  pkgconfig(libdisplay-info)
BuildRequires:  clang-devel
BuildRequires:  systemd-rpm-macros
%if 0%{?suse_version}
Requires:       fontconfig
Requires:       libEGL_mesa.so.0()(64bit)
Requires:       Mesa-dri
%else
Requires:       hicolor-icon-theme
Requires:       fontconfig
Requires:       mesa-libEGL
Requires:       mesa-dri-drivers
%endif
Suggests:       rivet-shell
Suggests:       pipewire
Suggests:       xwayland-satellite
Suggests:       xdg-desktop-portal
Suggests:       rivet-files
Suggests:       rivet-cursors
%if 0%{?suse_version}
BuildRequires:  hicolor-icon-theme
Requires:       hicolor-icon-theme
%endif

%description
Windows sit in columns on a strip that runs off both sides of the screen, and you scroll
through them, side to side or up and down. Workspaces for each display, tabs, floating
windows, and an overview for when you lose track of them all.

%prep
%autosetup -n %{top} -a 1
mkdir -p .cargo
cat vendor/.vendor-config.toml >> .cargo/config.toml

%build
export CARGO_HOME=$PWD/.cargo-home
cargo build --frozen --offline --release -j %{_smp_build_ncpus} -p softcore -p rivet-cursor

%install
install -Dpm755 %{_target_dir}/release/softcore %{buildroot}%{_bindir}/softcore
install -Dpm644 apps/softcore/data/softcore-modern.svg %{buildroot}%{_datadir}/icons/hicolor/scalable/apps/softcore.svg
install -Dpm644 apps/softcore/data/softcore-session.target %{buildroot}%{_userunitdir}/softcore-session.target
install -Dpm644 apps/softcore/data/softcore.portal %{buildroot}%{_datadir}/xdg-desktop-portal/portals/softcore.portal
install -Dpm644 apps/softcore/data/softcore-portals.conf %{buildroot}%{_datadir}/xdg-desktop-portal/softcore-portals.conf
sed '/^# Written by /d' apps/softcore/data/softcore-session > softcore-session.sh
install -Dpm755 softcore-session.sh %{buildroot}%{_bindir}/softcore-session
sed -e 's#/usr/local/bin/softcore-session#%{_bindir}/softcore-session#' -e '/^X-Rivet-Welcome=/d' apps/softcore/data/softcore-session.desktop > softcore.desktop
install -Dpm644 softcore.desktop %{buildroot}%{_datadir}/wayland-sessions/softcore.desktop
install -Dpm755 %{_target_dir}/release/rivet-cursors %{buildroot}%{_bindir}/rivet-cursors
%{_target_dir}/release/rivet-cursors install --to %{buildroot}%{_datadir}/icons
%files
%license LICENSE-MIT LICENSE-APACHE
%doc apps/softcore/README.md apps/softcore/CHANGELOG.md apps/softcore/docs/manual.md
%{_bindir}/softcore
%{_datadir}/icons/hicolor/scalable/apps/softcore.svg
%{_userunitdir}/softcore-session.target
%{_datadir}/xdg-desktop-portal/portals/softcore.portal
%{_datadir}/xdg-desktop-portal/softcore-portals.conf
%if 0%{?suse_version}
%dir %{_datadir}/xdg-desktop-portal
%dir %{_datadir}/xdg-desktop-portal/portals
%endif

%package session
Summary:        Softcore on the login screen, for Softcore on its own (rivetsoft-desktop lists Rivetsoft)
BuildArch:      noarch
Requires:       %{name} = %{version}-%{release}

%description session
Softcore's entry on the login screen, for Softcore on its own. The Rivetsoft desktop
(rivetsoft-desktop) lists Rivetsoft there instead.

%files session
%license LICENSE-MIT LICENSE-APACHE
%{_bindir}/softcore-session
%dir %{_datadir}/wayland-sessions
%{_datadir}/wayland-sessions/softcore.desktop

%package -n rivet-cursors
Summary:        Rivetsoft's Modern, Retro, Glass and Aged Beige cursor themes for any desktop (Xcursor and hyprcursor)
Version:        0.2.1

%description -n rivet-cursors
Rivetsoft's Modern, Retro, Glass and Aged Beige cursor themes for any desktop (Xcursor and
hyprcursor), and the rivet-cursors program that draws them.

%files -n rivet-cursors
%license LICENSE-MIT LICENSE-APACHE
%doc docs/cursors.md
%{_bindir}/rivet-cursors
%{_datadir}/icons/Rivet-*

%changelog
* Thu Dec 31 2026 ulinaaron <2819298+ulinaaron@users.noreply.github.com> - 0.11.0-1
- softcore-v0.11.0 (apps/softcore/CHANGELOG.md)
