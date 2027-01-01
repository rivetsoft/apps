# Written by utilities/rivet-dev fedora-spec lockbox from utilities/lib/fedora.sh: change it there.
%global tag rivet-lockbox-v0.1.0
%global top apps-rivet-lockbox-v0.1.0
# Built with the workspace's release profile, which has no debug info to split out.
%global debug_package %{nil}
# C code in crates is linked by rustc, which can't read GCC's LTO objects.
%global _lto_cflags %{nil}
%global _target_dir target

Name:           rivet-lockbox
Version:        0.1.0
Release:        1%{?dist}
Summary:        A keyring for passwords and keys, encrypted on disk, from Rivetsoft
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
BuildRequires:  pam-devel
BuildRequires:  systemd-rpm-macros
%if 0%{?suse_version}
Requires:       dbus-1
Requires:       pam
%else
Requires:       dbus
Requires:       pam
%endif
Suggests:       xdg-desktop-portal
%if 0%{?suse_version}
BuildRequires:  hicolor-icon-theme
BuildRequires:  dbus-1-common
Requires:       hicolor-icon-theme
Requires:       dbus-1-common
%endif
Provides:       org.freedesktop.secrets

%description
Keeps the passwords your apps save, encrypted on disk, unlocked when you log in and locked
before the computer sleeps.

%prep
%autosetup -n %{top} -a 1
mkdir -p .cargo
cat vendor/.vendor-config.toml >> .cargo/config.toml

%build
export CARGO_HOME=$PWD/.cargo-home
cargo build --frozen --offline --release -j %{_smp_build_ncpus} -p rivet-lockbox -p pam-rivet-lockbox

%install
install -Dpm755 %{_target_dir}/release/rivet-lockbox %{buildroot}%{_bindir}/rivet-lockbox
install -Dpm644 apps/rivet-lockbox/data/rivet-lockbox-modern.svg %{buildroot}%{_datadir}/icons/hicolor/scalable/apps/rivet-lockbox.svg
install -Dpm755 %{_target_dir}/release/libpam_rivet_lockbox.so %{buildroot}%{_libdir}/security/pam_rivet_lockbox.so
install -Dpm644 apps/rivet-lockbox/data/rivet-lockbox.service %{buildroot}%{_userunitdir}/rivet-lockbox.service
install -dm755 %{buildroot}%{_userunitdir}/softcore-session.target.wants
ln -s ../rivet-lockbox.service %{buildroot}%{_userunitdir}/softcore-session.target.wants/rivet-lockbox.service
install -Dpm644 apps/rivet-lockbox/data/org.rivetsoft.Lockbox1.service %{buildroot}%{_datadir}/dbus-1/services/org.rivetsoft.Lockbox1.service
install -Dpm644 apps/rivet-lockbox/data/rivet-lockbox.portal %{buildroot}%{_datadir}/xdg-desktop-portal/portals/rivet-lockbox.portal
%files
%license LICENSE-MIT LICENSE-APACHE
%doc apps/rivet-lockbox/README.md apps/rivet-lockbox/CHANGELOG.md docs/keyring.md
%{_bindir}/rivet-lockbox
%{_datadir}/icons/hicolor/scalable/apps/rivet-lockbox.svg
%{_libdir}/security/pam_rivet_lockbox.so
%{_userunitdir}/rivet-lockbox.service
%dir %{_userunitdir}/softcore-session.target.wants
%{_userunitdir}/softcore-session.target.wants/rivet-lockbox.service
%{_datadir}/dbus-1/services/org.rivetsoft.Lockbox1.service
%{_datadir}/xdg-desktop-portal/portals/rivet-lockbox.portal
%if 0%{?suse_version}
%dir %{_datadir}/xdg-desktop-portal
%dir %{_datadir}/xdg-desktop-portal/portals
%endif


%changelog
* Thu Dec 31 2026 ulinaaron <2819298+ulinaaron@users.noreply.github.com> - 0.1.0-1
- rivet-lockbox-v0.1.0 (apps/rivet-lockbox/CHANGELOG.md)
