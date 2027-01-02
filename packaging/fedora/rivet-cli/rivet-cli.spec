# Written by utilities/rivet-dev fedora-spec cli from utilities/lib/fedora.sh: change it there.
%global tag rivet-cli-v0.4.0
%global top apps-rivet-cli-v0.4.0
# Built with the workspace's release profile, which has no debug info to split out.
%global debug_package %{nil}
# C code in crates is linked by rustc, which can't read GCC's LTO objects.
%global _lto_cflags %{nil}
%global _target_dir target

Name:           rivet-cli
Version:        0.4.0
Release:        1%{?dist}
Summary:        The rivet command: make, run, check, picture, bundle and release Rivetsoft apps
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

%description
The rivet command: make, run, check, picture, bundle and release Rivetsoft apps

%prep
%autosetup -n %{top} -a 1
mkdir -p .cargo
cat vendor/.vendor-config.toml >> .cargo/config.toml

%build
export CARGO_HOME=$PWD/.cargo-home
cargo build --frozen --offline --release -j %{_smp_build_ncpus} -p rivet-cli

%install
install -Dpm755 %{_target_dir}/release/rivet %{buildroot}%{_bindir}/rivet
install -Dpm644 apps/rivet-cli/data/rivet-cli-modern.svg %{buildroot}%{_datadir}/icons/hicolor/scalable/apps/rivet-cli.svg
%files
%license LICENSE-MIT LICENSE-APACHE
%doc apps/rivet-cli/README.md apps/rivet-cli/CHANGELOG.md
%{_bindir}/rivet
%{_datadir}/icons/hicolor/scalable/apps/rivet-cli.svg


%changelog
* Fri Jan 01 2027 ulinaaron <2819298+ulinaaron@users.noreply.github.com> - 0.4.0-1
- rivet-cli-v0.4.0 (apps/rivet-cli/CHANGELOG.md)
