# Written by utilities/rivet-dev fedora-spec longshot from utilities/lib/fedora.sh: change it there.
%global tag rivet-longshot-v0.4.3
%global top apps-rivet-longshot-v0.4.3
# Built with the workspace's release profile, which has no debug info to split out.
%global debug_package %{nil}
# C code in crates is linked by rustc, which can't read GCC's LTO objects.
%global _lto_cflags %{nil}
%global _target_dir target

Name:           rivet-longshot
Version:        0.4.3
Release:        1%{?dist}
Summary:        Look through the pictures in a folder, from Rivetsoft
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
Suggests:       libheif
Suggests:       libjxl
Suggests:       ImageMagick
Suggests:       ffmpeg-free

%description
Open one picture, then arrow through the whole folder. Zoom with the wheel, a pinch or a
double-click, turn a JPEG without losing a pixel, and play slideshows.

%prep
%autosetup -n %{top} -a 1
mkdir -p .cargo
cat vendor-config.toml >> .cargo/config.toml

%build
export CARGO_HOME=$PWD/.cargo-home
cargo build --frozen --offline --release -j %{_smp_build_ncpus} -p rivet-longshot

%install
install -Dpm755 %{_target_dir}/release/rivet-longshot %{buildroot}%{_bindir}/rivet-longshot
install -Dpm644 apps/rivet-longshot/data/rivet-longshot.desktop %{buildroot}%{_datadir}/applications/rivet-longshot.desktop
install -Dpm644 apps/rivet-longshot/data/rivet-longshot-modern.svg %{buildroot}%{_datadir}/icons/hicolor/scalable/apps/rivet-longshot.svg
%files
%license LICENSE-MIT LICENSE-APACHE
%doc apps/rivet-longshot/README.md apps/rivet-longshot/CHANGELOG.md
%{_bindir}/rivet-longshot
%{_datadir}/applications/rivet-longshot.desktop
%{_datadir}/icons/hicolor/scalable/apps/rivet-longshot.svg


%changelog
* Thu Dec 31 2026 ulinaaron <2819298+ulinaaron@users.noreply.github.com> - 0.4.3-1
- rivet-longshot-v0.4.3 (apps/rivet-longshot/CHANGELOG.md)
