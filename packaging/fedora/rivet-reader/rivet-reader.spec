# Written by utilities/rivet-dev fedora-spec reader from utilities/lib/fedora.sh: change it there.
%global tag rivet-reader-v0.3.3
%global top apps-rivet-reader-v0.3.3
# Built with the workspace's release profile, which has no debug info to split out.
%global debug_package %{nil}
# C code in crates is linked by rustc, which can't read GCC's LTO objects.
%global _lto_cflags %{nil}
%global _target_dir target
%global __provides_exclude_from ^/usr/lib/rivet-reader/.*$

Name:           rivet-reader
Version:        0.3.3
Release:        1%{?dist}
Summary:        Read PDFs and comic books, scrolling or a page at a time, from Rivetsoft
License:        MIT OR Apache-2.0
URL:            https://github.com/rivetsoft/apps
Source0:        https://github.com/rivetsoft/apps/archive/refs/tags/%{tag}.tar.gz#/%{name}_%{version}.orig.tar.gz
# Every crate it builds with, from cargo vendor: fedora-srpm makes it (docs/fedora.md).
Source1:        %{name}_%{version}.orig-vendor.tar.xz
# PDFium, the pinned build utilities/lib/pdfium.sh fetches (checked against `sources`).
Source2:        https://github.com/bblanchon/pdfium-binaries/releases/download/chromium/8125/pdfium-linux-x64.tgz#/%{name}_%{version}.orig-pdfium-x64.tar.gz
Source3:        https://github.com/bblanchon/pdfium-binaries/releases/download/chromium/8125/pdfium-linux-arm64.tgz#/%{name}_%{version}.orig-pdfium-arm64.tar.gz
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
%if 0%{?suse_version}
BuildRequires:  hicolor-icon-theme
Requires:       hicolor-icon-theme
%endif

%description
Every PDF and comic opens on the page you left it at. One long scroll or a page at a time,
with thumbnails, the outline, search and dark pages for reading at night.

%prep
%autosetup -n %{top} -a 1
mkdir -p .cargo
cat vendor/.vendor-config.toml >> .cargo/config.toml
mkdir -p pdfium
%ifarch x86_64
tar -C pdfium -xzf %{SOURCE2}
%else
tar -C pdfium -xzf %{SOURCE3}
%endif

%build
export CARGO_HOME=$PWD/.cargo-home
cargo build --frozen --offline --release -j %{_smp_build_ncpus} -p rivet-reader

%install
install -Dpm755 %{_target_dir}/release/rivet-reader %{buildroot}%{_bindir}/rivet-reader
install -Dpm644 apps/rivet-reader/data/rivet-reader.desktop %{buildroot}%{_datadir}/applications/rivet-reader.desktop
install -Dpm644 apps/rivet-reader/data/rivet-reader-modern.svg %{buildroot}%{_datadir}/icons/hicolor/scalable/apps/rivet-reader.svg
install -Dpm755 pdfium/lib/libpdfium.so %{buildroot}/usr/lib/rivet-reader/libpdfium.so
mkdir -p %{buildroot}%{_licensedir}/%{name}/pdfium
install -pm644 pdfium/LICENSE %{buildroot}%{_licensedir}/%{name}/pdfium/pdfium-binaries.txt
install -pm644 pdfium/licenses/* %{buildroot}%{_licensedir}/%{name}/pdfium/
%files
%license LICENSE-MIT LICENSE-APACHE
%doc apps/rivet-reader/README.md apps/rivet-reader/CHANGELOG.md
%{_bindir}/rivet-reader
%{_datadir}/applications/rivet-reader.desktop
%{_datadir}/icons/hicolor/scalable/apps/rivet-reader.svg
/usr/lib/rivet-reader
%{_licensedir}/%{name}/pdfium


%changelog
* Thu Dec 31 2026 ulinaaron <2819298+ulinaaron@users.noreply.github.com> - 0.3.3-1
- rivet-reader-v0.3.3 (apps/rivet-reader/CHANGELOG.md)
