# Written by utilities/rivet-dev fedora-spec greeter from utilities/lib/fedora.sh: change it there.
%global tag rivet-greeter-v0.5.1
%global top apps-rivet-greeter-v0.5.1
# Built with the workspace's release profile, which has no debug info to split out.
%global debug_package %{nil}
# C code in crates is linked by rustc, which can't read GCC's LTO objects.
%global _lto_cflags %{nil}
%global _target_dir target
# greetd's account: greetd on Fedora, greeter on openSUSE (and Arch).
%if 0%{?suse_version}
%global greeter_user greeter
%else
%global greeter_user greetd
%endif

Name:           rivet-greeter
Version:        0.5.1
Release:        1%{?dist}
Summary:        A login screen in the wallpaper and colors you chose last, from Rivetsoft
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
BuildRequires:  systemd-rpm-macros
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
Requires:       greetd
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
Requires:       greetd
%endif
Suggests:       cage
Suggests:       softcore
Suggests:       sway
%if 0%{?suse_version}
BuildRequires:  hicolor-icon-theme
Requires:       hicolor-icon-theme
%endif

%description
The login screen in the wallpaper and colors you chose last, with Rivet Shell's lock screen
as its face. It remembers which desktop you start.

%prep
%autosetup -n %{top} -a 1
mkdir -p .cargo
cat vendor/.vendor-config.toml >> .cargo/config.toml

%build
export CARGO_HOME=$PWD/.cargo-home
cargo build --frozen --offline --release -j %{_smp_build_ncpus} -p rivet-greeter

%install
install -Dpm755 %{_target_dir}/release/rivet-greeter %{buildroot}%{_bindir}/rivet-greeter
install -Dpm644 apps/rivet-greeter/data/rivet-greeter-modern.svg %{buildroot}%{_datadir}/icons/hicolor/scalable/apps/rivet-greeter.svg
install -dm755 %{buildroot}%{_tmpfilesdir}
echo 'd /var/lib/rivet-greeter 1777 root root -' > %{buildroot}%{_tmpfilesdir}/rivet-greeter.conf
echo 'd /var/lib/rivet-greeter/.chosen 0755 %{greeter_user} %{greeter_user} -' >> %{buildroot}%{_tmpfilesdir}/rivet-greeter.conf
%post
%tmpfiles_create %{_tmpfilesdir}/rivet-greeter.conf

%files
%license LICENSE-MIT LICENSE-APACHE
%doc apps/rivet-greeter/README.md apps/rivet-greeter/CHANGELOG.md
%{_bindir}/rivet-greeter
%{_datadir}/icons/hicolor/scalable/apps/rivet-greeter.svg
%{_tmpfilesdir}/rivet-greeter.conf


%changelog
* Fri Jan 01 2027 ulinaaron <2819298+ulinaaron@users.noreply.github.com> - 0.5.1-1
- rivet-greeter-v0.5.1 (apps/rivet-greeter/CHANGELOG.md)
