# Written by utilities/rivet-dev fedora-spec terminal from utilities/lib/fedora.sh: change it there.
%global tag rivet-terminal-v0.7.0
%global top apps-rivet-terminal-v0.7.0
# Built with the workspace's release profile, which has no debug info to split out.
%global debug_package %{nil}
# C code in crates is linked by rustc, which can't read GCC's LTO objects.
%global _lto_cflags %{nil}
%global _target_dir target

Name:           rivet-terminal
Version:        0.7.0
Release:        1%{?dist}
Summary:        A terminal with tabs and split panes, in your desktop's colors, from Rivetsoft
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
Tabs and split panes in six layouts. Drag a pane or a tab to another window and what's
running keeps running. In your desktop's colors, or any of Rivet Edit's themes.

%prep
%autosetup -n %{top} -a 1
mkdir -p .cargo
cat vendor/.vendor-config.toml >> .cargo/config.toml

%build
export CARGO_HOME=$PWD/.cargo-home
cargo build --frozen --offline --release -j %{_smp_build_ncpus} -p rivet-terminal

%install
install -Dpm755 %{_target_dir}/release/rivet-terminal %{buildroot}%{_bindir}/rivet-terminal
install -Dpm644 apps/rivet-terminal/data/rivet-terminal.desktop %{buildroot}%{_datadir}/applications/rivet-terminal.desktop
install -Dpm644 apps/rivet-terminal/data/rivet-terminal-modern.svg %{buildroot}%{_datadir}/icons/hicolor/scalable/apps/rivet-terminal.svg
%files
%license LICENSE-MIT LICENSE-APACHE
%doc apps/rivet-terminal/README.md apps/rivet-terminal/CHANGELOG.md
%{_bindir}/rivet-terminal
%{_datadir}/applications/rivet-terminal.desktop
%{_datadir}/icons/hicolor/scalable/apps/rivet-terminal.svg


%changelog
* Thu Dec 31 2026 ulinaaron <2819298+ulinaaron@users.noreply.github.com> - 0.7.0-1
- rivet-terminal-v0.7.0 (apps/rivet-terminal/CHANGELOG.md)
