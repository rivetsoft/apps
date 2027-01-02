# Written by utilities/rivet-dev fedora-spec cinema from utilities/lib/fedora.sh: change it there.
%global tag rivet-cinema-v0.4.0
%global top apps-rivet-cinema-v0.4.0
# Built with the workspace's release profile, which has no debug info to split out.
%global debug_package %{nil}
# C code in crates is linked by rustc, which can't read GCC's LTO objects.
%global _lto_cflags %{nil}
%global _target_dir target

Name:           rivet-cinema
Version:        0.4.0
Release:        1%{?dist}
Summary:        Play videos and music from files and folders, from Rivetsoft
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
Requires:       libmpv.so.2()(64bit)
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
Requires:       mpv-libs
%endif
%if 0%{?suse_version}
BuildRequires:  hicolor-icon-theme
Requires:       hicolor-icon-theme
%endif

%description
A queue of files, folders and playlists, a preview as you move along the seek bar, audio
tracks and subtitles, and each file starts where you left it.

%prep
%autosetup -n %{top} -a 1
mkdir -p .cargo
cat vendor/.vendor-config.toml >> .cargo/config.toml

%build
export CARGO_HOME=$PWD/.cargo-home
cargo build --frozen --offline --release -j %{_smp_build_ncpus} -p rivet-cinema

%install
install -Dpm755 %{_target_dir}/release/rivet-cinema %{buildroot}%{_bindir}/rivet-cinema
install -Dpm644 apps/rivet-cinema/data/rivet-cinema.desktop %{buildroot}%{_datadir}/applications/rivet-cinema.desktop
install -Dpm644 apps/rivet-cinema/data/rivet-cinema-modern.svg %{buildroot}%{_datadir}/icons/hicolor/scalable/apps/rivet-cinema.svg
%files
%license LICENSE-MIT LICENSE-APACHE
%doc apps/rivet-cinema/README.md apps/rivet-cinema/CHANGELOG.md
%{_bindir}/rivet-cinema
%{_datadir}/applications/rivet-cinema.desktop
%{_datadir}/icons/hicolor/scalable/apps/rivet-cinema.svg


%changelog
* Sat Jan 02 2027 ulinaaron <2819298+ulinaaron@users.noreply.github.com> - 0.4.0-1
- rivet-cinema-v0.4.0 (apps/rivet-cinema/CHANGELOG.md)
