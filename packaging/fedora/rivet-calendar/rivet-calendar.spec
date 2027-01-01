# Written by utilities/rivet-dev fedora-spec calendar from utilities/lib/fedora.sh: change it there.
%global tag rivet-calendar-v0.7.3
%global top apps-rivet-calendar-v0.7.3
# Built with the workspace's release profile, which has no debug info to split out.
%global debug_package %{nil}
# C code in crates is linked by rustc, which can't read GCC's LTO objects.
%global _lto_cflags %{nil}
%global _target_dir target

Name:           rivet-calendar
Version:        0.7.3
Release:        1%{?dist}
Summary:        Your events by day, week or month, from plain folders or online accounts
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
Requires:       curl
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
Requires:       curl
%endif
%if 0%{?suse_version}
BuildRequires:  hicolor-icon-theme
Requires:       hicolor-icon-theme
%endif

%description
Day, week, month or a list, with events that repeat. Google, Microsoft and CalDAV accounts
in one window, kept as plain files on this computer.

%prep
%autosetup -n %{top} -a 1
mkdir -p .cargo
cat vendor/.vendor-config.toml >> .cargo/config.toml

%build
export CARGO_HOME=$PWD/.cargo-home
cargo build --frozen --offline --release -j %{_smp_build_ncpus} -p rivet-calendar

%install
install -Dpm755 %{_target_dir}/release/rivet-calendar %{buildroot}%{_bindir}/rivet-calendar
install -Dpm644 apps/rivet-calendar/data/rivet-calendar.desktop %{buildroot}%{_datadir}/applications/rivet-calendar.desktop
install -Dpm644 apps/rivet-calendar/data/rivet-calendar-modern.svg %{buildroot}%{_datadir}/icons/hicolor/scalable/apps/rivet-calendar.svg
%files
%license LICENSE-MIT LICENSE-APACHE
%doc apps/rivet-calendar/README.md apps/rivet-calendar/CHANGELOG.md
%{_bindir}/rivet-calendar
%{_datadir}/applications/rivet-calendar.desktop
%{_datadir}/icons/hicolor/scalable/apps/rivet-calendar.svg


%changelog
* Thu Dec 31 2026 ulinaaron <2819298+ulinaaron@users.noreply.github.com> - 0.7.3-1
- rivet-calendar-v0.7.3 (apps/rivet-calendar/CHANGELOG.md)
