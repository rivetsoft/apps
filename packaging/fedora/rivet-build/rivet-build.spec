# Written by utilities/rivet-dev fedora-spec build from utilities/lib/fedora.sh: change it there.
%global tag rivet-build-v0.5.1
%global top apps-rivet-build-v0.5.1
# Built with the workspace's release profile, which has no debug info to split out.
%global debug_package %{nil}
# C code in crates is linked by rustc, which can't read GCC's LTO objects.
%global _lto_cflags %{nil}
%global _target_dir target

Name:           rivet-build
Version:        0.5.1
Release:        1%{?dist}
Summary:        Make, run, check, picture, bundle and release Rivetsoft apps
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
Requires:       git-core
%else
Requires:       hicolor-icon-theme
Requires:       git-core
%endif
%if 0%{?suse_version}
Suggests:       rust
Suggests:       cargo
Suggests:       curl
Suggests:       squashfs
Suggests:       gh
%else
Suggests:       rust
Suggests:       cargo
Suggests:       curl
Suggests:       squashfs-tools
Suggests:       gh
%endif
%if 0%{?suse_version}
BuildRequires:  hicolor-icon-theme
Requires:       hicolor-icon-theme
%endif
Obsoletes:      rivet-cli < %{version}-%{release}
Provides:       rivet-cli = %{version}-%{release}

%description
Make, run, check, picture, bundle and release Rivetsoft apps

%prep
%autosetup -n %{top} -a 1
mkdir -p .cargo
cat vendor/.vendor-config.toml >> .cargo/config.toml

%build
export CARGO_HOME=$PWD/.cargo-home
cargo build --frozen --offline --release -j %{_smp_build_ncpus} -p rivet-build

%install
install -Dpm755 %{_target_dir}/release/rivet-build %{buildroot}%{_bindir}/rivet-build
install -Dpm644 apps/rivet-build/data/rivet-build-modern.svg %{buildroot}%{_datadir}/icons/hicolor/scalable/apps/rivet-build.svg
ln -s rivet-build %{buildroot}%{_bindir}/rivet
%files
%license LICENSE-MIT LICENSE-APACHE
%doc apps/rivet-build/README.md apps/rivet-build/CHANGELOG.md
%{_bindir}/rivet-build
%{_datadir}/icons/hicolor/scalable/apps/rivet-build.svg
%{_bindir}/rivet


%changelog
* Sat Jan 02 2027 ulinaaron <2819298+ulinaaron@users.noreply.github.com> - 0.5.1-1
- rivet-build-v0.5.1 (apps/rivet-build/CHANGELOG.md)
